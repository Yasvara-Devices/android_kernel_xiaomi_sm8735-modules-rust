// ===========================================================================
// LAYER 1: Module Core Logic — hw_fence_drv_debug
// Source: qcom/opensource/mm-drivers/hw_fence/src/hw_fence_drv_debug.c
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
    pub static mut msm_hw_fence_debug_level: u32 = (((65536 as i32)) as u32);
    pub static hw_fence_dbg_ipcc_dpu_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hw_fence_dbg_ipcc_dpu_write);
__init } };
    pub static hw_fence_dbg_ipcc_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hw_fence_dbg_ipcc_write);
__init } };
    pub static dbg_out_clients_signal_map_no_dpu: [hw_fence_out_clients_map; 15] = unsafe { { let mut __init: [hw_fence_out_clients_map; 15] = core::mem::zeroed();
__init[0].ipc_client_id_vid = (8 as i32);
__init[0].ipc_client_id_pid = (8 as i32);
__init[0].ipc_signal_id = (0 as i32);
__init[1].ipc_client_id_vid = (9 as i32);
__init[1].ipc_client_id_pid = (9 as i32);
__init[1].ipc_signal_id = (0 as i32);
__init[2].ipc_client_id_vid = (8 as i32);
__init[2].ipc_client_id_pid = (8 as i32);
__init[2].ipc_signal_id = (2 as i32);
__init[3].ipc_client_id_vid = (8 as i32);
__init[3].ipc_client_id_pid = (8 as i32);
__init[3].ipc_signal_id = (4 as i32);
__init[4].ipc_client_id_vid = (8 as i32);
__init[4].ipc_client_id_pid = (8 as i32);
__init[4].ipc_signal_id = (6 as i32);
__init[5].ipc_client_id_vid = (8 as i32);
__init[5].ipc_client_id_pid = (8 as i32);
__init[5].ipc_signal_id = (8 as i32);
__init[6].ipc_client_id_vid = (8 as i32);
__init[6].ipc_client_id_pid = (8 as i32);
__init[6].ipc_signal_id = (10 as i32);
__init[7].ipc_client_id_vid = (8 as i32);
__init[7].ipc_client_id_pid = (8 as i32);
__init[7].ipc_signal_id = (12 as i32);
__init[8].ipc_client_id_vid = (8 as i32);
__init[8].ipc_client_id_pid = (8 as i32);
__init[8].ipc_signal_id = (21 as i32);
__init[9].ipc_client_id_vid = (8 as i32);
__init[9].ipc_client_id_pid = (8 as i32);
__init[9].ipc_signal_id = (22 as i32);
__init[10].ipc_client_id_vid = (8 as i32);
__init[10].ipc_client_id_pid = (8 as i32);
__init[10].ipc_signal_id = (23 as i32);
__init[11].ipc_client_id_vid = (8 as i32);
__init[11].ipc_client_id_pid = (8 as i32);
__init[11].ipc_signal_id = (24 as i32);
__init[12].ipc_client_id_vid = (8 as i32);
__init[12].ipc_client_id_pid = (8 as i32);
__init[12].ipc_signal_id = (25 as i32);
__init[13].ipc_client_id_vid = (8 as i32);
__init[13].ipc_client_id_pid = (8 as i32);
__init[13].ipc_signal_id = (26 as i32);
__init[14].ipc_client_id_vid = (8 as i32);
__init[14].ipc_client_id_pid = (8 as i32);
__init[14].ipc_signal_id = (27 as i32);
__init } };
    pub static mut hw_fence_dbg_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.get_driver_name = Some(hw_fence_dbg_get_driver_name);
__init.get_timeline_name = Some(hw_fence_dbg_get_timeline_name);
__init.enable_signaling = Some(hw_fence_dbg_enable_signaling);
__init.wait = Some(dma_fence_default_wait);
__init.release = Some(hw_fence_dbg_release);
__init } };
    pub static hw_fence_reset_client_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hw_fence_dbg_reset_client_wr);
__init } };
    pub static hw_fence_register_clients_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hw_fence_dbg_register_clients_wr);
__init } };
    pub static hw_fence_tx_and_signal_clients_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hw_fence_dbg_tx_and_signal_clients_wr);
__init } };
    pub static hw_fence_create_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hw_fence_dbg_create_wr);
__init } };
    pub static hw_fence_dump_table_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hw_fence_dbg_dump_table_wr);
__init.read = Some(hw_fence_dbg_dump_table_rd);
__init } };
    pub static hw_fence_dump_queues_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hw_fence_dbg_dump_queues_wr);
__init.read = Some(hw_fence_dbg_dump_queues_rd);
__init } };
    pub static hw_fence_dump_events_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(hw_fence_dbg_dump_events_rd);
__init } };
    pub static hw_fence_create_join_fence_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hw_fence_dbg_create_join_fence);
__init } };
}
pub use __globals::msm_hw_fence_debug_level;
use __globals::hw_fence_dbg_ipcc_dpu_fops;
use __globals::hw_fence_dbg_ipcc_fops;
use __globals::dbg_out_clients_signal_map_no_dpu;
use __globals::hw_fence_dbg_ops;
use __globals::hw_fence_reset_client_fops;
use __globals::hw_fence_register_clients_fops;
use __globals::hw_fence_tx_and_signal_clients_fops;
use __globals::hw_fence_create_fops;
use __globals::hw_fence_dump_table_fops;
use __globals::hw_fence_dump_queues_fops;
use __globals::hw_fence_dump_events_fops;
use __globals::hw_fence_create_join_fence_fops;

// source line 62
unsafe extern "C" fn _dump_fence_helper(mut prio: u32, mut hw_fence: *mut msm_hw_fence, mut parents_dump: *mut u8, mut index: u32, mut count: u32) {
    let mut sublist: [u8; 27] = core::mem::zeroed::<[u8; 27]>();
    let mut parents_cnt: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    if (((!(!(hw_fence).is_null()))) || ((!(!(parents_dump).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params hw_fence:0x%pK parents_dump:0x%pK\n\0".as_ptr()) as *const u8), ((b"_dump_fence_helper\0".as_ptr()) as *const u8), (71 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hw_fence, parents_dump) };
        return;
    }
    memset(((parents_dump) as *mut core::ffi::c_void), (0 as i32), (42 as u64));
    if ((*(hw_fence)).parents_cnt) != 0 {
        if (((*(hw_fence)).parents_cnt) > ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hfence[%u] has invalid parents_cnt:%d greater than max:%d\n\0".as_ptr()) as *const u8), ((b"_dump_fence_helper\0".as_ptr()) as *const u8), (79 as i32), core::ptr::null_mut::<core::ffi::c_void>(), index, (*(hw_fence)).parents_cnt, (3 as i32)) };
            parents_cnt = (((3 as i32)) as u32);
        } else {
            parents_cnt = (*(hw_fence)).parents_cnt;
        }
        memset((((((&raw mut (sublist))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (27u64));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (parents_cnt))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (sublist))) as *mut u8)).wrapping_offset((len) as isize), (((((27 as i32)).wrapping_sub(len))) as u64), ((b"%llu,\0".as_ptr()) as *const u8), (*((((&raw mut (*(hw_fence)).parent_list)) as *mut u64)).wrapping_offset((i) as isize)))); len = __nv; __nv };
            }
        }
        scnprintf(parents_dump, (42 as u64), ((b" p:[%s]\0".as_ptr()) as *const u8), (((&raw mut (sublist))) as *mut u8));
    }
    {
        if (((msm_hw_fence_debug_level) & (prio))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgd:%s:%d][%d]hfence[%u] v:%d err:%u ctx:%llu seq:%llu wait:0x%llx alloc:%d f:0x%llx child_cnt:%d%s ct:%llu tt:%llu wt:%llu ref:0x%x h_synx:%u\n\0".as_ptr()) as *const u8), ((b"_dump_fence_helper\0".as_ptr()) as *const u8), (97 as i32), count, index, (*(hw_fence)).valid, (*(hw_fence)).error, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, (*(hw_fence)).wait_client_mask, (*(hw_fence)).fence_allocator, (*(hw_fence)).flags, (*(hw_fence)).pending_child_cnt, parents_dump, (*(hw_fence)).fence_create_time, (*(hw_fence)).fence_trigger_time, (*(hw_fence)).fence_wait_time, (*(hw_fence)).refcount, (*(hw_fence)).h_synx) };
            }
        }
    }
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_debug_dump_fence(mut prio: u32, mut hw_fence: *mut msm_hw_fence, mut hash: u64, mut count: u32) {
    let mut parents_dump: [u8; 42] = core::mem::zeroed::<[u8; 42]>();
    _dump_fence_helper(prio, hw_fence, (((&raw mut (parents_dump))) as *mut u8), ((hash) as u32), count);
    return;
}

// source line 109
unsafe extern "C" fn _get_debugfs_input_client_with_min(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64, mut drv_data: *mut *mut hw_fence_driver_data, mut client_id_min: i32) -> i32 {
    let mut buf: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut client_id: i32 = 0 as i32;
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unexpected data file:0x%pK private_data:0x%pK\n\0".as_ptr()) as *const u8), ((b"_get_debugfs_input_client_with_min\0".as_ptr()) as *const u8), (118 as i32), core::ptr::null_mut::<core::ffi::c_void>(), file, (if !(file).is_null() { (*(file)).private_data } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(drv_data)) = (((*(file)).private_data) as *mut hw_fence_driver_data);
    if ((count) >= ((10u64))) {
        return ((14 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), count)) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    if (kstrtouint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((((&raw mut (client_id))) as *mut i32)) as *mut u32))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if ((((client_id) < (client_id_min))) || (((((client_id) as u32)) >= ((*((*(drv_data)))).clients_num)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client_id:%d min:%d max:%d\n\0".as_ptr()) as *const u8), ((b"_get_debugfs_input_client_with_min\0".as_ptr()) as *const u8), (136 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, client_id_min, (*((*(drv_data)))).clients_num) };
        return ((22 as i32)).wrapping_neg();
    }
    return client_id;
}

// source line 143
unsafe extern "C" fn _get_debugfs_input_client(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64, mut drv_data: *mut *mut hw_fence_driver_data) -> i32 {
    return _get_debugfs_input_client_with_min(file, user_buf, count, ppos, drv_data, (1 as i32));
}

// source line 151
unsafe extern "C" fn _debugfs_ipcc_trigger(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64, mut tx_client: u32, mut rx_client: u32) -> i32 {
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut client_id: i32 = 0 as i32;
    let mut signal_id: i32 = 0 as i32;
    client_id = _get_debugfs_input_client(file, user_buf, count, ppos, (((&raw mut (drv_data))) as *mut *mut hw_fence_driver_data));
    if ((client_id) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    signal_id = hw_fence_ipcc_get_signal_id(drv_data, ((client_id) as u32));
    if ((signal_id) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]client_id:%d ipcc write tx_client:%d rx_client:%d signal_id:%d qtime:%llu\n\0".as_ptr()) as *const u8), ((b"_debugfs_ipcc_trigger\0".as_ptr()) as *const u8), (167 as i32), client_id, tx_client, rx_client, signal_id, hw_fence_get_qtime(drv_data)) };
            }
        }
    }
    hw_fence_ipcc_trigger_signal(drv_data, tx_client, rx_client, ((signal_id) as u32));
    return ((count) as i32);
}

// source line 183
unsafe extern "C" fn hw_fence_dbg_ipcc_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut drv_data: *mut hw_fence_driver_data = (((*(file)).private_data) as *mut hw_fence_driver_data);
    return ((_debugfs_ipcc_trigger(file, user_buf, count, ppos, (*(drv_data)).ipcc_client_pid, (*(drv_data)).ipcc_fctl_vid)) as i64);
}

// source line 202
unsafe extern "C" fn hw_fence_dbg_ipcc_dpu_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut drv_data: *mut hw_fence_driver_data = (((*(file)).private_data) as *mut hw_fence_driver_data);
    return ((_debugfs_ipcc_trigger(file, user_buf, count, ppos, (*(drv_data)).ipcc_client_pid, ((hw_fence_ipcc_get_client_virt_id(drv_data, (((2 as i32)) as u32))) as u32))) as i64);
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _get_client_node(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32) -> *mut client_data {
    let mut node: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut found: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut ((*(drv_data)).debugfs_data).clients_list_lock)) as *mut mutex));
    {
        node = { {
}
((((((((*((((&raw mut ((*(drv_data)).debugfs_data).clients_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut client_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut client_data = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut client_data) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(drv_data)).debugfs_data).clients_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(node)).client_id) as u32)) == (client_id)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(drv_data)).debugfs_data).clients_list_lock)) as *mut mutex));
    return (if (((found) as i32)) != 0 { node } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data) });
}

// source line 250
unsafe extern "C" fn hw_fence_dbg_reset_client_wr(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut client_id: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut client_info: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    client_id = _get_debugfs_input_client(file, user_buf, count, ppos, (((&raw mut (drv_data))) as *mut *mut hw_fence_driver_data));
    if ((client_id) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    client_info = _get_client_node(drv_data, ((client_id) as u32));
    if (((!(!(client_info).is_null()))) || ((((IS_ERR_OR_NULL((((*(client_info)).client_handle) as *const core::ffi::c_void))) as i32)) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client:%d not registered as debug client\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_reset_client_wr\0".as_ptr()) as *const u8), (263 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]resetting client: %d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_reset_client_wr\0".as_ptr()) as *const u8), (267 as i32), client_id) };
            }
        }
    }
    ret = msm_hw_fence_reset_client((*(client_info)).client_handle, (0 as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to reset client:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_reset_client_wr\0".as_ptr()) as *const u8), (270 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
    }
    return ((count) as i64);
}

// source line 287
unsafe extern "C" fn hw_fence_dbg_register_clients_wr(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut client_id: i32 = 0 as i32;
    let mut client_info: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    client_id = _get_debugfs_input_client(file, user_buf, count, ppos, (((&raw mut (drv_data))) as *mut *mut hw_fence_driver_data));
    if ((client_id) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if !(_get_client_node(drv_data, ((client_id) as u32))).is_null() {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client:%d already registered as debug client\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_register_clients_wr\0".as_ptr()) as *const u8), (300 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    client_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut client_data);
    if (!(!(client_info).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]register client %d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_register_clients_wr\0".as_ptr()) as *const u8), (308 as i32), client_id) };
            }
        }
    }
    (*(client_info)).client_handle = msm_hw_fence_register(((client_id) as u32), (((&raw mut (*(client_info)).mem_descriptor)) as *mut msm_hw_fence_mem_addr));
    if IS_ERR_OR_NULL((((*(client_info)).client_handle) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] error registering as debug client:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_register_clients_wr\0".as_ptr()) as *const u8), (312 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
        (*(client_info)).client_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*(client_info)).dma_context = dma_fence_context_alloc((((1 as i32)) as u32));
    (*(client_info)).client_id = client_id;
    mutex_lock((((&raw mut ((*(drv_data)).debugfs_data).clients_list_lock)) as *mut mutex));
    list_add((((&raw mut (*(client_info)).list)) as *mut list_head), (((&raw mut ((*(drv_data)).debugfs_data).clients_list)) as *mut list_head));
    mutex_unlock((((&raw mut ((*(drv_data)).debugfs_data).clients_list_lock)) as *mut mutex));
    return ((count) as i64);
}

// source line 340
unsafe extern "C" fn hw_fence_dbg_tx_and_signal_clients_wr(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut input_data: u32 = 0 as u32;
    let mut client_id_src: u32 = 0 as u32;
    let mut client_id_dst: u32 = 0 as u32;
    let mut tx_client: u32 = 0 as u32;
    let mut rx_client: u32 = 0 as u32;
    let mut client_info_src: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut client_info_dst: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut hw_fence_client_dst: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut context: u64 = 0 as u64;
    let mut seqno: u64 = 0 as u64;
    let mut hash: u64 = 0 as u64;
    let mut buf: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut signal_id: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unexpected data file:0x%pK private_data:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_tx_and_signal_clients_wr\0".as_ptr()) as *const u8), (353 as i32), core::ptr::null_mut::<core::ffi::c_void>(), file, (if !(file).is_null() { (*(file)).private_data } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        drv_data = (((*(file)).private_data) as *mut hw_fence_driver_data);
        if ((count) >= ((10u64))) {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), count)) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
        if (kstrtouint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (input_data))) as *mut u32))) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        if ((input_data) <= ((0 as u32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] won't do anything, write value greather than 0 to start..\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_tx_and_signal_clients_wr\0".as_ptr()) as *const u8), (370 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            return (0 as i64);
        } else {
            if ((input_data) > ((((200 as i32)) as u32))) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] requested loops:%d exceed max:%d, setting max\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_tx_and_signal_clients_wr\0".as_ptr()) as *const u8), (374 as i32), core::ptr::null_mut::<core::ffi::c_void>(), input_data, (200 as i32)) };
                input_data = (((200 as i32)) as u32);
            }
        }
        client_id_src = (((2 as i32)) as u32);
        client_id_dst = (((3 as i32)) as u32);
        client_info_src = _get_client_node(drv_data, client_id_src);
        client_info_dst = _get_client_node(drv_data, client_id_dst);
        if (((((((!(!(client_info_src).is_null()))) || ((((IS_ERR_OR_NULL((((*(client_info_src)).client_handle) as *const core::ffi::c_void))) as i32)) != 0))) || ((!(!(client_info_dst).is_null()))))) || ((((IS_ERR_OR_NULL((((*(client_info_dst)).client_handle) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client_id_src:%d or client_id_dst:%d not registered as debug client!\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_tx_and_signal_clients_wr\0".as_ptr()) as *const u8), (388 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id_src, client_id_dst) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        hw_fence_client = (((*(client_info_src)).client_handle) as *mut msm_hw_fence_client);
        hw_fence_client_dst = (((*(client_info_dst)).client_handle) as *mut msm_hw_fence_client);
        '__kf_loop_1: while (((((((*(drv_data)).debugfs_data).create_hw_fences) as i32)) != 0) && (((input_data) > ((0 as u32))))) {
            context = (*(client_info_src)).dma_context;
            seqno = (*(client_info_src)).seqno_cnt;
            { let __lp = ((&raw mut (*(client_info_src)).seqno_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            ret = hw_fence_create(drv_data, hw_fence_client, context, context, seqno, (((&raw mut (hash))) as *mut u64));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error creating HW fence\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_tx_and_signal_clients_wr\0".as_ptr()) as *const u8), (411 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                break '__lbl_exit;
            }
            hw_fence_update_queue(drv_data, hw_fence_client, context, seqno, hash, (0 as u64), (0 as u64), (0 as u32), (0 as i32));
            ret = hw_fence_register_wait_client(drv_data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence), hw_fence_client_dst, context, seqno, (((&raw mut (hash))) as *mut u64), (0 as u64));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to register for wait\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_tx_and_signal_clients_wr\0".as_ptr()) as *const u8), (426 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            signal_id = ((*((((&raw const (dbg_out_clients_signal_map_no_dpu))) as *const hw_fence_out_clients_map)).wrapping_offset((client_id_src) as isize))).ipc_signal_id;
            if ((signal_id) < ((0 as i32))) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            tx_client = (*(drv_data)).ipcc_client_pid;
            rx_client = (*(drv_data)).ipcc_client_vid;
            {
                if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]client:%d tx_client:%d rx_client:%d signal:%d delay:%d in_data%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_tx_and_signal_clients_wr\0".as_ptr()) as *const u8), (448 as i32), client_id_src, tx_client, rx_client, signal_id, ((*(drv_data)).debugfs_data).hw_fence_sim_release_delay, input_data) };
                    }
                }
            }
            hw_fence_ipcc_trigger_signal(drv_data, tx_client, rx_client, ((signal_id) as u32));
            usleep_range(((((*(drv_data)).debugfs_data).hw_fence_sim_release_delay) as u64), ((((((*(drv_data)).debugfs_data).hw_fence_sim_release_delay).wrapping_add((((5 as i32)) as u32)))) as u64));
            ret = hw_fence_destroy_with_hash(drv_data, hw_fence_client, hash);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error destroying HW fence\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_tx_and_signal_clients_wr\0".as_ptr()) as *const u8), (467 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                break '__lbl_exit;
            }
            { let __old = input_data; let __nv = (__old).wrapping_sub(1); input_data = __nv; __old };
        }
    } // label: exit
    return ((count) as i64);
    0 as i64
}

// source line 490
unsafe extern "C" fn hw_fence_dbg_create_wr(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut params: msm_hw_fence_create_params = core::mem::zeroed::<msm_hw_fence_create_params>();
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut client_info: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut hw_dma_fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    static mut hw_fence_dbg_seqno: u64 = (((1 as i32)) as u64);
    let mut client_id: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut hash: u64 = 0 as u64;
    client_id = _get_debugfs_input_client(file, user_buf, count, ppos, (((&raw mut (drv_data))) as *mut *mut hw_fence_driver_data));
    if ((client_id) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    client_info = _get_client_node(drv_data, ((client_id) as u32));
    if (((!(!(client_info).is_null()))) || ((((IS_ERR_OR_NULL((((*(client_info)).client_handle) as *const core::ffi::c_void))) as i32)) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client:%d not registered as debug client\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_create_wr\0".as_ptr()) as *const u8), (508 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    fence = hw_dma_fence_init((((*(client_info)).client_handle) as *mut msm_hw_fence_client), (*(client_info)).dma_context, hw_fence_dbg_seqno);
    if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hw_dma_fence = ((fence) as *mut hw_dma_fence);
    (params).fence = ((fence) as *mut core::ffi::c_void);
    (params).handle = (((&raw mut (hash))) as *mut u64);
    ret = msm_hw_fence_create((*(client_info)).client_handle, (((&raw mut (params))) as *mut msm_hw_fence_create_params));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to create hw_fence for client:%d ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_create_wr\0".as_ptr()) as *const u8), (523 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (*(client_info)).dma_context, hw_fence_dbg_seqno) };
        dma_fence_put(fence);
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { let __old = hw_fence_dbg_seqno; let __nv = (__old).wrapping_add(1); hw_fence_dbg_seqno = __nv; __old };
    (*(hw_dma_fence)).client_handle = (*(client_info)).client_handle;
    return ((count) as i64);
}

// source line 535
#[inline(always)]
unsafe extern "C" fn _dump_fence(mut hw_fence: *mut msm_hw_fence, mut buf: *mut u8, mut len: i32, mut max_size: i32, mut index: u32, mut cnt: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut parents_dump: [u8; 42] = core::mem::zeroed::<[u8; 42]>();
    _dump_fence_helper((((4 as i32)) as u32), hw_fence, (((&raw mut (parents_dump))) as *mut u8), index, cnt);
    ret = scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"[%d]hfence[%u] v:%d err:%u ctx:%llu seq:%llu wait:0x%llx alloc:%d f:0x%llx child_cnt:%d%s ct:%llu tt:%llu wt:%llu ref:0x%x h_synx:%u\n\0".as_ptr()) as *const u8), cnt, index, (*(hw_fence)).valid, (*(hw_fence)).error, (*(hw_fence)).ctx_id, (*(hw_fence)).seq_id, (*(hw_fence)).wait_client_mask, (*(hw_fence)).fence_allocator, (*(hw_fence)).flags, (*(hw_fence)).pending_child_cnt, (((&raw mut (parents_dump))) as *mut u8), (*(hw_fence)).fence_create_time, (*(hw_fence)).fence_trigger_time, (*(hw_fence)).fence_wait_time, (*(hw_fence)).refcount, (*(hw_fence)).h_synx);
    return ret;
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_debug_dump_table(mut prio: u32, mut drv_data: *mut hw_fence_driver_data) {
    let mut i: u32 = 0 as u32;
    let mut cnt: u32 = (0 as u32);
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(drv_data)).hw_fences_tbl_cnt))) { break '__kf_loop_1; }
            hw_fence = (((((*(drv_data)).hw_fences_tbl).wrapping_offset((i) as isize))) as *mut msm_hw_fence);
            if (!(((*(hw_fence)).valid) != 0)) {
                continue '__kf_loop_1;
            }
            hw_fence_debug_dump_fence(prio, hw_fence, ((i) as u64), cnt);
            { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
        }
    }
}

// source line 567
unsafe extern "C" fn dump_single_entry(mut drv_data: *mut hw_fence_driver_data, mut buf: *mut u8, mut index: *mut u32, mut max_size: i32) -> i32 {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut context: u64 = 0 as u64;
    let mut seqno: u64 = 0 as u64;
    let mut hash: u64 = 0 as u64;
    let mut len: i32 = 0 as i32;
    '__lbl_exit: {
        hash = (0 as u64);
        len = (0 as i32);
        context = ((*(drv_data)).debugfs_data).context_rd;
        seqno = ((*(drv_data)).debugfs_data).seqno_rd;
        hw_fence = msm_hw_fence_find(drv_data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client), context, context, seqno, (((&raw mut (hash))) as *mut u64));
        if (!(!(hw_fence).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] no valid hfence found for context:%llu seqno:%llu hash:%llu\0".as_ptr()) as *const u8), ((b"dump_single_entry\0".as_ptr()) as *const u8), (580 as i32), core::ptr::null_mut::<core::ffi::c_void>(), context, seqno, hash) };
            len = scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(len))) as u64), ((b"no valid hfence found for context:%llu seqno:%llu hash:%llu\n\0".as_ptr()) as *const u8), context, seqno, hash);
            break '__lbl_exit;
        }
        len = _dump_fence(hw_fence, buf, len, max_size, ((hash) as u32), (0 as u32));
        hw_fence_destroy_with_hash(drv_data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client), hash);
    } // label: exit
    (*(index)) = (*(drv_data)).hw_fences_tbl_cnt;
    return len;
    0 as i32
}

// source line 598
unsafe extern "C" fn dump_full_table(mut drv_data: *mut hw_fence_driver_data, mut buf: *mut u8, mut index: *mut u32, mut cnt: *mut u32, mut max_size: i32, mut entry_size: i32) -> i32 {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut len: i32 = (0 as i32);
    '__kf_loop_1: while (((({ let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) < ((*(drv_data)).hw_fences_tbl_cnt))) && (((len) < (((max_size).wrapping_sub(entry_size)))))) {
        hw_fence = (((((*(drv_data)).hw_fences_tbl).wrapping_offset(((*(index))) as isize))) as *mut msm_hw_fence);
        if (!(((*(hw_fence)).valid) != 0)) {
            continue '__kf_loop_1;
        }
        { let __old = len; let __nv = __old.wrapping_add(_dump_fence(hw_fence, buf, len, max_size, (*(index)), (*(cnt)))); len = __nv; __nv };
        { let __lp = (cnt) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return len;
}

// source line 617
unsafe extern "C" fn _find_earliest_event(mut drv_data: *mut hw_fence_driver_data, mut start_index: *mut u32, mut start_time: *mut u64) {
    let mut i: u32 = 0 as u32;
    if (((!(!(start_index).is_null()))) || ((!(!(start_time).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params start_index:0x%pK start_time:0x%pK\n\0".as_ptr()) as *const u8), ((b"_find_earliest_event\0".as_ptr()) as *const u8), (624 as i32), core::ptr::null_mut::<core::ffi::c_void>(), start_index, start_time) };
        return;
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(drv_data)).total_events))) { break '__kf_loop_1; }
            let mut time: u64 = ((*((*(drv_data)).events).wrapping_offset((i) as isize))).time;
            if (((time) != 0) && ((((!(((*(start_time))) != 0))) || (((time) < ((*(start_time)))))))) {
                (*(start_time)) = time;
                (*(start_index)) = i;
            }
        }
    }
}

// source line 639
unsafe extern "C" fn _dump_event(mut prio: u32, mut event: *mut msm_hw_fence_event, mut data: *mut u8, mut index: u32) {
    let mut data_cnt: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    if (((!(!(event).is_null()))) || ((!(!(data).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params event:0x%pK data:0x%pK\n\0".as_ptr()) as *const u8), ((b"_dump_event\0".as_ptr()) as *const u8), (646 as i32), core::ptr::null_mut::<core::ffi::c_void>(), event, data) };
        return;
    }
    memset(((data) as *mut core::ffi::c_void), (0 as i32), (108 as u64));
    if (((*(event)).data_cnt) > ((((12 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] event[%d] has invalid data_cnt:%u greater than max_data_cnt:%u\n\0".as_ptr()) as *const u8), ((b"_dump_event\0".as_ptr()) as *const u8), (653 as i32), core::ptr::null_mut::<core::ffi::c_void>(), index, (*(event)).data_cnt, (12 as i32)) };
        data_cnt = (((12 as i32)) as u32);
    } else {
        data_cnt = (*(event)).data_cnt;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (data_cnt))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(scnprintf((data).wrapping_offset((len) as isize), (((((108 as i32)).wrapping_sub(len))) as u64), ((b"%x|\0".as_ptr()) as *const u8), (*((((&raw mut (*(event)).data)) as *mut u32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
        }
    }
    {
        if (((msm_hw_fence_debug_level) & (prio))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgd:%s:%d][%d][cpu:%d][%llu] data[%d]:%s\n\0".as_ptr()) as *const u8), ((b"_dump_event\0".as_ptr()) as *const u8), (663 as i32), index, (*(event)).cpu, (*(event)).time, (*(event)).data_cnt, data) };
            }
        }
    }
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_debug_dump_events(mut prio: u32, mut drv_data: *mut hw_fence_driver_data) {
    let mut data: [u8; 108] = core::mem::zeroed::<[u8; 108]>();
    let mut start_index: u32 = 0 as u32;
    let mut start_time: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    if (!(!((*(drv_data)).events).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] events not supported\n\0".as_ptr()) as *const u8), ((b"hw_fence_debug_dump_events\0".as_ptr()) as *const u8), (674 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return;
    }
    _find_earliest_event(drv_data, (((&raw mut (start_index))) as *mut u32), (((&raw mut (start_time))) as *mut u64));
    {
        i = ((start_index) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(drv_data)).total_events))) && ((((*((*(drv_data)).events).wrapping_offset((i) as isize))).time) != 0))) { break '__kf_loop_1; }
            _dump_event(prio, (((((*(drv_data)).events).wrapping_offset((i) as isize))) as *mut msm_hw_fence_event), (((&raw mut (data))) as *mut u8), ((i) as u32));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (start_index))) { break '__kf_loop_2; }
            _dump_event(prio, (((((*(drv_data)).events).wrapping_offset((i) as isize))) as *mut msm_hw_fence_event), (((&raw mut (data))) as *mut u8), ((i) as u32));
        }
    }
}

// source line 692
unsafe extern "C" fn hw_fence_dbg_dump_events_rd(mut file: *mut file, mut user_buf: *mut u8, mut user_buf_size: u64, mut ppos: *mut i64) -> i64 {
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut entry_size: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut data: [u8; 108] = core::mem::zeroed::<[u8; 108]>();
    static mut start_time: u64 = 0 as u64;
    static mut index: i32 = 0 as i32;
    static mut start_index: i32 = 0 as i32;
    static mut wraparound: bool = false;
    '__lbl_exit: {
        entry_size = (((32u64)) as u32);
        max_size = (((4096 as i32)) as u32);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        len = (0 as i32);
        if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unexpected data file:0x%pK private_data:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (705 as i32), core::ptr::null_mut::<core::ffi::c_void>(), file, (if !(file).is_null() { (*(file)).private_data } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        drv_data = (((*(file)).private_data) as *mut hw_fence_driver_data);
        if (!(!((*(drv_data)).events).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] events not supported\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (711 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (((((wraparound) as i32)) != 0) && (((index) >= (start_index)))) {
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]no more data index:%d total_events:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (717 as i32), index, (*(drv_data)).total_events) };
                    }
                }
            }
            start_time = (0 as u64);
            index = (0 as i32);
            wraparound = ((0 as i32)) != 0;
            return (0 as i64);
        }
        if ((user_buf_size) < (((entry_size) as u64))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Not enough buff size:%zu to dump entries:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (726 as i32), core::ptr::null_mut::<core::ffi::c_void>(), user_buf_size, entry_size) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(buf).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (!((start_time) != 0)) {
            _find_earliest_event(drv_data, (((((&raw mut (start_index))) as *mut i32)) as *mut u32), (((&raw mut (start_time))) as *mut u64));
            index = start_index;
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]events:0x%pK start_index:%d start_time:%llu total_events:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (739 as i32), (*(drv_data)).events, start_index, start_time, (*(drv_data)).total_events) };
                    }
                }
            }
        }
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]++ dump_events index:%d qtime:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (742 as i32), index, hw_fence_get_qtime(drv_data)) };
                }
            }
        }
        '__kf_loop_1: while (((((!(wraparound))) || (((index) < (start_index))))) && (((((len) as u32)) < (((max_size).wrapping_sub(entry_size)))))) {
            if (((*((*(drv_data)).events).wrapping_offset((index) as isize))).time) != 0 {
                _dump_event((((4 as i32)) as u32), (((((*(drv_data)).events).wrapping_offset((index) as isize))) as *mut msm_hw_fence_event), (((&raw mut (data))) as *mut u8), ((index) as u32));
                { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(((len) as u32)))) as u64), ((b"[%d][cpu:%d][%llu] data[%d]:%s\n\0".as_ptr()) as *const u8), index, ((*((*(drv_data)).events).wrapping_offset((index) as isize))).cpu, ((*((*(drv_data)).events).wrapping_offset((index) as isize))).time, ((*((*(drv_data)).events).wrapping_offset((index) as isize))).data_cnt, (((&raw mut (data))) as *mut u8))); len = __nv; __nv };
            }
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
            if ((((index) as u32)) >= ((*(drv_data)).total_events)) {
                index = (0 as i32);
                wraparound = ((1 as i32)) != 0;
            }
        }
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-- dump_events: index:%d qtime:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (759 as i32), index, hw_fence_get_qtime(drv_data)) };
                }
            }
        }
        if ((((len) < ((0 as i32)))) || (((((len) as u64)) > (user_buf_size)))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] len:%d invalid buff size:%zu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (762 as i32), core::ptr::null_mut::<core::ffi::c_void>(), len, user_buf_size) };
            len = (0 as i32);
        }
        if ((len) == ((0 as i32))) {
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]not printing anything to output because len:0 buf_size:%zu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (768 as i32), user_buf_size) };
                    }
                }
            }
            break '__lbl_exit;
        }
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to copy to user!\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_events_rd\0".as_ptr()) as *const u8), (773 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            len = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: exit
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
    0 as i64
}

// source line 783
unsafe extern "C" fn _dump_queue_header(mut drv_data: *mut hw_fence_driver_data, mut prio: u32, mut queue: *mut msm_hw_fence_queue, mut client_id: i32, mut queue_type: i32, mut rd_idx_ptr: *mut *mut u32, mut wr_idx_ptr: *mut *mut u32, mut tx_wm_ptr: *mut *mut u32) -> i32 {
    if (((((((((!(!(drv_data).is_null()))) || ((!(!(queue).is_null()))))) || ((!(!(rd_idx_ptr).is_null()))))) || ((!(!(wr_idx_ptr).is_null()))))) || ((!(!(tx_wm_ptr).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK q:0x%pK rd_idx:0x%pK wr_idx:0x%pK tx_wm:0x%pK\n\0".as_ptr()) as *const u8), ((b"_dump_queue_header\0".as_ptr()) as *const u8), (789 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, queue, rd_idx_ptr, wr_idx_ptr, tx_wm_ptr) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_get_queue_idx_ptrs(drv_data, (*(queue)).va_header, rd_idx_ptr, wr_idx_ptr, tx_wm_ptr);
    {
        if (((msm_hw_fence_debug_level) & (prio))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgd:%s:%d]Client:%d %s q_sz_bytes:%u rd_idx:%u wr_idx:%u tx_wm:%u skips:%s start:%u factor:%u\n\0".as_ptr()) as *const u8), ((b"_dump_queue_header\0".as_ptr()) as *const u8), (799 as i32), client_id, _get_queue_type(queue_type), (*(queue)).q_size_bytes, (*((*(rd_idx_ptr)))), (*((*(wr_idx_ptr)))), (*((*(tx_wm_ptr)))), (if ((((*(queue)).skip_wr_idx) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (*(queue)).rd_wr_idx_start, (*(queue)).rd_wr_idx_factor) };
            }
        }
    }
    return (0 as i32);
}

// source line 804
unsafe extern "C" fn _dump_queue_payload(mut prio: u32, mut queue: *mut msm_hw_fence_queue, mut index: i32, mut queue_type: i32) -> *mut msm_hw_fence_queue_payload {
    let mut payload: *mut msm_hw_fence_queue_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue_payload);
    let mut read_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut timestamp: u64 = 0 as u64;
    read_ptr = ((((*(queue)).va_queue) as *mut u32)).wrapping_offset((((((index) as u64)).wrapping_mul((16 as u64)))) as isize);
    payload = ((read_ptr) as *mut msm_hw_fence_queue_payload);
    timestamp = (((((*(payload)).timestamp_lo) as u64)) | ((((((*(payload)).timestamp_hi) as u64)) << (((32 as i32)) as u32))));
    {
        if (((msm_hw_fence_debug_level) & (prio))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgd:%s:%d]%s[%d]: hash:%llu ctx:%llu seqno:%llu f:%llu d:%llu err:%u time:%llu type:%u\n\0".as_ptr()) as *const u8), ((b"_dump_queue_payload\0".as_ptr()) as *const u8), (817 as i32), _get_queue_type(queue_type), index, (*(payload)).hash, (*(payload)).ctxt_id, (*(payload)).seqno, (*(payload)).flags, (*(payload)).client_data, (*(payload)).error, timestamp, (((*(payload)).r#type) as i32)) };
            }
        }
    }
    return payload;
}

// source line 822
unsafe extern "C" fn _dump_queue(mut drv_data: *mut hw_fence_driver_data, mut prio: u32, mut hw_fence_client: *mut msm_hw_fence_client, mut queue_type: i32) {
    let mut queue: *mut msm_hw_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue);
    let mut queue_entries: u32 = 0 as u32;
    let mut rd_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut wr_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tx_wm_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    queue = (((((((&raw mut (*(hw_fence_client)).queues)) as *mut msm_hw_fence_queue)).wrapping_offset((queue_type) as isize))) as *mut msm_hw_fence_queue);
    if ((((((((queue_type) > ((*(hw_fence_client)).queues_num))) || ((!(!(queue).is_null()))))) || ((!(!((*(queue)).va_header).is_null()))))) || ((!(!((*(queue)).va_queue).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Cannot dump client:%d q_type:%s q_ptr:0x%pK q_header:0x%pK q_va:0x%pK\n\0".as_ptr()) as *const u8), ((b"_dump_queue\0".as_ptr()) as *const u8), (835 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, _get_queue_type(queue_type), queue, (if !(queue).is_null() { (*(queue)).va_header } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) }), (if !(queue).is_null() { (*(queue)).va_queue } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) };
        return;
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    _dump_queue_header(drv_data, prio, queue, (((*(hw_fence_client)).client_id) as i32), queue_type, (((&raw mut (rd_idx_ptr))) as *mut *mut u32), (((&raw mut (wr_idx_ptr))) as *mut *mut u32), (((&raw mut (tx_wm_ptr))) as *mut *mut u32));
    queue_entries = (({ let __a: u64 = (((*(queue)).q_size_bytes) as u64); let __b: u64 = (64u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (queue_entries))) { break '__kf_loop_1; }
            _dump_queue_payload(prio, queue, i, queue_type);
        }
    }
}

// source line 849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_debug_dump_queues(mut drv_data: *mut hw_fence_driver_data, mut prio: u32, mut hw_fence_client: *mut msm_hw_fence_client) {
    if (!(!(hw_fence_client).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid params client:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_debug_dump_queues\0".as_ptr()) as *const u8), (853 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hw_fence_client) };
        return;
    }
    if (((*(hw_fence_client)).queues_num) == ((2 as i32))) {
        _dump_queue(drv_data, prio, hw_fence_client, (1 as i32));
    }
    _dump_queue(drv_data, prio, hw_fence_client, (0 as i32));
}

// source line 872
unsafe extern "C" fn hw_fence_dbg_dump_queues_wr(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut client_id: i32 = _get_debugfs_input_client_with_min(file, user_buf, count, ppos, (((&raw mut (drv_data))) as *mut *mut hw_fence_driver_data), (0 as i32));
    if ((client_id) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ((*(drv_data)).debugfs_data).client_id_rd = ((client_id) as u32);
    return ((count) as i64);
}

// source line 899
unsafe extern "C" fn hw_fence_dbg_dump_queues_rd(mut file: *mut file, mut user_buf: *mut u8, mut user_buf_size: u64, mut ppos: *mut i64) -> i64 {
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut queue: *mut msm_hw_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue);
    let mut entry_size: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut client_id: u32 = 0 as u32;
    let mut queue_entries: u32 = 0 as u32;
    let mut queues_num: u32 = 0 as u32;
    let mut rd_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut wr_idx_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tx_wm_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut payload: *mut msm_hw_fence_queue_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue_payload);
    let mut timestamp: u64 = 0 as u64;
    static mut index: u32 = 0 as u32;
    static mut queue_type: u32 = 0 as u32;
    static mut qhdr_dumped: bool = false;
    '__lbl_exit: {
        entry_size = (((78u64)) as u32);
        max_size = (((4096 as i32)) as u32);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        len = (0 as i32);
        if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unexpected data file:0x%pK private_data:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_queues_rd\0".as_ptr()) as *const u8), (914 as i32), core::ptr::null_mut::<core::ffi::c_void>(), file, (if !(file).is_null() { (*(file)).private_data } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        drv_data = (((*(file)).private_data) as *mut hw_fence_driver_data);
        client_id = ((*(drv_data)).debugfs_data).client_id_rd;
        if ((client_id) == ((0 as u32))) {
            queue = (((((((&raw mut (*(drv_data)).ctrl_queues)) as *mut msm_hw_fence_queue)).wrapping_offset((queue_type) as isize))) as *mut msm_hw_fence_queue);
            queues_num = (((2 as i32)) as u32);
        } else {
            if (!(!((*((*(drv_data)).clients).wrapping_offset((client_id) as isize))).is_null())) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client %d not initialized\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_queues_rd\0".as_ptr()) as *const u8), (925 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            hw_fence_client = (*((*(drv_data)).clients).wrapping_offset((client_id) as isize));
            queue = (((((((&raw mut (*(hw_fence_client)).queues)) as *mut msm_hw_fence_queue)).wrapping_offset((queue_type) as isize))) as *mut msm_hw_fence_queue);
            queues_num = (((*(hw_fence_client)).queues_num) as u32);
        }
        queue_entries = (({ let __a: u64 = (((*(queue)).q_size_bytes) as u64); let __b: u64 = (64u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        if ((queue_type) >= (queues_num)) {
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]no more data client_id:%d q_num:%u q_entries:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_queues_rd\0".as_ptr()) as *const u8), (936 as i32), client_id, queues_num, queue_entries) };
                    }
                }
            }
            queue_type = (0 as u32);
            index = (0 as u32);
            return (0 as i64);
        }
        if (((((!(!(queue).is_null()))) || ((!(!((*(queue)).va_header).is_null()))))) || ((!(!((*(queue)).va_queue).is_null())))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client:%d %s q_ptr:0x%pK qhdr_va:0x%pK q_va:0x%pK uninitialized\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_queues_rd\0".as_ptr()) as *const u8), (945 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, _get_queue_type(((queue_type) as i32)), queue, (if !(queue).is_null() { (*(queue)).va_header } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) }), (if !(queue).is_null() { (*(queue)).va_queue } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((user_buf_size) < (((entry_size) as u64))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Not enough buff size:%zu to dump entries:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_queues_rd\0".as_ptr()) as *const u8), (951 as i32), core::ptr::null_mut::<core::ffi::c_void>(), user_buf_size, entry_size) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((max_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((max_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u8);
        if (!(!(buf).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (!(qhdr_dumped)) {
            {
                {
                }
                core::arch::asm!("dsb sy", options(nostack));
            }
            _dump_queue_header(drv_data, (((4 as i32)) as u32), queue, ((client_id) as i32), ((queue_type) as i32), (((&raw mut (rd_idx_ptr))) as *mut *mut u32), (((&raw mut (wr_idx_ptr))) as *mut *mut u32), (((&raw mut (tx_wm_ptr))) as *mut *mut u32));
            { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(((len) as u32)))) as u64), ((b"Client:%d %s q_sz_bytes:%u rd_idx:%u wr_idx:%u tx_wm:%u skips:%s start:%u factor:%u\n\0".as_ptr()) as *const u8), client_id, _get_queue_type(((queue_type) as i32)), (*(queue)).q_size_bytes, (*(rd_idx_ptr)), (*(wr_idx_ptr)), (*(tx_wm_ptr)), (if ((((*(queue)).skip_wr_idx) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (*(queue)).rd_wr_idx_start, (*(queue)).rd_wr_idx_factor)); len = __nv; __nv };
            qhdr_dumped = ((1 as i32)) != 0;
        }
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((((index) < (queue_entries))) && (((((len) as u32)) < (((max_size).wrapping_sub(entry_size))))))) { break '__kf_loop_1; }
                payload = _dump_queue_payload((((4 as i32)) as u32), queue, ((index) as i32), ((queue_type) as i32));
                if (!(((((((((((((((((((*(payload)).hash) != 0) || (((*(payload)).ctxt_id) != 0))) || (((*(payload)).seqno) != 0))) || (((*(payload)).flags) != 0))) || (((*(payload)).client_data) != 0))) || (((*(payload)).error) != 0))) || (((*(payload)).timestamp_lo) != 0))) || (((*(payload)).timestamp_hi) != 0))) || (((((*(payload)).r#type) as i32)) != 0)))) {
                    continue '__kf_loop_1;
                }
                timestamp = (((((*(payload)).timestamp_lo) as u64)) | ((((((*(payload)).timestamp_hi) as u64)) << (((32 as i32)) as u32))));
                { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((max_size).wrapping_sub(((len) as u32)))) as u64), ((b"%s[%d]: hash:%llu ctx:%llu seqno:%llu f:%llu d:%llu err:%u time:%llu type:%u\n\0".as_ptr()) as *const u8), _get_queue_type(((queue_type) as i32)), index, (*(payload)).hash, (*(payload)).ctxt_id, (*(payload)).seqno, (*(payload)).flags, (*(payload)).client_data, (*(payload)).error, timestamp, (((*(payload)).r#type) as i32))); len = __nv; __nv };
            }
        }
        if ((index) >= (queue_entries)) {
            index = (0 as u32);
            { let __old = queue_type; let __nv = (__old).wrapping_add(1); queue_type = __nv; __old };
            qhdr_dumped = ((0 as i32)) != 0;
        }
        if ((((len) <= ((0 as i32)))) || (((((len) as u64)) > (user_buf_size)))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] len:%d invalid buff size:%zu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_queues_rd\0".as_ptr()) as *const u8), (994 as i32), core::ptr::null_mut::<core::ffi::c_void>(), len, user_buf_size) };
            len = (0 as i32);
            break '__lbl_exit;
        }
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to copy to user!\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_queues_rd\0".as_ptr()) as *const u8), (1000 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            len = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: exit
    kvfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
    0 as i64
}

// source line 1022
unsafe extern "C" fn hw_fence_dbg_dump_table_rd(mut file: *mut file, mut user_buf: *mut u8, mut user_buf_size: u64, mut ppos: *mut i64) -> i64 {
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut entry_size: i32 = 0 as i32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut max_size: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut index: u32 = 0 as u32;
    static mut cnt: u32 = 0 as u32;
    '__lbl_exit: {
        entry_size = (((134u64)) as i32);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        len = (0 as i32);
        max_size = (4096 as i32);
        if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unexpected data file:0x%pK private_data:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_rd\0".as_ptr()) as *const u8), (1033 as i32), core::ptr::null_mut::<core::ffi::c_void>(), file, (if !(file).is_null() { (*(file)).private_data } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        drv_data = (((*(file)).private_data) as *mut hw_fence_driver_data);
        if (!(!((*(drv_data)).hw_fences_tbl).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to dump table: Null fence table\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_rd\0".as_ptr()) as *const u8), (1039 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((index) >= ((*(drv_data)).hw_fences_tbl_cnt)) {
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]no more data index:%d cnt:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_rd\0".as_ptr()) as *const u8), (1044 as i32), index, (*(drv_data)).hw_fences_tbl_cnt) };
                    }
                }
            }
            index = { let __v: u32 = (0 as u32); cnt = __v; __v };
            return (0 as i64);
        }
        if ((user_buf_size) < (((entry_size) as u64))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Not enough buff size:%lu to dump entries:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_rd\0".as_ptr()) as *const u8), (1051 as i32), core::ptr::null_mut::<core::ffi::c_void>(), user_buf_size, entry_size) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(buf).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        len = (if (((((*(drv_data)).debugfs_data).entry_rd) as i32)) != 0 { dump_single_entry(drv_data, buf, (((&raw mut (index))) as *mut u32), max_size) } else { dump_full_table(drv_data, buf, (((&raw mut (index))) as *mut u32), (((&raw mut (cnt))) as *mut u32), max_size, entry_size) });
        if ((((len) < ((0 as i32)))) || (((((len) as u64)) > (user_buf_size)))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] len:%d invalid buff size:%zu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_rd\0".as_ptr()) as *const u8), (1064 as i32), core::ptr::null_mut::<core::ffi::c_void>(), len, user_buf_size) };
            len = (0 as i32);
        }
        if ((len) == ((0 as i32))) {
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]not printing anything to output because len:0 buf_size:%zu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_rd\0".as_ptr()) as *const u8), (1070 as i32), user_buf_size) };
                    }
                }
            }
            break '__lbl_exit;
        }
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to copy to user!\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_rd\0".as_ptr()) as *const u8), (1075 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            len = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: exit
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
    0 as i64
}

// source line 1099
unsafe extern "C" fn hw_fence_dbg_dump_table_wr(mut file: *mut file, mut user_buf: *const u8, mut user_buf_size: u64, mut ppos: *mut i64) -> i64 {
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut param_0: u64 = 0 as u64;
    let mut param_1: u64 = 0 as u64;
    let mut buf: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut num_input_params: i32 = 0 as i32;
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unexpected data file:0x%pK private_data:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_wr\0".as_ptr()) as *const u8), (1109 as i32), core::ptr::null_mut::<core::ffi::c_void>(), file, (if !(file).is_null() { (*(file)).private_data } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    drv_data = (((*(file)).private_data) as *mut hw_fence_driver_data);
    if ((user_buf_size) >= ((24u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] wrong size:%lu size:%lu\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_wr\0".as_ptr()) as *const u8), (1115 as i32), core::ptr::null_mut::<core::ffi::c_void>(), user_buf_size, (24u64)) };
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), user_buf_size)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((user_buf_size) as isize)) = (0 as u8);
    num_input_params = sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%llu %llu\0".as_ptr()) as *const u8), (((&raw mut (param_0))) as *mut u64), (((&raw mut (param_1))) as *mut u64));
    if ((num_input_params) == ((2 as i32))) {
        ((*(drv_data)).debugfs_data).context_rd = param_0;
        ((*(drv_data)).debugfs_data).seqno_rd = param_1;
        ((*(drv_data)).debugfs_data).entry_rd = ((1 as i32)) != 0;
    } else {
        if ((num_input_params) == ((1 as i32))) {
            ((*(drv_data)).debugfs_data).context_rd = (0 as u64);
            ((*(drv_data)).debugfs_data).seqno_rd = (0 as u64);
            ((*(drv_data)).debugfs_data).entry_rd = ((0 as i32)) != 0;
        } else {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid num params:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_dump_table_wr\0".as_ptr()) as *const u8), (1136 as i32), core::ptr::null_mut::<core::ffi::c_void>(), num_input_params) };
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
    }
    return ((user_buf_size) as i64);
}

// source line 1144
#[inline(always)]
unsafe extern "C" fn _cleanup_fences(mut i: i32, mut fences: *mut *mut dma_fence, mut fences_lock: *mut *mut spinlock) {
    let mut dma_fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut fence_idx: i32 = 0 as i32;
    {
        fence_idx = i;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = fence_idx; let __nv = (__old).wrapping_sub(1); fence_idx = __nv; __old }; }
            if !(((fence_idx) >= ((0 as i32)))) { break '__kf_loop_1; }
            kfree((((*(fences_lock).wrapping_offset((fence_idx) as isize))) as *const core::ffi::c_void));
            dma_fence = to_hw_dma_fence((*(fences).wrapping_offset((fence_idx) as isize)));
            kfree(((dma_fence) as *const core::ffi::c_void));
        }
    }
    kfree(((fences_lock) as *const core::ffi::c_void));
    kfree(((fences) as *const core::ffi::c_void));
}

// source line 1172
unsafe extern "C" fn hw_fence_dbg_create_join_fence(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut fence_array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut fence_array_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut client_info_src: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut client_info_dst: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut hw_fence_dbg_seqno: u64 = 0 as u64;
    let mut client_id_src: i32 = 0 as i32;
    let mut client_id_dst: i32 = 0 as i32;
    let mut params: msm_hw_fence_create_params = core::mem::zeroed::<msm_hw_fence_create_params>();
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut hash: u64 = 0 as u64;
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut tx_client: i32 = 0 as i32;
    let mut rx_client: i32 = 0 as i32;
    let mut signal_id: i32 = 0 as i32;
    let mut num_fences: i32 = 0 as i32;
    let mut fences: *mut *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
    let mut fences_lock: *mut *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut spinlock);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut dma_fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        hw_fence_dbg_seqno = (((1 as i32)) as u64);
        ret = (0 as i32);
        num_fences = (3 as i32);
        fences = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
        fences_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut spinlock);
        if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unexpected data file:0x%pK private_data:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_create_join_fence\0".as_ptr()) as *const u8), (1194 as i32), core::ptr::null_mut::<core::ffi::c_void>(), file, (if !(file).is_null() { (*(file)).private_data } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        drv_data = (((*(file)).private_data) as *mut hw_fence_driver_data);
        client_id_src = (2 as i32);
        client_id_dst = (3 as i32);
        client_info_src = _get_client_node(drv_data, ((client_id_src) as u32));
        client_info_dst = _get_client_node(drv_data, ((client_id_dst) as u32));
        if (((((((!(!(client_info_src).is_null()))) || ((((IS_ERR_OR_NULL((((*(client_info_src)).client_handle) as *const core::ffi::c_void))) as i32)) != 0))) || ((!(!(client_info_dst).is_null()))))) || ((((IS_ERR_OR_NULL((((*(client_info_dst)).client_handle) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client_src:%d or client:%d is not register as debug client\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_create_join_fence\0".as_ptr()) as *const u8), (1205 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id_src, client_id_dst) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        hw_fence_client = (((*(client_info_src)).client_handle) as *mut msm_hw_fence_client);
        fences_lock = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut spinlock);
        if (!(!(fences_lock).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        fences = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut *mut dma_fence);
        if (!(!(fences).is_null())) {
            kfree(((fences_lock) as *const core::ffi::c_void));
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_fences))) { break '__kf_loop_1; }
                (*(fences_lock).wrapping_offset((i) as isize)) = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut spinlock);
                if (!(!((*(fences_lock).wrapping_offset((i) as isize))).is_null())) {
                    _cleanup_fences(i, fences, fences_lock);
                    return ((((12 as i32)).wrapping_neg()) as i64);
                }
                dma_fence = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut hw_dma_fence);
                if (!(!(dma_fence).is_null())) {
                    _cleanup_fences(i, fences, fences_lock);
                    return ((((12 as i32)).wrapping_neg()) as i64);
                }
                (*(fences).wrapping_offset((i) as isize)) = (((&raw mut (*(dma_fence)).base)) as *mut dma_fence);
                {
                    spinlock_check((*(fences_lock).wrapping_offset((i) as isize)));
                    (*((*(fences_lock).wrapping_offset((i) as isize)))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                dma_fence_init((*(fences).wrapping_offset((i) as isize)), (((((&raw mut (hw_fence_dbg_ops))) as *mut dma_fence_ops)) as *const dma_fence_ops), (*(fences_lock).wrapping_offset((i) as isize)), (*(client_info_src)).dma_context, ((hw_fence_dbg_seqno).wrapping_add(((i) as u64))));
            }
        }
        fence_array = dma_fence_array_create(num_fences, fences, (*(client_info_src)).dma_context, ((((hw_fence_dbg_seqno).wrapping_add(((num_fences) as u64)))) as u32));
        if (!(!(fence_array).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error creating fence_array\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_create_join_fence\0".as_ptr()) as *const u8), (1246 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            _cleanup_fences(((num_fences).wrapping_sub((1 as i32))), fences, fences_lock);
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_fences))) { break '__kf_loop_2; }
                (params).fence = (((*(fences).wrapping_offset((i) as isize))) as *mut core::ffi::c_void);
                (params).handle = (((&raw mut (hash))) as *mut u64);
                ret = msm_hw_fence_create((*(client_info_src)).client_handle, (((&raw mut (params))) as *mut msm_hw_fence_create_params));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error creating HW fence\n\0".as_ptr()) as *const u8), ((b"hw_fence_dbg_create_join_fence\0".as_ptr()) as *const u8), (1258 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                    count = ((((22 as i32)).wrapping_neg()) as u64);
                    break '__lbl_error;
                }
                hw_fence_update_queue(drv_data, hw_fence_client, (*(client_info_src)).dma_context, ((hw_fence_dbg_seqno).wrapping_add(((i) as u64))), hash, (0 as u64), (0 as u64), (0 as u32), (0 as i32));
            }
        }
        fence_array_fence = (((&raw mut (*(fence_array)).base)) as *mut dma_fence);
        msm_hw_fence_wait_update_v2((*(client_info_dst)).client_handle, (((&raw mut (fence_array_fence))) as *mut *mut dma_fence), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (((1 as i32)) as u32), ((1 as i32)) != 0);
        signal_id = ((*((((&raw const (dbg_out_clients_signal_map_no_dpu))) as *const hw_fence_out_clients_map)).wrapping_offset((client_id_src) as isize))).ipc_signal_id;
        if ((signal_id) < ((0 as i32))) {
            count = ((((22 as i32)).wrapping_neg()) as u64);
            break '__lbl_error;
        }
        tx_client = (((*(drv_data)).ipcc_client_pid) as i32);
        rx_client = (((*(drv_data)).ipcc_client_vid) as i32);
        hw_fence_ipcc_trigger_signal(drv_data, ((tx_client) as u32), ((rx_client) as u32), ((signal_id) as u32));
        usleep_range(((((*(drv_data)).debugfs_data).hw_fence_sim_release_delay) as u64), ((((((*(drv_data)).debugfs_data).hw_fence_sim_release_delay).wrapping_add((((5 as i32)) as u32)))) as u64));
    } // label: error
    dma_fence_put((((&raw mut (*(fence_array)).base)) as *mut dma_fence));
    kfree(((fences_lock) as *const core::ffi::c_void));
    return ((count) as i64);
    0 as i64
}

// source line 1301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn process_validation_client_loopback(mut drv_data: *mut hw_fence_driver_data, mut client_id: i32) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    if ((((client_id) < ((8 as i32)))) || (((client_id) > ((14 as i32))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client_id: %d min: %d max: %d\n\0".as_ptr()) as *const u8), ((b"process_validation_client_loopback\0".as_ptr()) as *const u8), (1308 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (8 as i32), (14 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(drv_data)).clients_register_lock)) as *mut mutex));
    if (!(!((*((*(drv_data)).clients).wrapping_offset((client_id) as isize))).is_null())) {
        mutex_unlock((((&raw mut (*(drv_data)).clients_register_lock)) as *mut mutex));
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Processing workaround for unregistered val client:%d\n\0".as_ptr()) as *const u8), ((b"process_validation_client_loopback\0".as_ptr()) as *const u8), (1316 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_client = (*((*(drv_data)).clients).wrapping_offset((client_id) as isize));
    {
        if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]Processing validation client workaround client_id:%d\n\0".as_ptr()) as *const u8), ((b"process_validation_client_loopback\0".as_ptr()) as *const u8), (1322 as i32), client_id) };
            }
        }
    }
    atomic_set((((&raw mut (*(hw_fence_client)).val_signal)) as *mut atomic_t), (1 as i32));
    __wake_up((((&raw mut (*(hw_fence_client)).wait_queue)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    mutex_unlock((((&raw mut (*(drv_data)).clients_register_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1335
unsafe extern "C" fn _process_val_signal(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut fence: *mut dma_fence, mut hash: u64, mut mask: u64, mut error: *mut u32) -> i64 {
    let mut payload: msm_hw_fence_queue_payload = core::mem::zeroed::<msm_hw_fence_queue_payload>();
    let mut read: i32 = (1 as i32);
    let mut queue_type: i32 = (1 as i32);
    let mut context: u64 = 0 as u64;
    let mut seqno: u64 = 0 as u64;
    atomic_set((((&raw mut (*(hw_fence_client)).val_signal)) as *mut atomic_t), (0 as i32));
    context = (if !(fence).is_null() { (*(fence)).context } else { (0 as u64) });
    seqno = (if !(fence).is_null() { (*(fence)).seqno } else { (0 as u64) });
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]Client_id:%u attempting to process signalled fence:%llu\n\0".as_ptr()) as *const u8), ((b"_process_val_signal\0".as_ptr()) as *const u8), (1349 as i32), (*(hw_fence_client)).client_id, hash) };
            }
        }
    }
    '__kf_loop_1: while (read) != 0 {
        read = hw_fence_read_queue(drv_data, hw_fence_client, (((&raw mut (payload))) as *mut msm_hw_fence_queue_payload), queue_type);
        if ((read) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unable to read client rxq client_id:%u\n\0".as_ptr()) as *const u8), ((b"_process_val_signal\0".as_ptr()) as *const u8), (1354 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id) };
            break '__kf_loop_1;
        }
        {
            if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]Client_id: %u rxq read: hash:%llu, flags:%llu, error:%u\n\0".as_ptr()) as *const u8), ((b"_process_val_signal\0".as_ptr()) as *const u8), (1358 as i32), (*(hw_fence_client)).client_id, (payload).hash, (payload).flags, (payload).error) };
                }
            }
        }
        if ((((((!(fence).is_null()) && ((((payload).ctxt_id) == (context))))) && ((((payload).seqno) == (seqno))))) || ((((mask) != 0) && (((((mask) & (hash))) == (((mask) & ((payload).hash)))))))) {
            (*(error)) = (payload).error;
            if ((read) > ((0 as i32))) {
                {
                    if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]Client:%d has non-empty rxq, set val_signal flag\n\0".as_ptr()) as *const u8), ((b"_process_val_signal\0".as_ptr()) as *const u8), (1365 as i32), (*(hw_fence_client)).client_id) };
                        }
                    }
                }
                atomic_set((((&raw mut (*(hw_fence_client)).val_signal)) as *mut atomic_t), (1 as i32));
            }
            return (0 as i64);
        }
    }
    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] fence received: hash:%llu ctx:%llu seq:%llu did not match expected fence\n\0".as_ptr()) as *const u8), ((b"_process_val_signal\0".as_ptr()) as *const u8), (1374 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (payload).hash, (payload).ctxt_id, (payload).seqno) };
    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Client_id:%u fence expected: hash:%llu ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"_process_val_signal\0".as_ptr()) as *const u8), (1376 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, hash, context, seqno) };
    return ((((22 as i32)).wrapping_neg()) as i64);
}

// source line 1381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_debug_wait_val(mut drv_data: *mut hw_fence_driver_data, mut hw_fence_client: *mut msm_hw_fence_client, mut fence: *mut dma_fence, mut hash: u64, mut mask: u64, mut timeout_ms: u64, mut error: *mut u32) -> i32 {
    let mut cur_ktime: i64 = 0 as i64;
    let mut exp_ktime: i64 = 0 as i64;
    let mut ret: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = ((22 as i32)).wrapping_neg();
                if (((!(!(hw_fence_client).is_null()))) || ((!(!(drv_data).is_null())))) {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client\n\0".as_ptr()) as *const u8), ((b"hw_fence_debug_wait_val\0".as_ptr()) as *const u8), (1389 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                    return ((22 as i32)).wrapping_neg();
                }
                exp_ktime = ktime_add_ms(ktime_get(), timeout_ms);
                {
                    if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]Client_id:%u attempting to wait on fence:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_debug_wait_val\0".as_ptr()) as *const u8), (1395 as i32), (*(hw_fence_client)).client_id, hash) };
                        }
                    }
                }
                '__kf_loop_1: while (ret) != 0 {
                    '__kf_loop_2: loop {
                        '__kf_dw_2: {
                            ret = (({ let mut __ret: i64 = ((msecs_to_jiffies(((timeout_ms) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((atomic_read((((((&raw mut (*(hw_fence_client)).val_signal)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies(((timeout_ms) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_203: loop {
        __int = prepare_to_wait_event((((&raw mut (*(hw_fence_client)).wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = ((atomic_read((((((&raw mut (*(hw_fence_client)).val_signal)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = ((atomic_read((((((&raw mut (*(hw_fence_client)).val_signal)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (*(hw_fence_client)).wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                            cur_ktime = ktime_get();
                        }
                        if !(((((((atomic_read((((((&raw mut (*(hw_fence_client)).val_signal)) as *mut atomic_t)) as *const atomic_t))) <= ((0 as i32)))) && (((ret) == ((0 as i32)))))) && (((ktime_compare(((exp_ktime).wrapping_sub(cur_ktime)), ktime_set((0 as i64), (0 as u64)))) > ((0 as i32)))))) { break '__kf_loop_2; }
                    }
                    if (!((ret) != 0)) {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Client_id: %u timed out waiting for the client signal %llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_debug_wait_val\0".as_ptr()) as *const u8), (1407 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, timeout_ms) };
                        dma_fence_put(fence);
                        return ((110 as i32)).wrapping_neg();
                    }
                    ret = ((_process_val_signal(drv_data, hw_fence_client, fence, hash, mask, error)) as i32);
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_debug_debugfs_register(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut debugfs_root: *mut dentry = debugfs_create_dir(((b"hw_fence\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if IS_ERR_OR_NULL(((debugfs_root) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] debugfs_root create_dir fail, error %ld\n\0".as_ptr()) as *const u8), ((b"hw_fence_debug_debugfs_register\0".as_ptr()) as *const u8), (1468 as i32), core::ptr::null_mut::<core::ffi::c_void>(), __kforge_ptr_err(((debugfs_root) as *const core::ffi::c_void))) };
        ((*(drv_data)).debugfs_data).root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        return ((22 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut ((*(drv_data)).debugfs_data).clients_list_lock)) as *mut mutex), ((b"&drv_data->debugfs_data.clients_list_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut ((*(drv_data)).debugfs_data).clients_list)) as *mut list_head));
    ((*(drv_data)).debugfs_data).root = debugfs_root;
    ((*(drv_data)).debugfs_data).create_hw_fences = ((1 as i32)) != 0;
    ((*(drv_data)).debugfs_data).hw_fence_sim_release_delay = (((8333 as i32)) as u32);
    debugfs_create_file_full(((b"ipc_trigger\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_dbg_ipcc_fops))) as *const file_operations));
    debugfs_create_file_full(((b"dpu_trigger\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_dbg_ipcc_dpu_fops))) as *const file_operations));
    debugfs_create_file_full(((b"hw_fence_reset_client\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_reset_client_fops))) as *const file_operations));
    debugfs_create_file_full(((b"hw_fence_register_clients\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_register_clients_fops))) as *const file_operations));
    debugfs_create_file_full(((b"hw_fence_tx_and_signal\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_tx_and_signal_clients_fops))) as *const file_operations));
    debugfs_create_file_full(((b"hw_fence_create_join_fence\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_create_join_fence_fops))) as *const file_operations));
    debugfs_create_bool(((b"create_hw_fences\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut ((*(drv_data)).debugfs_data).create_hw_fences)) as *mut bool));
    debugfs_create_u32(((b"sleep_range_us\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut ((*(drv_data)).debugfs_data).hw_fence_sim_release_delay)) as *mut u32));
    debugfs_create_file_full(((b"hw_fence_create\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_create_fops))) as *const file_operations));
    debugfs_create_u32(((b"hw_fence_debug_level\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut (msm_hw_fence_debug_level))) as *mut u32));
    debugfs_create_file_full(((b"hw_fence_dump_table\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_dump_table_fops))) as *const file_operations));
    debugfs_create_file_full(((b"hw_fence_dump_queues\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_dump_queues_fops))) as *const file_operations));
    debugfs_create_file_full(((b"hw_sync\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_sync_debugfs_fops))) as *const file_operations));
    debugfs_create_u64(((b"hw_fence_lock_wake_cnt\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut ((*(drv_data)).debugfs_data).lock_wake_cnt)) as *mut u64));
    debugfs_create_file_full(((b"hw_fence_dump_events\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, ((drv_data) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hw_fence_dump_events_fops))) as *const file_operations));
    return (0 as i32);
}

