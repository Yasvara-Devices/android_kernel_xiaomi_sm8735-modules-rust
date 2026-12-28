// ===========================================================================
// LAYER 1: Module Core Logic — cam_sensor_util
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_utils/cam_sensor_util.c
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
    pub static mut cam_power_up_sync_mutex: [[mutex; 3]; 4] = [[unsafe { core::mem::zeroed() }; 3]; 4];
    pub static mut cam_power_up_optimize_debug: i32 = (1 as i32);
    pub static __param_str_cam_power_up_optimize_debug: [u8; 28] = [99u8, 97u8, 109u8, 95u8, 112u8, 111u8, 119u8, 101u8, 114u8, 95u8, 117u8, 112u8, 95u8, 111u8, 112u8, 116u8, 105u8, 109u8, 105u8, 122u8, 101u8, 95u8, 100u8, 101u8, 98u8, 117u8, 103u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_cam_power_up_optimize_debug: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_cam_power_up_optimize_debug))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (cam_power_up_optimize_debug))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
}
use __globals::cam_power_up_sync_mutex;
use __globals::cam_power_up_optimize_debug;
use __globals::__param_str_cam_power_up_optimize_debug;
use __globals::__param_cam_power_up_optimize_debug;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_count_elems_i3c_device_id(mut dev: *mut device_node, mut num_entries: *mut i32, mut sensor_id_table_str: *mut u8) -> i32 {
    if (!(!(num_entries).is_null())) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_count_elems_i3c_device_id\0".as_ptr()) as *const u8), (37 as i32), ((b"Num_entries ptr is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(dev).is_null())) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_count_elems_i3c_device_id\0".as_ptr()) as *const u8), (42 as i32), ((b"dev ptr is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(sensor_id_table_str).is_null())) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_count_elems_i3c_device_id\0".as_ptr()) as *const u8), (47 as i32), ((b"sensor_id_table_str ptr is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(num_entries)) = of_property_count_u32_elems(((dev) as *const device_node), ((sensor_id_table_str) as *const u8));
    if (((*(num_entries))) <= ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_count_elems_i3c_device_id\0".as_ptr()) as *const u8), (55 as i32), ((b"Failed while reading the property for dev: %s num_entries:%d\0".as_ptr()) as *const u8), (*(dev)).full_name, (*(num_entries)));
 };
}
 };
        return ((2 as i32)).wrapping_neg();
    }
    if (((*(num_entries))) >= ((32 as i32))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_count_elems_i3c_device_id\0".as_ptr()) as *const u8), (62 as i32), ((b"Num_entries are more than MAX_I3C_DEVICE_ID_ENTRIES for dev: %s\0".as_ptr()) as *const u8), (*(dev)).full_name);
 };
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_fill_i3c_device_id(mut dev: *mut device_node, mut num_entries: i32, mut sensor_id_table_str: *mut u8, mut sensor_i3c_device_id: *mut i3c_device_id) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ent_num: u8 = (0 as u8);
    let mut mid: u32 = 0 as u32;
    let mut pid: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if (!(!(dev).is_null())) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_fill_i3c_device_id\0".as_ptr()) as *const u8), (79 as i32), ((b"dev ptr is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(sensor_id_table_str).is_null())) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_fill_i3c_device_id\0".as_ptr()) as *const u8), (84 as i32), ((b"sensor_id_table_str ptr is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(sensor_i3c_device_id).is_null())) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_fill_i3c_device_id\0".as_ptr()) as *const u8), (89 as i32), ((b"sensor_i3c_device_id ptr is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while ((i) < (num_entries)) {
        if ((((ent_num) as i32)) >= ((32 as i32))) {
            { cam_print_log((3 as i32), (35 as i32), (2 as i32), ((b"cam_sensor_fill_i3c_device_id\0".as_ptr()) as *const u8), (97 as i32), ((b"Num_entries are more than MAX_I3C_DEVICE_ID_ENTRIES for dev: %s\0".as_ptr()) as *const u8), (*(dev)).full_name);
 };
            return ((12 as i32)).wrapping_neg();
        }
        rc = of_property_read_u32_index(((dev) as *const device_node), ((sensor_id_table_str) as *const u8), ((i) as u32), (((&raw mut (mid))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_fill_i3c_device_id\0".as_ptr()) as *const u8), (104 as i32), ((b"Failed in reading the MID. dev: %s rc: %d\0".as_ptr()) as *const u8), (*(dev)).full_name, rc);
 };
            return rc;
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        rc = of_property_read_u32_index(((dev) as *const device_node), ((sensor_id_table_str) as *const u8), ((i) as u32), (((&raw mut (pid))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_fill_i3c_device_id\0".as_ptr()) as *const u8), (112 as i32), ((b"Failed in reading the PID. dev: %s rc: %d\0".as_ptr()) as *const u8), (*(dev)).full_name, rc);
 };
            return rc;
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_fill_i3c_device_id\0".as_ptr()) as *const u8), (117 as i32), ((b"dev: %s PID: 0x%x, MID: 0x%x\0".as_ptr()) as *const u8), (*(dev)).full_name, pid, mid);
 };
}
 };
        ((*(sensor_i3c_device_id).wrapping_offset((ent_num) as isize))).manuf_id = ((mid) as u16);
        ((*(sensor_i3c_device_id).wrapping_offset((ent_num) as isize))).match_flags = (((6 as i32)) as u8);
        ((*(sensor_i3c_device_id).wrapping_offset((ent_num) as isize))).part_id = ((pid) as u16);
        ((*(sensor_i3c_device_id).wrapping_offset((ent_num) as isize))).data = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
        { let __old = ent_num; let __nv = (__old).wrapping_add(1); ent_num = __nv; __old };
    }
    return (0 as i32);
}

// source line 131
unsafe extern "C" fn cam_sensor_get_i2c_ptr(mut i2c_reg_settings: *mut i2c_settings_array, mut size: u32) -> *mut i2c_settings_list {
    let mut tmp: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    tmp = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((88u64), (3264 as u32), ((b"cam_sensor_get_i2c_ptr\0".as_ptr()) as *const u8), (136 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut i2c_settings_list);
    if ((tmp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list))) {
        list_add_tail((((&raw mut (*(tmp)).list)) as *mut list_head), (((&raw mut (*(i2c_reg_settings)).list_head)) as *mut list_head));
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    }
    ((*(tmp)).i2c_settings).reg_setting = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((((size) as u64)).wrapping_mul((16u64))));
    {
    }
} else {
    _res = vzalloc_noprof(((((size) as u64)).wrapping_mul((16u64))));
}
_res } }) as *mut cam_sensor_i2c_reg_array);
    if ((((*(tmp)).i2c_settings).reg_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array))) {
        list_del((((&raw mut (*(tmp)).list)) as *mut list_head));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((tmp) as *const core::ffi::c_void)); } } else { { kvfree(((tmp) as *const core::ffi::c_void)); } });
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    }
    ((*(tmp)).i2c_settings).size = size;
    return tmp;
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_util_get_current_qtimer_ns(mut qtime_ns: *mut u64) -> i32 {
    let mut ticks: u64 = (0 as u64);
    let mut rc: i32 = (0 as i32);
    ticks = ((arch_timer_read_counter).unwrap_unchecked())();
    if ((ticks) == ((0 as u64))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_get_current_qtimer_ns\0".as_ptr()) as *const u8), (163 as i32), ((b"qtimer returned 0, rc:%d\0".as_ptr()) as *const u8), rc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((qtime_ns) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) {
        (*(qtime_ns)) = mul_u64_u32_div(ticks, (((10000 as i32)) as u32), (((192 as i32)) as u32));
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_get_current_qtimer_ns\0".as_ptr()) as *const u8), (170 as i32), ((b"Qtimer time: 0x%lx\0".as_ptr()) as *const u8), (*(qtime_ns)));
 };
}
 };
    } else {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_get_current_qtimer_ns\0".as_ptr()) as *const u8), (172 as i32), ((b"NULL pointer passed\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn delete_request(mut i2c_array: *mut i2c_settings_array) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut i2c_next: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    if ((i2c_array) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"delete_request\0".as_ptr()) as *const u8), (185 as i32), ((b"FATAL:: Invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut i2c_settings_list = { {
}
((((((((*((((&raw mut (*(i2c_array)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut i2c_settings_list = i2c_next; i2c_list = __v; __v }; { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_array)).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            vfree(((((*(i2c_list)).i2c_settings).reg_setting) as *const core::ffi::c_void));
            list_del((((&raw mut (*(i2c_list)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((i2c_list) as *const core::ffi::c_void)); } } else { { kvfree(((i2c_list) as *const core::ffi::c_void)); } });
        }
    }
    INIT_LIST_HEAD((((&raw mut (*(i2c_array)).list_head)) as *mut list_head));
    (*(i2c_array)).is_settings_valid = (0 as i32);
    return rc;
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_handle_delay(mut cmd_buf: *mut *mut u32, mut generic_op_code: u16, mut i2c_reg_settings: *mut i2c_settings_array, mut offset: u32, mut byte_cnt: *mut u32, mut list_ptr: *mut list_head) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd_uncond_wait: *mut cam_cmd_unconditional_wait = (((*(cmd_buf))) as *mut cam_cmd_unconditional_wait);
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    if ((list_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_delay\0".as_ptr()) as *const u8), (214 as i32), ((b"Invalid list ptr\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((offset) > ((0 as u32))) {
        i2c_list = { {
}
(((((((list_ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
        if ((((generic_op_code) as i32)) == ((2 as i32))) {
            let mut size: i32 = ((((*(i2c_list)).i2c_settings).size) as i32);
            if ((offset) >= (((size) as u32))) {
                ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((((offset).wrapping_sub(((size) as u32)))) as isize))).delay = ((core::ptr::read_unaligned(((&raw mut (*(cmd_uncond_wait)).delay)) as *const i16)) as u32);
            } else {
                { cam_print_log((3 as i32), (35 as i32), (2 as i32), ((b"cam_sensor_handle_delay\0".as_ptr()) as *const u8), (229 as i32), ((b"Setting size is bigger than offset.\0".as_ptr()) as *const u8));
 };
            }
        } else {
            ((*(i2c_list)).i2c_settings).delay = ((core::ptr::read_unaligned(((&raw mut (*(cmd_uncond_wait)).delay)) as *const i16)) as u16);
        }
        { let __lp = (cmd_buf) as *mut *mut u32; let __old = *__lp; let __nv = __old.wrapping_offset(((2 as u64)) as isize); *__lp = __nv; __nv };
        { let __lp = (byte_cnt) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((8u64)) as u32)); *__lp = __nv; __nv };
    } else {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_delay\0".as_ptr()) as *const u8), (240 as i32), ((b"Delay Rxed Before any buffer: %d\0".as_ptr()) as *const u8), offset);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_handle_poll(mut cmd_buf: *mut *mut u32, mut i2c_reg_settings: *mut i2c_settings_array, mut byte_cnt: *mut u32, mut offset: *mut i32, mut list_ptr: *mut *mut list_head) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    let mut cond_wait: *mut cam_cmd_conditional_wait = (((*(cmd_buf))) as *mut cam_cmd_conditional_wait);
    i2c_list = cam_sensor_get_i2c_ptr(i2c_reg_settings, (((1 as i32)) as u32));
    if (((!(!(i2c_list).is_null()))) || ((!(!(((*(i2c_list)).i2c_settings).reg_setting).is_null())))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_poll\0".as_ptr()) as *const u8), (261 as i32), ((b"Failed in allocating mem for list\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(i2c_list)).op_code = (((5 as i32)) as u32);
    ((*(i2c_list)).i2c_settings).data_type = ((core::ptr::read_unaligned(((&raw mut (*(cond_wait)).data_type)) as *const u8)) as u32);
    ((*(i2c_list)).i2c_settings).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(cond_wait)).addr_type)) as *const u8)) as u32);
    (*(((*(i2c_list)).i2c_settings).reg_setting)).reg_addr = core::ptr::read_unaligned(((&raw mut (*(cond_wait)).reg_addr)) as *const u32);
    (*(((*(i2c_list)).i2c_settings).reg_setting)).reg_data = core::ptr::read_unaligned(((&raw mut (*(cond_wait)).reg_data)) as *const u32);
    (*(((*(i2c_list)).i2c_settings).reg_setting)).delay = ((core::ptr::read_unaligned(((&raw mut (*(cond_wait)).timeout)) as *const u16)) as u32);
    { let __lp = (cmd_buf) as *mut *mut u32; let __old = *__lp; let __nv = __old.wrapping_offset(((5 as u64)) as isize); *__lp = __nv; __nv };
    { let __lp = (byte_cnt) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((20u64)) as u32)); *__lp = __nv; __nv };
    (*(offset)) = (1 as i32);
    (*(list_ptr)) = (((&raw mut (*(i2c_list)).list)) as *mut list_head);
    return rc;
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_handle_random_write(mut cam_cmd_i2c_random_wr: *mut cam_cmd_i2c_random_wr, mut i2c_reg_settings: *mut i2c_settings_array, mut cmd_length_in_bytes: *mut u32, mut offset: *mut i32, mut list: *mut *mut list_head, mut payload_count: u32) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    let mut cnt: i32 = 0 as i32;
    i2c_list = cam_sensor_get_i2c_ptr(i2c_reg_settings, payload_count);
    if ((((i2c_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list)))) || (((((*(i2c_list)).i2c_settings).reg_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array))))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_random_write\0".as_ptr()) as *const u8), (300 as i32), ((b"Failed in allocating i2c_list\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(cmd_length_in_bytes)) = (((((8u64)).wrapping_add((((8u64)).wrapping_mul(((payload_count) as u64)))))) as u32);
    (*(i2c_list)).op_code = (0 as u32);
    ((*(i2c_list)).i2c_settings).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_random_wr)).header)) as *mut i2c_rdwr_header)).addr_type)) as *const u8)) as u32);
    ((*(i2c_list)).i2c_settings).data_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_random_wr)).header)) as *mut i2c_rdwr_header)).data_type)) as *const u8)) as u32);
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u32)) < (payload_count))) { break '__kf_loop_1; }
            ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((cnt) as isize))).reg_addr = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(cam_cmd_i2c_random_wr)).random_wr_payload_flex)) as *mut i2c_random_wr_payload)).wrapping_offset((cnt) as isize))).reg_addr)) as *const u32);
            ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((cnt) as isize))).reg_data = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(cam_cmd_i2c_random_wr)).random_wr_payload_flex)) as *mut i2c_random_wr_payload)).wrapping_offset((cnt) as isize))).reg_data)) as *const u32);
            ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((cnt) as isize))).data_mask = (0 as u32);
        }
    }
    (*(offset)) = cnt;
    (*(list)) = (((&raw mut (*(i2c_list)).list)) as *mut list_head);
    return rc;
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_handle_continuous_write(mut cam_cmd_i2c_continuous_wr: *mut cam_cmd_i2c_continuous_wr, mut i2c_reg_settings: *mut i2c_settings_array, mut cmd_length_in_bytes: *mut u32, mut offset: *mut i32, mut list: *mut *mut list_head, mut payload_count: u32) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    let mut cnt: i32 = 0 as i32;
    i2c_list = cam_sensor_get_i2c_ptr(i2c_reg_settings, payload_count);
    if ((((i2c_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list)))) || (((((*(i2c_list)).i2c_settings).reg_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array))))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_continuous_write\0".as_ptr()) as *const u8), (339 as i32), ((b"Failed in allocating i2c_list\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(cmd_length_in_bytes)) = (((((12 as u64)).wrapping_add((((8u64)).wrapping_mul(((payload_count) as u64)))))) as u32);
    if ((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).op_code)) as *const u8)) as i32)) == ((3 as i32))) {
        (*(i2c_list)).op_code = (((1 as i32)) as u32);
    } else {
        if ((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).op_code)) as *const u8)) as i32)) == ((5 as i32))) {
            (*(i2c_list)).op_code = (((2 as i32)) as u32);
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    ((*(i2c_list)).i2c_settings).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).addr_type)) as *const u8)) as u32);
    ((*(i2c_list)).i2c_settings).data_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).data_type)) as *const u8)) as u32);
    ((*(i2c_list)).i2c_settings).size = payload_count;
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u32)) < (payload_count))) { break '__kf_loop_1; }
            ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((cnt) as isize))).reg_addr = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_i2c_continuous_wr)).reg_addr)) as *const u32);
            ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((cnt) as isize))).reg_data = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(cam_cmd_i2c_continuous_wr)).data_read_flex)) as *mut cam_cmd_read)).wrapping_offset((cnt) as isize))).reg_data)) as *const u32);
            ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((cnt) as isize))).data_mask = (0 as u32);
        }
    }
    (*(offset)) = cnt;
    (*(list)) = (((&raw mut (*(i2c_list)).list)) as *mut list_head);
    return rc;
}

// source line 376
unsafe extern "C" fn cam_sensor_get_io_buffer(mut io_cfg: *mut cam_buf_io_cfg, mut i2c_settings: *mut cam_sensor_i2c_reg_setting) -> i32 {
    let mut buf_addr: u64 = (0 as u64);
    let mut buf_size: u64 = (0 as u64);
    let mut rc: i32 = (0 as i32);
    if ((((io_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg)))) || (((i2c_settings) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_setting))))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_get_io_buffer\0".as_ptr()) as *const u8), (386 as i32), ((b"Invalid args, io buf or i2c settings is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(io_cfg)).direction) == ((((2 as i32)) as u32))) {
        rc = cam_mem_get_cpu_buf((*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (((&raw mut (buf_addr))) as *mut u64), (((&raw mut (buf_size))) as *mut u64));
        if ((((rc) < ((0 as i32)))) || ((!((buf_addr) != 0)))) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_get_io_buffer\0".as_ptr()) as *const u8), (396 as i32), ((b"invalid buffer, rc: %d, buf_addr: %pK\0".as_ptr()) as *const u8), rc, buf_addr);
 };
            return ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_get_io_buffer\0".as_ptr()) as *const u8), (401 as i32), ((b"buf_addr: %pK, buf_size: %zu, offsetsize: %d\0".as_ptr()) as *const u8), ((buf_addr) as *mut core::ffi::c_void), buf_size, (*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
        if (((((*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) >= (buf_size)) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_get_io_buffer\0".as_ptr()) as *const u8), (405 as i32), ((b"invalid size:io_cfg->offsets[0]: %d, buf_size: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), buf_size);
 };
            cam_mem_put_cpu_buf((*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
            return ((22 as i32)).wrapping_neg();
        }
        (*(i2c_settings)).read_buff = (((buf_addr) as *mut u8)).wrapping_offset(((*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize);
        (*(i2c_settings)).read_buff_len = ((((buf_size).wrapping_sub((((*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)))) as u32);
    } else {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_get_io_buffer\0".as_ptr()) as *const u8), (415 as i32), ((b"Invalid direction: %d\0".as_ptr()) as *const u8), (*(io_cfg)).direction);
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_util_write_qtimer_to_io_buffer(mut qtime_ns: u64, mut io_cfg: *mut cam_buf_io_cfg) -> i32 {
    let mut buf_addr: u64 = (0 as u64);
    let mut target_buf: u64 = (0 as u64);
    let mut buf_size: u64 = (0 as u64);
    let mut target_size: u64 = (0 as u64);
    let mut rc: i32 = (0 as i32);
    if ((io_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_write_qtimer_to_io_buffer\0".as_ptr()) as *const u8), (431 as i32), ((b"Invalid args, io buf is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(io_cfg)).direction) == ((((2 as i32)) as u32))) {
        rc = cam_mem_get_cpu_buf((*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (((&raw mut (buf_addr))) as *mut u64), (((&raw mut (buf_size))) as *mut u64));
        if ((((rc) < ((0 as i32)))) || ((!((buf_addr) != 0)))) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_write_qtimer_to_io_buffer\0".as_ptr()) as *const u8), (441 as i32), ((b"invalid buffer, rc: %d, buf_addr: %pK\0".as_ptr()) as *const u8), rc, buf_addr);
 };
            return ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_write_qtimer_to_io_buffer\0".as_ptr()) as *const u8), (446 as i32), ((b"buf_addr: %pK, buf_size: %zu, offsetsize: %d\0".as_ptr()) as *const u8), ((buf_addr) as *mut core::ffi::c_void), buf_size, (*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
        if (((((*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) >= (buf_size)) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_write_qtimer_to_io_buffer\0".as_ptr()) as *const u8), (450 as i32), ((b"invalid size:io_cfg->offsets[0]: %d, buf_size: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), buf_size);
 };
            cam_mem_put_cpu_buf((*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
            return ((22 as i32)).wrapping_neg();
        }
        target_buf = ((buf_addr).wrapping_add((((*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)));
        target_size = ((buf_size).wrapping_sub((((*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)));
        if ((target_size) < ((8u64))) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_write_qtimer_to_io_buffer\0".as_ptr()) as *const u8), (461 as i32), ((b"not enough size for qtimer, target_size:%d\0".as_ptr()) as *const u8), target_size);
 };
            cam_mem_put_cpu_buf((*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
            return ((22 as i32)).wrapping_neg();
        }
        memcpy(((target_buf) as *mut core::ffi::c_void), (((((&raw mut (qtime_ns))) as *mut u64)) as *const core::ffi::c_void), (8u64));
        cam_mem_put_cpu_buf((*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
    } else {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_write_qtimer_to_io_buffer\0".as_ptr()) as *const u8), (470 as i32), ((b"Invalid direction: %d\0".as_ptr()) as *const u8), (*(io_cfg)).direction);
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_handle_random_read(mut cmd_i2c_random_rd: *mut cam_cmd_i2c_random_rd, mut i2c_reg_settings: *mut i2c_settings_array, mut cmd_length_in_bytes: *mut u16, mut offset: *mut i32, mut list: *mut *mut list_head, mut io_cfg: *mut cam_buf_io_cfg, mut payload_count: u32) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    i2c_list = cam_sensor_get_i2c_ptr(i2c_reg_settings, payload_count);
    if ((((i2c_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list)))) || (((((*(i2c_list)).i2c_settings).reg_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array))))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_random_read\0".as_ptr()) as *const u8), (494 as i32), ((b"Failed in allocating i2c_list: %pK\0".as_ptr()) as *const u8), i2c_list);
 };
        return ((12 as i32)).wrapping_neg();
    }
    rc = cam_sensor_get_io_buffer(io_cfg, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_random_read\0".as_ptr()) as *const u8), (500 as i32), ((b"Failed to get read buffer: %d\0".as_ptr()) as *const u8), rc);
 };
    } else {
        (*(cmd_length_in_bytes)) = (((((8u64)).wrapping_add((((8u64)).wrapping_mul(((payload_count) as u64)))))) as u16);
        (*(i2c_list)).op_code = (((3 as i32)) as u32);
        ((*(i2c_list)).i2c_settings).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_i2c_random_rd)).header)) as *mut i2c_rdwr_header)).addr_type)) as *const u8)) as u32);
        ((*(i2c_list)).i2c_settings).data_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_i2c_random_rd)).header)) as *mut i2c_rdwr_header)).data_type)) as *const u8)) as u32);
        ((*(i2c_list)).i2c_settings).size = payload_count;
        {
            cnt = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                if !(((((cnt) as u32)) < (payload_count))) { break '__kf_loop_1; }
                ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((cnt) as isize))).reg_addr = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(cmd_i2c_random_rd)).data_read_flex)) as *mut cam_cmd_read)).wrapping_offset((cnt) as isize))).reg_data)) as *const u32);
            }
        }
        (*(offset)) = cnt;
        (*(list)) = (((&raw mut (*(i2c_list)).list)) as *mut list_head);
    }
    return rc;
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_handle_continuous_read(mut cmd_i2c_continuous_rd: *mut cam_cmd_i2c_continuous_rd, mut i2c_reg_settings: *mut i2c_settings_array, mut cmd_length_in_bytes: *mut u16, mut offset: *mut i32, mut list: *mut *mut list_head, mut io_cfg: *mut cam_buf_io_cfg) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    i2c_list = cam_sensor_get_i2c_ptr(i2c_reg_settings, (((1 as i32)) as u32));
    if ((((i2c_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list)))) || (((((*(i2c_list)).i2c_settings).reg_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array))))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_continuous_read\0".as_ptr()) as *const u8), (539 as i32), ((b"Failed in allocating i2c_list: %pK\0".as_ptr()) as *const u8), i2c_list);
 };
        return ((12 as i32)).wrapping_neg();
    }
    rc = cam_sensor_get_io_buffer(io_cfg, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_continuous_read\0".as_ptr()) as *const u8), (545 as i32), ((b"Failed to get read buffer: %d\0".as_ptr()) as *const u8), rc);
 };
    } else {
        (*(cmd_length_in_bytes)) = (((12u64)) as u16);
        (*(i2c_list)).op_code = (((4 as i32)) as u32);
        ((*(i2c_list)).i2c_settings).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_i2c_continuous_rd)).header)) as *mut i2c_rdwr_header)).addr_type)) as *const u8)) as u32);
        ((*(i2c_list)).i2c_settings).data_type = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_i2c_continuous_rd)).header)) as *mut i2c_rdwr_header)).data_type)) as *const u8)) as u32);
        ((*(i2c_list)).i2c_settings).size = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_i2c_continuous_rd)).header)) as *mut i2c_rdwr_header)).count)) as *const u32);
        ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset(((0 as i32)) as isize))).reg_addr = core::ptr::read_unaligned(((&raw mut (*(cmd_i2c_continuous_rd)).reg_addr)) as *const u32);
        (*(offset)) = cnt;
        (*(list)) = (((&raw mut (*(i2c_list)).list)) as *mut list_head);
    }
    return rc;
}

// source line 566
unsafe extern "C" fn cam_sensor_handle_slave_info(mut io_master: *mut camera_io_master, mut cmd_buf: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i2c_info: *mut cam_cmd_i2c_info = ((cmd_buf) as *mut cam_cmd_i2c_info);
    if ((((io_master) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master)))) || (((cmd_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_slave_info\0".as_ptr()) as *const u8), (574 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(io_master)).master_type) as i128) {
        1 => '__kf_sw_1: {
            (*((*(io_master)).cci_client)).sid = ((((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) >> (((1 as i32)) as u32))) as u16);
            (*((*(io_master)).cci_client)).i2c_freq_mode = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).i2c_freq_mode)) as *const u8)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*((*((*(io_master)).qup_client)).i2c_client)).addr = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) as u16);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_handle_slave_info\0".as_ptr()) as *const u8), (593 as i32), ((b"Invalid master type: %d\0".as_ptr()) as *const u8), (*(io_master)).master_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_i2c_command_parser(mut io_master: *mut camera_io_master, mut i2c_reg_settings: *mut i2c_settings_array, mut cmd_desc: *mut cam_cmd_buf_desc, mut num_cmd_buffers: i32, mut io_cfg: *mut cam_buf_io_cfg) -> i32 {
    let mut rc: i16 = 0 as i16;
    let mut i: i16 = 0 as i16;
    let mut len_of_buff: u64 = 0 as u64;
    let mut generic_ptr: u64 = 0 as u64;
    let mut cmd_length_in_bytes: u16 = 0 as u16;
    let mut remain_len: u64 = 0 as u64;
    let mut tot_size: u64 = 0 as u64;
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cmm_hdr: *mut common_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
    let mut generic_op_code: u16 = 0 as u16;
    let mut byte_cnt: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut payload_count: u32 = 0 as u32;
    let mut cmd_length_in_bytes__1: u32 = 0 as u32;
    let mut cam_cmd_i2c_random_wr: *mut cam_cmd_i2c_random_wr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_random_wr);
    let mut cmd_length_in_bytes__2: u32 = 0 as u32;
    let mut cam_cmd_i2c_continuous_wr: *mut cam_cmd_i2c_continuous_wr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_continuous_wr);
    let mut cmd_length_in_bytes__3: u16 = 0 as u16;
    let mut i2c_random_rd: *mut cam_cmd_i2c_random_rd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_random_rd);
    let mut cmd_length_in_bytes__4: u16 = 0 as u16;
    let mut i2c_continuous_rd: *mut cam_cmd_i2c_continuous_rd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_continuous_rd);
    '__lbl_end: {
        rc = (0 as i16);
        i = (0 as i16);
        len_of_buff = (0 as u64);
        cmd_length_in_bytes = (0 as u16);
        remain_len = (0 as u64);
        tot_size = (0 as u64);
        {
            i = (0 as i16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (num_cmd_buffers))) { break '__kf_loop_1; }
                cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                byte_cnt = (0 as u32);
                j = (0 as u32);
                list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                payload_count = (0 as u32);
                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (642 as i32), ((b"Total cmd Buf in Bytes: %d\0".as_ptr()) as *const u8), ((*(cmd_desc).wrapping_offset((i) as isize))).length);
 };
}
 };
                rc = ((cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc))) as i16);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (646 as i32), ((b"Invalid cmd[%d] buf, rc: %d\0".as_ptr()) as *const u8), ((i) as i32), ((rc) as i32));
 };
                    return ((rc) as i32);
                }
                if (!((((*(cmd_desc).wrapping_offset((i) as isize))).length) != 0)) {
                    continue '__kf_loop_1;
                }
                rc = ((cam_mem_get_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len_of_buff))) as *mut u64))) as i16);
                if ((((rc) as i32)) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (658 as i32), ((b"cmd hdl failed:%d, Err: %d, Buffer_len: %zd\0".as_ptr()) as *const u8), ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, ((rc) as i32), len_of_buff);
 };
                    return ((rc) as i32);
                }
                remain_len = len_of_buff;
                if ((((len_of_buff) < ((8u64)))) || (((((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)) > (((len_of_buff).wrapping_sub((8u64))))))) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (666 as i32), ((b"buffer provided too small\0".as_ptr()) as *const u8));
 };
                    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                    return ((22 as i32)).wrapping_neg();
                }
                cmd_buf = ((generic_ptr) as *mut u32);
                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                { let __old = remain_len; let __nv = __old.wrapping_sub(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)); remain_len = __nv; __nv };
                if ((remain_len) < (((((*(cmd_desc).wrapping_offset((i) as isize))).length) as u64))) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (675 as i32), ((b"buffer provided too small\0".as_ptr()) as *const u8));
 };
                    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                    return ((22 as i32)).wrapping_neg();
                }
                '__kf_loop_2: while ((byte_cnt) < (((*(cmd_desc).wrapping_offset((i) as isize))).length)) {
                    if ((((remain_len).wrapping_sub(((byte_cnt) as u64)))) < ((8u64))) {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (683 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                        rc = ((((22 as i32)).wrapping_neg()) as i16);
                        break '__lbl_end;
                    }
                    cmm_hdr = ((cmd_buf) as *mut common_header);
                    generic_op_code = (((*(cmm_hdr)).fifth_byte) as u16);
                    match (((((*(cmm_hdr)).cmd_type) as i32)) as i128) {
                        5 => '__kf_sw_3: {
                            {
                                cmd_length_in_bytes__1 = (0 as u32);
                                cam_cmd_i2c_random_wr = ((cmd_buf) as *mut cam_cmd_i2c_random_wr);
                                payload_count = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_random_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32);
                                if ((((remain_len).wrapping_sub(((byte_cnt) as u64)))) < ((16u64))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (700 as i32), ((b"Not enough buffer provided\0".as_ptr()) as *const u8));
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                tot_size = (((8u64)).wrapping_add((((8u64)).wrapping_mul(((payload_count) as u64)))));
                                if ((tot_size) > (((remain_len).wrapping_sub(((byte_cnt) as u64))))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (710 as i32), ((b"Not enough buffer provided\0".as_ptr()) as *const u8));
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                rc = ((cam_sensor_handle_random_write(cam_cmd_i2c_random_wr, i2c_reg_settings, (((&raw mut (cmd_length_in_bytes__1))) as *mut u32), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head), payload_count)) as i16);
                                if ((((rc) as i32)) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (721 as i32), ((b"Failed in random write %d\0".as_ptr()) as *const u8), ((rc) as i32));
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes__1) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                                { let __old = byte_cnt; let __nv = __old.wrapping_add(cmd_length_in_bytes__1); byte_cnt = __nv; __nv };
                                break '__kf_sw_3;
                            }
                        },
                        7 => '__kf_sw_3: {
                            {
                                cmd_length_in_bytes__2 = (0 as u32);
                                cam_cmd_i2c_continuous_wr = ((cmd_buf) as *mut cam_cmd_i2c_continuous_wr);
                                payload_count = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32);
                                if ((((remain_len).wrapping_sub(((byte_cnt) as u64)))) < ((20u64))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (742 as i32), ((b"Not enough buffer provided\0".as_ptr()) as *const u8));
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                tot_size = (((12 as u64)).wrapping_add((((8u64)).wrapping_mul(((payload_count) as u64)))));
                                if ((tot_size) > (((remain_len).wrapping_sub(((byte_cnt) as u64))))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (754 as i32), ((b"Not enough buffer provided\0".as_ptr()) as *const u8));
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                rc = ((cam_sensor_handle_continuous_write(cam_cmd_i2c_continuous_wr, i2c_reg_settings, (((&raw mut (cmd_length_in_bytes__2))) as *mut u32), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head), payload_count)) as i16);
                                if ((((rc) as i32)) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (765 as i32), ((b"Failed in continuous write %d\0".as_ptr()) as *const u8), ((rc) as i32));
 };
                                    break '__lbl_end;
                                }
                                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes__2) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                                { let __old = byte_cnt; let __nv = __old.wrapping_add(cmd_length_in_bytes__2); byte_cnt = __nv; __nv };
                                break '__kf_sw_3;
                            }
                        },
                        9 => '__kf_sw_3: {
                            {
                                if ((((((((((generic_op_code) as i32)) == ((2 as i32)))) || (((((generic_op_code) as i32)) == ((3 as i32)))))) && (((((remain_len).wrapping_sub(((byte_cnt) as u64)))) < ((8u64)))))) || (((((((generic_op_code) as i32)) == ((1 as i32)))) && (((((remain_len).wrapping_sub(((byte_cnt) as u64)))) < ((20u64))))))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (783 as i32), ((b"Not enough buffer space\0".as_ptr()) as *const u8));
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                if ((((((generic_op_code) as i32)) == ((2 as i32)))) || (((((generic_op_code) as i32)) == ((3 as i32))))) {
                                    rc = ((cam_sensor_handle_delay((((&raw mut (cmd_buf))) as *mut *mut u32), generic_op_code, i2c_reg_settings, j, (((&raw mut (byte_cnt))) as *mut u32), list)) as i16);
                                    if ((((rc) as i32)) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (799 as i32), ((b"delay hdl failed: %d\0".as_ptr()) as *const u8), ((rc) as i32));
 };
                                        break '__lbl_end;
                                    }
                                } else {
                                    if ((((generic_op_code) as i32)) == ((1 as i32))) {
                                        rc = ((cam_sensor_handle_poll((((&raw mut (cmd_buf))) as *mut *mut u32), i2c_reg_settings, (((&raw mut (byte_cnt))) as *mut u32), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head))) as i16);
                                        if ((((rc) as i32)) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (811 as i32), ((b"Random read fail: %d\0".as_ptr()) as *const u8), ((rc) as i32));
 };
                                            break '__lbl_end;
                                        }
                                    } else {
                                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (817 as i32), ((b"Wrong Wait Command: %d\0".as_ptr()) as *const u8), ((generic_op_code) as i32));
 };
                                        rc = ((((22 as i32)).wrapping_neg()) as i16);
                                        break '__lbl_end;
                                    }
                                }
                                break '__kf_sw_3;
                            }
                        },
                        4 => '__kf_sw_3: {
                            {
                                if ((((remain_len).wrapping_sub(((byte_cnt) as u64)))) < ((8u64))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (827 as i32), ((b"Not enough buffer space\0".as_ptr()) as *const u8));
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                rc = ((cam_sensor_handle_slave_info(io_master, cmd_buf)) as i16);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (836 as i32), ((b"Handle slave info failed with rc: %d\0".as_ptr()) as *const u8), ((rc) as i32));
 };
                                    break '__lbl_end;
                                }
                                cmd_length_in_bytes = (((8u64)) as u16);
                                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                                { let __old = byte_cnt; let __nv = __old.wrapping_add(((cmd_length_in_bytes) as u32)); byte_cnt = __nv; __nv };
                                break '__kf_sw_3;
                            }
                        },
                        6 => '__kf_sw_3: {
                            {
                                cmd_length_in_bytes__3 = (0 as u16);
                                i2c_random_rd = ((cmd_buf) as *mut cam_cmd_i2c_random_rd);
                                payload_count = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(i2c_random_rd)).header)) as *mut i2c_rdwr_header)).count)) as *const u32);
                                if ((((remain_len).wrapping_sub(((byte_cnt) as u64)))) < ((16u64))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (855 as i32), ((b"Not enough buffer space\0".as_ptr()) as *const u8));
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                tot_size = (((8u64)).wrapping_add((((8u64)).wrapping_mul(((payload_count) as u64)))));
                                if ((tot_size) > (((remain_len).wrapping_sub(((byte_cnt) as u64))))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (867 as i32), ((b"Not enough buffer provided %d, %d, %d\0".as_ptr()) as *const u8), tot_size, remain_len, byte_cnt);
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                rc = ((cam_sensor_handle_random_read(i2c_random_rd, i2c_reg_settings, (((&raw mut (cmd_length_in_bytes__3))) as *mut u16), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head), io_cfg, payload_count)) as i16);
                                if ((((rc) as i32)) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (879 as i32), ((b"Failed in random read %d\0".as_ptr()) as *const u8), ((rc) as i32));
 };
                                    break '__lbl_end;
                                }
                                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes__3) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                                { let __old = byte_cnt; let __nv = __old.wrapping_add(((cmd_length_in_bytes__3) as u32)); byte_cnt = __nv; __nv };
                                break '__kf_sw_3;
                            }
                        },
                        8 => '__kf_sw_3: {
                            {
                                cmd_length_in_bytes__4 = (0 as u16);
                                i2c_continuous_rd = ((cmd_buf) as *mut cam_cmd_i2c_continuous_rd);
                                if ((((remain_len).wrapping_sub(((byte_cnt) as u64)))) < ((12u64))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (897 as i32), ((b"Not enough buffer space\0".as_ptr()) as *const u8));
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                tot_size = (12u64);
                                if ((tot_size) > (((remain_len).wrapping_sub(((byte_cnt) as u64))))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (908 as i32), ((b"Not enough buffer provided %d, %d, %d\0".as_ptr()) as *const u8), tot_size, remain_len, byte_cnt);
 };
                                    rc = ((((22 as i32)).wrapping_neg()) as i16);
                                    break '__lbl_end;
                                }
                                rc = ((cam_sensor_handle_continuous_read(i2c_continuous_rd, i2c_reg_settings, (((&raw mut (cmd_length_in_bytes__4))) as *mut u16), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head), io_cfg)) as i16);
                                if ((((rc) as i32)) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (920 as i32), ((b"Failed in continuous read %d\0".as_ptr()) as *const u8), ((rc) as i32));
 };
                                    break '__lbl_end;
                                }
                                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((cmd_length_in_bytes__4) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                                { let __old = byte_cnt; let __nv = __old.wrapping_add(((cmd_length_in_bytes__4) as u32)); byte_cnt = __nv; __nv };
                                break '__kf_sw_3;
                            }
                        },
                        _ => '__kf_sw_3: {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_command_parser\0".as_ptr()) as *const u8), (931 as i32), ((b"Invalid Command Type:%d\0".as_ptr()) as *const u8), (((*(cmm_hdr)).cmd_type) as i32));
 };
                            rc = ((((22 as i32)).wrapping_neg()) as i16);
                            break '__lbl_end;
                        },
                    }
                }
                (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
            }
        }
        return ((rc) as i32);
    } // label: end
    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
    return ((rc) as i32);
    0 as i32
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_util_i2c_apply_setting(mut io_master_info: *mut camera_io_master, mut i2c_list: *mut i2c_settings_list) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    match (((*(i2c_list)).op_code) as i128) {
        0 => '__kf_sw_1: {
            {
                rc = camera_io_dev_write(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_i2c_apply_setting\0".as_ptr()) as *const u8), (961 as i32), ((b"Failed to random write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                rc = camera_io_dev_write_continuous(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((2 as i32)) as u8));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_i2c_apply_setting\0".as_ptr()) as *const u8), (972 as i32), ((b"Failed to seq write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                rc = camera_io_dev_write_continuous(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((1 as i32)) as u8));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_i2c_apply_setting\0".as_ptr()) as *const u8), (983 as i32), ((b"Failed to burst write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                size = ((*(i2c_list)).i2c_settings).size;
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (size))) { break '__kf_loop_2; }
                        rc = camera_io_dev_poll(io_master_info, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data) as u16), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).data_mask, ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).delay);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_i2c_apply_setting\0".as_ptr()) as *const u8), (1001 as i32), ((b"i2c poll apply setting Fail: %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                    }
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_i2c_apply_setting\0".as_ptr()) as *const u8), (1008 as i32), ((b"Wrong Opcode: %d\0".as_ptr()) as *const u8), (*(i2c_list)).op_code);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_i2c_read_data(mut i2c_settings: *mut i2c_settings_array, mut io_master_info: *mut camera_io_master) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut cnt: u32 = (0 as u32);
    let mut read_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buff_length: u32 = (0 as u32);
    let mut read_length: u32 = (0 as u32);
    {
        i2c_list = { {
}
((((((((*((((&raw mut (*(i2c_settings)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_settings)).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            read_buff = ((*(i2c_list)).i2c_settings).read_buff;
            buff_length = ((*(i2c_list)).i2c_settings).read_buff_len;
            if ((((read_buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) || (((buff_length) == ((0 as u32))))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_read_data\0".as_ptr()) as *const u8), (1034 as i32), ((b"Invalid input buffer, buffer: %pK, length: %d\0".as_ptr()) as *const u8), read_buff, buff_length);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(i2c_list)).op_code) == ((((3 as i32)) as u32))) {
                read_length = ((((*(i2c_list)).i2c_settings).data_type).wrapping_mul(((*(i2c_list)).i2c_settings).size));
                if ((((read_length) > (buff_length))) || (((read_length) < (((*(i2c_list)).i2c_settings).size)))) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_read_data\0".as_ptr()) as *const u8), (1046 as i32), ((b"Invalid size, readLen:%d, bufLen:%d, size: %d\0".as_ptr()) as *const u8), read_length, buff_length, ((*(i2c_list)).i2c_settings).size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                {
                    cnt = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                        if !(((cnt) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_2; }
                        let mut reg_setting: *mut cam_sensor_i2c_reg_array = ((((((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((cnt) as isize))) as *mut cam_sensor_i2c_reg_array);
                        rc = camera_io_dev_read(io_master_info, (*(reg_setting)).reg_addr, (((&raw mut (*(reg_setting)).reg_data)) as *mut u32), ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((0 as i32)) != 0);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_read_data\0".as_ptr()) as *const u8), (1062 as i32), ((b"Failed: random read I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        if ((((*(i2c_list)).i2c_settings).data_type) < ((((5 as i32)) as u32))) {
                            memcpy(((read_buff) as *mut core::ffi::c_void), (((((&raw mut (*(reg_setting)).reg_data)) as *mut u32)) as *const core::ffi::c_void), ((((*(i2c_list)).i2c_settings).data_type) as u64));
                            { let __old = read_buff; let __nv = __old.wrapping_offset((((*(i2c_list)).i2c_settings).data_type) as isize); read_buff = __nv; __nv };
                        }
                    }
                }
            } else {
                if (((*(i2c_list)).op_code) == ((((4 as i32)) as u32))) {
                    read_length = ((*(i2c_list)).i2c_settings).size;
                    if ((read_length) > (buff_length)) {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_read_data\0".as_ptr()) as *const u8), (1079 as i32), ((b"Invalid buffer size, readLen: %d, bufLen: %d\0".as_ptr()) as *const u8), read_length, buff_length);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    rc = camera_io_dev_read_seq(io_master_info, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset(((0 as i32)) as isize))).reg_addr, read_buff, ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((((*(i2c_list)).i2c_settings).size) as i32));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_read_data\0".as_ptr()) as *const u8), (1092 as i32), ((b"failed: seq read I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                }
            }
        }
    }
    return rc;
}

// source line 1102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_i2c_read_and_write_data(mut i2c_settings: *mut i2c_settings_array, mut io_master_info: *mut camera_io_master) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut cnt: u32 = (0 as u32);
    let mut read_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buff_length: u32 = (0 as u32);
    let mut read_length: u32 = (0 as u32);
    let mut last_read_buff_size: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut size: u32 = (0 as u32);
    {
        i2c_list = { {
}
((((((((*((((&raw mut (*(i2c_settings)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_settings)).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(i2c_list)).op_code) == ((((3 as i32)) as u32)))) || ((((*(i2c_list)).op_code) == ((((4 as i32)) as u32))))) {
                read_buff = ((*(i2c_list)).i2c_settings).read_buff;
                buff_length = ((*(i2c_list)).i2c_settings).read_buff_len;
                if ((((read_buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) || (((buff_length) == ((0 as u32))))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_read_and_write_data\0".as_ptr()) as *const u8), (1124 as i32), ((b"Invalid input buffer, buffer: %pK, length: %d\0".as_ptr()) as *const u8), read_buff, buff_length);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                { let __old = read_buff; let __nv = __old.wrapping_offset((last_read_buff_size) as isize); read_buff = __nv; __nv };
            }
            if (((*(i2c_list)).op_code) == ((((3 as i32)) as u32))) {
                read_length = ((((*(i2c_list)).i2c_settings).data_type).wrapping_mul(((*(i2c_list)).i2c_settings).size));
                if ((((read_length) > (buff_length))) || (((read_length) < (((*(i2c_list)).i2c_settings).size)))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_read_and_write_data\0".as_ptr()) as *const u8), (1137 as i32), ((b"Invalid size, readLen:%d, bufLen:%d, size: %d\0".as_ptr()) as *const u8), read_length, buff_length, ((*(i2c_list)).i2c_settings).size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                {
                    cnt = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                        if !(((cnt) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_2; }
                        let mut reg_setting: *mut cam_sensor_i2c_reg_array = ((((((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((cnt) as isize))) as *mut cam_sensor_i2c_reg_array);
                        rc = camera_io_dev_read(io_master_info, (*(reg_setting)).reg_addr, (((&raw mut (*(reg_setting)).reg_data)) as *mut u32), ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((0 as i32)) != 0);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_read_and_write_data\0".as_ptr()) as *const u8), (1153 as i32), ((b"Failed: random read I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        if ((((*(i2c_list)).i2c_settings).data_type) < ((((5 as i32)) as u32))) {
                            memcpy(((read_buff) as *mut core::ffi::c_void), (((((&raw mut (*(reg_setting)).reg_data)) as *mut u32)) as *const core::ffi::c_void), ((((*(i2c_list)).i2c_settings).data_type) as u64));
                            { let __old = read_buff; let __nv = __old.wrapping_offset((((*(i2c_list)).i2c_settings).data_type) as isize); read_buff = __nv; __nv };
                        }
                    }
                }
            } else {
                if (((*(i2c_list)).op_code) == ((((4 as i32)) as u32))) {
                    read_length = ((*(i2c_list)).i2c_settings).size;
                    if ((read_length) > (buff_length)) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_read_and_write_data\0".as_ptr()) as *const u8), (1170 as i32), ((b"Invalid buffer size, readLen: %d, bufLen: %d\0".as_ptr()) as *const u8), read_length, buff_length);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    rc = camera_io_dev_read_seq(io_master_info, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset(((0 as i32)) as isize))).reg_addr, read_buff, ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((((*(i2c_list)).i2c_settings).size) as i32));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_read_and_write_data\0".as_ptr()) as *const u8), (1184 as i32), ((b"failed: seq read I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                } else {
                    if (((*(i2c_list)).op_code) == ((0 as u32))) {
                        rc = camera_io_dev_write(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_read_and_write_data\0".as_ptr()) as *const u8), (1192 as i32), ((b"write failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                    } else {
                        if (((*(i2c_list)).op_code) == ((((5 as i32)) as u32))) {
                            size = ((*(i2c_list)).i2c_settings).size;
                            {
                                i = (0 as u32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < (size))) { break '__kf_loop_3; }
                                    rc = camera_io_dev_poll(io_master_info, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data) as u16), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).data_mask, ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).delay);
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_i2c_read_and_write_data\0".as_ptr()) as *const u8), (1207 as i32), ((b"i2c poll Fail: %d\0".as_ptr()) as *const u8), rc);
 };
                                        return rc;
                                    } else {
                                        if ((rc) == ((1 as i32))) {
                                            rc = (0 as i32);
                                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_sensor_i2c_read_and_write_data\0".as_ptr()) as *const u8), (1211 as i32), ((b"i2c poll mismatch\0".as_ptr()) as *const u8));
 };
                                        } else {
                                            if ((rc) == ((0 as i32))) {
                                                { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_sensor_i2c_read_and_write_data\0".as_ptr()) as *const u8), (1213 as i32), ((b"i2c poll match\0".as_ptr()) as *const u8));
 };
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            last_read_buff_size = read_length;
        }
    }
    return rc;
}

// source line 1223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_camera_fill_vreg_params(mut soc_info: *mut cam_hw_soc_info, mut power_setting: *mut cam_sensor_power_setting, mut power_setting_size: u16) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut num_vreg: i32 = 0 as i32;
    if (((!(!(soc_info).is_null()))) || ((!(!(power_setting).is_null())))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1234 as i32), ((b"failed: soc_info %pK power_setting %pK\0".as_ptr()) as *const u8), soc_info, power_setting);
 };
        return ((22 as i32)).wrapping_neg();
    }
    num_vreg = (((*(soc_info)).num_rgltr) as i32);
    if ((((num_vreg) <= ((0 as i32)))) || (((num_vreg) > ((10 as i32))))) {
        if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1243 as i32), ((b"Bypass parameter check num_vreg %d\0".as_ptr()) as *const u8), num_vreg);
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1245 as i32), ((b"failed: num_vreg %d\0".as_ptr()) as *const u8), num_vreg);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((power_setting_size) as i32)))) { break '__kf_loop_1; }
            if ((((((*(power_setting).wrapping_offset((i) as isize))).seq_type) < ((0 as u32)))) || (((((*(power_setting).wrapping_offset((i) as isize))).seq_type) >= ((((15 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1255 as i32), ((b"failed: Invalid Seq type: %d\0".as_ptr()) as *const u8), ((*(power_setting).wrapping_offset((i) as isize))).seq_type);
 };
                return ((22 as i32)).wrapping_neg();
            }
            ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((0 as i32)) != 0;
            match ((((*(power_setting).wrapping_offset((i) as isize))).seq_type) as i128) {
                2 => '__kf_sw_2: {
                    {
                        j = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_vreg))) { break '__kf_loop_3; }
                            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_vdig\0".as_ptr()) as *const u8))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1268 as i32), ((b"i: %d j: %d cam_vdig\0".as_ptr()) as *const u8), i, j);
 };
}
 };
                                ((*(power_setting).wrapping_offset((i) as isize))).seq_val = ((j) as u16);
                                if (((((((*(power_setting).wrapping_offset((i) as isize))).config_val) != 0) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) >= ((((*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64)))))) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) <= ((((*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64))))) {
                                    ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((1 as i32)) != 0;
                                }
                                break '__kf_loop_3;
                            }
                        }
                    }
                    if ((j) == (num_vreg)) {
                        ((*(power_setting).wrapping_offset((i) as isize))).seq_val = (((100 as i32)) as u16);
                    }
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    {
                        j = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_vreg))) { break '__kf_loop_4; }
                            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_vio\0".as_ptr()) as *const u8))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1290 as i32), ((b"i: %d j: %d cam_vio\0".as_ptr()) as *const u8), i, j);
 };
}
 };
                                ((*(power_setting).wrapping_offset((i) as isize))).seq_val = ((j) as u16);
                                if (((((((*(power_setting).wrapping_offset((i) as isize))).config_val) != 0) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) >= ((((*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64)))))) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) <= ((((*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64))))) {
                                    ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((1 as i32)) != 0;
                                }
                                break '__kf_loop_4;
                            }
                        }
                    }
                    if ((j) == (num_vreg)) {
                        ((*(power_setting).wrapping_offset((i) as isize))).seq_val = (((100 as i32)) as u16);
                    }
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    {
                        j = (0 as i32);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_vreg))) { break '__kf_loop_5; }
                            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_vana\0".as_ptr()) as *const u8))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1313 as i32), ((b"i: %d j: %d cam_vana\0".as_ptr()) as *const u8), i, j);
 };
}
 };
                                ((*(power_setting).wrapping_offset((i) as isize))).seq_val = ((j) as u16);
                                if (((((((*(power_setting).wrapping_offset((i) as isize))).config_val) != 0) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) >= ((((*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64)))))) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) <= ((((*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64))))) {
                                    ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((1 as i32)) != 0;
                                }
                                break '__kf_loop_5;
                            }
                        }
                    }
                    if ((j) == (num_vreg)) {
                        ((*(power_setting).wrapping_offset((i) as isize))).seq_val = (((100 as i32)) as u16);
                    }
                    break '__kf_sw_2;
                },
                12 => '__kf_sw_2: {
                    {
                        j = (0 as i32);
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_vreg))) { break '__kf_loop_6; }
                            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_vana1\0".as_ptr()) as *const u8))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1335 as i32), ((b"i: %d j: %d cam_vana1\0".as_ptr()) as *const u8), i, j);
 };
}
 };
                                ((*(power_setting).wrapping_offset((i) as isize))).seq_val = ((j) as u16);
                                if (((((((*(power_setting).wrapping_offset((i) as isize))).config_val) != 0) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) >= ((((*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64)))))) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) <= ((((*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64))))) {
                                    ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((1 as i32)) != 0;
                                }
                                break '__kf_loop_6;
                            }
                        }
                    }
                    if ((j) == (num_vreg)) {
                        ((*(power_setting).wrapping_offset((i) as isize))).seq_val = (((100 as i32)) as u16);
                    }
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    {
                        j = (0 as i32);
                        let mut __kf_first_7: bool = true;
                        '__kf_loop_7: loop {
                            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_vreg))) { break '__kf_loop_7; }
                            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_vaf\0".as_ptr()) as *const u8))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1357 as i32), ((b"i: %d j: %d cam_vaf\0".as_ptr()) as *const u8), i, j);
 };
}
 };
                                ((*(power_setting).wrapping_offset((i) as isize))).seq_val = ((j) as u16);
                                if (((((((*(power_setting).wrapping_offset((i) as isize))).config_val) != 0) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) >= ((((*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64)))))) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) <= ((((*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64))))) {
                                    ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((1 as i32)) != 0;
                                }
                                break '__kf_loop_7;
                            }
                        }
                    }
                    if ((j) == (num_vreg)) {
                        ((*(power_setting).wrapping_offset((i) as isize))).seq_val = (((100 as i32)) as u16);
                    }
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    {
                        j = (0 as i32);
                        let mut __kf_first_8: bool = true;
                        '__kf_loop_8: loop {
                            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_vreg))) { break '__kf_loop_8; }
                            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_v_custom1\0".as_ptr()) as *const u8))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1380 as i32), ((b"i:%d j:%d cam_vcustom1\0".as_ptr()) as *const u8), i, j);
 };
}
 };
                                ((*(power_setting).wrapping_offset((i) as isize))).seq_val = ((j) as u16);
                                if (((((((*(power_setting).wrapping_offset((i) as isize))).config_val) != 0) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) >= ((((*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64)))))) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) <= ((((*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64))))) {
                                    ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((1 as i32)) != 0;
                                }
                                break '__kf_loop_8;
                            }
                        }
                    }
                    if ((j) == (num_vreg)) {
                        ((*(power_setting).wrapping_offset((i) as isize))).seq_val = (((100 as i32)) as u16);
                    }
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    {
                        j = (0 as i32);
                        let mut __kf_first_9: bool = true;
                        '__kf_loop_9: loop {
                            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_vreg))) { break '__kf_loop_9; }
                            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_v_custom2\0".as_ptr()) as *const u8))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1402 as i32), ((b"i:%d j:%d cam_vcustom2\0".as_ptr()) as *const u8), i, j);
 };
}
 };
                                ((*(power_setting).wrapping_offset((i) as isize))).seq_val = ((j) as u16);
                                if (((((((*(power_setting).wrapping_offset((i) as isize))).config_val) != 0) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) >= ((((*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64)))))) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) <= ((((*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64))))) {
                                    ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((1 as i32)) != 0;
                                }
                                break '__kf_loop_9;
                            }
                        }
                    }
                    if ((j) == (num_vreg)) {
                        ((*(power_setting).wrapping_offset((i) as isize))).seq_val = (((100 as i32)) as u16);
                    }
                    break '__kf_sw_2;
                },
                13 => '__kf_sw_2: {
                    {
                        j = (0 as i32);
                        let mut __kf_first_10: bool = true;
                        '__kf_loop_10: loop {
                            if __kf_first_10 { __kf_first_10 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_vreg))) { break '__kf_loop_10; }
                            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_bob\0".as_ptr()) as *const u8))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1425 as i32), ((b"i: %d j: %d cam_bob\0".as_ptr()) as *const u8), i, j);
 };
}
 };
                                ((*(power_setting).wrapping_offset((i) as isize))).seq_val = ((j) as u16);
                                if (((((((*(power_setting).wrapping_offset((i) as isize))).config_val) != 0) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) >= ((((*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64)))))) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) <= ((((*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64))))) {
                                    ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((1 as i32)) != 0;
                                }
                                break '__kf_loop_10;
                            }
                        }
                    }
                    if ((j) == (num_vreg)) {
                        ((*(power_setting).wrapping_offset((i) as isize))).seq_val = (((100 as i32)) as u16);
                    }
                    break '__kf_sw_2;
                },
                14 => '__kf_sw_2: {
                    {
                        j = (0 as i32);
                        let mut __kf_first_11: bool = true;
                        '__kf_loop_11: loop {
                            if __kf_first_11 { __kf_first_11 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_vreg))) { break '__kf_loop_11; }
                            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_bob2\0".as_ptr()) as *const u8))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_fill_vreg_params\0".as_ptr()) as *const u8), (1447 as i32), ((b"i: %d j: %d cam_bob2\0".as_ptr()) as *const u8), i, j);
 };
}
 };
                                ((*(power_setting).wrapping_offset((i) as isize))).seq_val = ((j) as u16);
                                if (((((((*(power_setting).wrapping_offset((i) as isize))).config_val) != 0) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) >= ((((*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64)))))) && (((((*(power_setting).wrapping_offset((i) as isize))).config_val) <= ((((*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize))) as i64))))) {
                                    ((*(power_setting).wrapping_offset((i) as isize))).valid_config = ((1 as i32)) != 0;
                                }
                                break '__kf_loop_11;
                            }
                        }
                    }
                    if ((j) == (num_vreg)) {
                        ((*(power_setting).wrapping_offset((i) as isize))).seq_val = (((100 as i32)) as u16);
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
        }
    }
    return rc;
}

// source line 1471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_util_request_gpio_table(mut soc_info: *mut cam_hw_soc_info, mut gpio_en: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut size: u8 = 0 as u8;
    let mut gpio_conf: *mut cam_soc_gpio_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_gpio_data);
    let mut gpio_tbl: *mut gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpio);
    '__lbl_request_fail: {
        rc = (0 as i32);
        i = (0 as i32);
        size = (0 as u8);
        gpio_conf = (*(soc_info)).gpio_data;
        gpio_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpio);
        if (!(!(gpio_conf).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_request_gpio_table\0".as_ptr()) as *const u8), (1481 as i32), ((b"No GPIO data\0".as_ptr()) as *const u8));
 };
}
 };
            return (0 as i32);
        }
        if (((((*(gpio_conf)).cam_gpio_common_tbl_size) as i32)) <= ((0 as i32))) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_request_gpio_table\0".as_ptr()) as *const u8), (1486 as i32), ((b"No GPIO entry\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        gpio_tbl = (*(gpio_conf)).cam_gpio_req_tbl;
        size = (*(gpio_conf)).cam_gpio_req_tbl_size;
        if (((!(!(gpio_tbl).is_null()))) || ((!((size) != 0)))) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_request_gpio_table\0".as_ptr()) as *const u8), (1495 as i32), ((b"invalid gpio_tbl %pK / size %d\0".as_ptr()) as *const u8), gpio_tbl, ((size) as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((size) as i32)))) { break '__kf_loop_1; }
                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_request_gpio_table\0".as_ptr()) as *const u8), (1502 as i32), ((b"%s%d, i: %d, gpio %d dir %lld\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*(soc_info)).index, i, ((*(gpio_tbl).wrapping_offset((i) as isize))).gpio, ((*(gpio_tbl).wrapping_offset((i) as isize))).flags);
 };
}
 };
            }
        }
        if (gpio_en) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((size) as i32)))) { break '__kf_loop_2; }
                    rc = cam_res_mgr_gpio_request((*(soc_info)).dev, ((*(gpio_tbl).wrapping_offset((i) as isize))).gpio, ((*(gpio_tbl).wrapping_offset((i) as isize))).flags, ((*(gpio_tbl).wrapping_offset((i) as isize))).label);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_request_gpio_table\0".as_ptr()) as *const u8), (1517 as i32), ((b"gpio %d:%s request fails\0".as_ptr()) as *const u8), ((*(gpio_tbl).wrapping_offset((i) as isize))).gpio, ((*(gpio_tbl).wrapping_offset((i) as isize))).label);
 };
                        break '__lbl_request_fail;
                    }
                }
            }
        } else {
            cam_res_mgr_gpio_free_arry((*(soc_info)).dev, ((gpio_tbl) as *const gpio), ((size) as u64));
        }
        return rc;
    } // label: request_fail
    if (((gpio_en) != 0) && (((i) > ((0 as i32))))) {
        cam_res_mgr_gpio_free_arry((*(soc_info)).dev, ((gpio_tbl) as *const gpio), ((i) as u64));
    }
    return rc;
    0 as i32
}

// source line 1533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_util_check_gpio_is_shared(mut soc_info: *mut cam_hw_soc_info) -> bool {
    let mut rc: i32 = (0 as i32);
    let mut size: u8 = (0 as u8);
    let mut gpio_conf: *mut cam_soc_gpio_data = (*(soc_info)).gpio_data;
    let mut gpio_tbl: *mut gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpio);
    if (!(!(gpio_conf).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_check_gpio_is_shared\0".as_ptr()) as *const u8), (1543 as i32), ((b"No GPIO data\0".as_ptr()) as *const u8));
 };
}
 };
        return ((0 as i32)) != 0;
    }
    if (((((*(gpio_conf)).cam_gpio_common_tbl_size) as i32)) <= ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_check_gpio_is_shared\0".as_ptr()) as *const u8), (1548 as i32), ((b"No GPIO entry\0".as_ptr()) as *const u8));
 };
}
 };
        return ((0 as i32)) != 0;
    }
    gpio_tbl = (*(gpio_conf)).cam_gpio_req_tbl;
    size = (*(gpio_conf)).cam_gpio_req_tbl_size;
    if (((!(!(gpio_tbl).is_null()))) || ((!((size) != 0)))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_check_gpio_is_shared\0".as_ptr()) as *const u8), (1557 as i32), ((b"invalid gpio_tbl %pK / size %d\0".as_ptr()) as *const u8), gpio_tbl, ((size) as i32));
 };
        return ((0 as i32)) != 0;
    }
    rc = ((cam_res_mgr_util_check_if_gpio_is_shared(gpio_tbl, size)) as i32);
    if (!((rc) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_check_gpio_is_shared\0".as_ptr()) as *const u8), (1566 as i32), ((b"dev: %s don't have shared gpio resources\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
}
 };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1573
unsafe extern "C" fn cam_sensor_validate(mut ptr: *mut core::ffi::c_void, mut remain_buf: u64) -> i32 {
    let mut cmm_hdr: *mut common_header = ((ptr) as *mut common_header);
    let mut validate_size: u64 = (0 as u64);
    if ((remain_buf) < ((8u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(cmm_hdr)).cmd_type) as i32)) == ((2 as i32)))) || ((((((*(cmm_hdr)).cmd_type) as i32)) == ((3 as i32))))) {
        validate_size = (20u64);
    } else {
        if (((((*(cmm_hdr)).cmd_type) as i32)) == ((9 as i32))) {
            validate_size = (8u64);
        }
    }
    if ((remain_buf) < (validate_size)) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_validate\0".as_ptr()) as *const u8), (1589 as i32), ((b"Invalid cmd_buf len %zu min %zu\0".as_ptr()) as *const u8), remain_buf, validate_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_update_power_settings(mut cmd_buf: *mut core::ffi::c_void, mut cmd_length: u32, mut power_info: *mut cam_sensor_power_ctrl_t, mut cmd_buf_len: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tot_size: i32 = 0 as i32;
    let mut last_cmd_type: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut pwr_up: i32 = 0 as i32;
    let mut pwr_down: i32 = 0 as i32;
    let mut pwr_settings: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut scr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmm_hdr: *mut common_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
    let mut pwr_cmd: *mut cam_cmd_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_power);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut pwr_up_cmd: *mut cam_cmd_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_power);
    let mut wait_cmd: *mut cam_cmd_unconditional_wait = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_unconditional_wait);
    let mut pwr_dwn_cmd: *mut cam_cmd_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_power);
    '__lbl_free_power_command: {
        '__lbl_free_power_settings: {
            rc = (0 as i32);
            tot_size = (0 as i32);
            last_cmd_type = (0 as i32);
            i = (0 as i32);
            pwr_up = (0 as i32);
            pwr_down = (0 as i32);
            ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            cmm_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
            pwr_cmd = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(cmd_buf_len, (3264 as u32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1605 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(cmd_buf_len, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(cmd_buf_len, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cmd_power);
            if (!(!(pwr_cmd).is_null())) {
                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1608 as i32), ((b"pwr_cmd memory allocation failed!\0".as_ptr()) as *const u8));
 };
}
 };
                return ((12 as i32)).wrapping_neg();
            }
            memcpy(((pwr_cmd) as *mut core::ffi::c_void), ((cmd_buf) as *const core::ffi::c_void), cmd_buf_len);
            ptr = ((pwr_cmd) as *mut core::ffi::c_void);
            cmm_hdr = ((pwr_cmd) as *mut common_header);
            if (((((((!(!(pwr_cmd).is_null()))) || ((!((cmd_length) != 0))))) || (((cmd_buf_len) < (((cmd_length) as u64)))))) || ((cam_sensor_validate(((pwr_cmd) as *mut core::ffi::c_void), cmd_buf_len)) != 0)) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1618 as i32), ((b"Invalid Args: pwr_cmd %pK, cmd_length: %d\0".as_ptr()) as *const u8), pwr_cmd, cmd_length);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_free_power_command;
            }
            memcpy(((pwr_cmd) as *mut core::ffi::c_void), ((cmd_buf) as *const core::ffi::c_void), (20u64));
            (*(power_info)).power_setting_size = (0 as u16);
            (*(power_info)).power_setting = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1344 as u64), (3264 as u32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1628 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((1344 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((1344 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sensor_power_setting);
            if (!(!((*(power_info)).power_setting).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_free_power_command;
            }
            (*(power_info)).power_down_setting_size = (0 as u16);
            (*(power_info)).power_down_setting = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1344 as u64), (3264 as u32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1638 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((1344 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((1344 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_sensor_power_setting);
            if (!(!((*(power_info)).power_down_setting).is_null())) {
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
                (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                (*(power_info)).power_setting_size = (0 as u16);
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_free_power_command;
            }
            '__kf_loop_1: while ((((tot_size) as u32)) < (cmd_length)) {
                if (cam_sensor_validate(ptr, ((((cmd_length).wrapping_sub(((tot_size) as u32)))) as u64))) != 0 {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_power_settings;
                }
                if (((((*(cmm_hdr)).cmd_type) as i32)) == ((2 as i32))) {
                    pwr_up_cmd = ((ptr) as *mut cam_cmd_power);
                    if (((((((((((!((0 as u32)))) as u16)) as i32)).wrapping_sub((((*(power_info)).power_setting_size) as i32)))) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(pwr_up_cmd)).count)) as *const u32))) {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1661 as i32), ((b"ERR: Overflow occurs\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_power_settings;
                    }
                    { let __lp = ((&raw mut (*(power_info)).power_setting_size)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(pwr_up_cmd)).count)) as *const u32)) as u16)); *__lp = __nv; __nv };
                    if (((((((*(power_info)).power_setting_size) as i32)) > ((12 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(pwr_up_cmd)).count)) as *const u32)) >= ((((15 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1673 as i32), ((b"pwr_up setting size %d, pwr_cmd->count: %d\0".as_ptr()) as *const u8), (((*(power_info)).power_setting_size) as i32), core::ptr::read_unaligned(((&raw mut (*(pwr_up_cmd)).count)) as *const u32));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_power_settings;
                    }
                    scr = (((ptr) as *mut u8).wrapping_offset(((20u64)) as isize) as *mut core::ffi::c_void);
                    tot_size = ((((((tot_size) as u64)).wrapping_add((20u64)))) as i32);
                    if ((core::ptr::read_unaligned(((&raw mut (*(pwr_up_cmd)).count)) as *const u32)) == ((0 as u32))) {
                        { cam_print_log((3 as i32), (35 as i32), (2 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1682 as i32), ((b"pwr_up_size is zero\0".as_ptr()) as *const u8));
 };
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pwr_up; let __nv = (__old).wrapping_add(1); pwr_up = __nv; __old } }; }
                            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(pwr_up_cmd)).count)) as *const u32)))) { break '__kf_loop_2; }
                            ((*((*(power_info)).power_setting).wrapping_offset((pwr_up) as isize))).seq_type = ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pwr_up_cmd)).power_settings_flex)) as *mut cam_power_settings)).wrapping_offset((i) as isize))).power_seq_type)) as *const u16)) as u32);
                            ((*((*(power_info)).power_setting).wrapping_offset((pwr_up) as isize))).config_val = ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pwr_up_cmd)).power_settings_flex)) as *mut cam_power_settings)).wrapping_offset((i) as isize))).config_val_low)) as *const u32)) as i64);
                            ((*((*(power_info)).power_setting).wrapping_offset((pwr_up) as isize))).delay = (0 as u16);
                            if (i) != 0 {
                                scr = (((scr) as *mut u8).wrapping_offset(((12u64)) as isize) as *mut core::ffi::c_void);
                                tot_size = ((((((tot_size) as u64)).wrapping_add((12u64)))) as i32);
                            }
                            if ((((tot_size) as u32)) > (cmd_length)) {
                                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1702 as i32), ((b"Error: Cmd Buffer is wrong\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_free_power_settings;
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1710 as i32), ((b"Seq Type[%d]: %d Config_val: %ld\0".as_ptr()) as *const u8), pwr_up, ((*((*(power_info)).power_setting).wrapping_offset((pwr_up) as isize))).seq_type, ((*((*(power_info)).power_setting).wrapping_offset((pwr_up) as isize))).config_val);
 };
}
 };
                        }
                    }
                    last_cmd_type = (2 as i32);
                    ptr = scr;
                    cmm_hdr = ((ptr) as *mut common_header);
                } else {
                    if (((((*(cmm_hdr)).cmd_type) as i32)) == ((9 as i32))) {
                        wait_cmd = ((ptr) as *mut cam_cmd_unconditional_wait);
                        if ((((((core::ptr::read_unaligned(((&raw mut (*(wait_cmd)).op_code)) as *const u8)) as i32)) == ((3 as i32)))) && (((last_cmd_type) == ((2 as i32))))) {
                            if ((pwr_up) > ((0 as i32))) {
                                pwr_settings = (((((*(power_info)).power_setting).wrapping_offset((((pwr_up).wrapping_sub((1 as i32)))) as isize))) as *mut cam_sensor_power_setting);
                                { let __lp = ((&raw mut (*(pwr_settings)).delay)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((core::ptr::read_unaligned(((&raw mut (*(wait_cmd)).delay)) as *const i16)) as i32)) as u16)); *__lp = __nv; __nv };
                            } else {
                                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1730 as i32), ((b"Delay is expected only after valid power up setting\0".as_ptr()) as *const u8));
 };
                            }
                        } else {
                            if ((((((core::ptr::read_unaligned(((&raw mut (*(wait_cmd)).op_code)) as *const u8)) as i32)) == ((3 as i32)))) && (((last_cmd_type) == ((3 as i32))))) {
                                if ((pwr_down) > ((0 as i32))) {
                                    pwr_settings = (((((*(power_info)).power_down_setting).wrapping_offset((((pwr_down).wrapping_sub((1 as i32)))) as isize))) as *mut cam_sensor_power_setting);
                                    { let __lp = ((&raw mut (*(pwr_settings)).delay)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((core::ptr::read_unaligned(((&raw mut (*(wait_cmd)).delay)) as *const i16)) as i32)) as u16)); *__lp = __nv; __nv };
                                } else {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1745 as i32), ((b"Delay is expected only after valid power up setting\0".as_ptr()) as *const u8));
 };
                                }
                            } else {
                                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1749 as i32), ((b"Invalid op code: %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(wait_cmd)).op_code)) as *const u8)) as i32));
 };
}
 };
                            }
                        }
                        tot_size = ((((((tot_size) as u64)).wrapping_add((8u64)))) as i32);
                        if ((((tot_size) as u32)) > (cmd_length)) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1756 as i32), ((b"Command Buffer is wrong\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        scr = ((wait_cmd) as *mut core::ffi::c_void);
                        ptr = (((scr) as *mut u8).wrapping_offset(((8u64)) as isize) as *mut core::ffi::c_void);
                        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1766 as i32), ((b"ptr: %pK sizeof: %d Next: %pK\0".as_ptr()) as *const u8), scr, (((8u64)) as i32), ptr);
 };
}
 };
                        cmm_hdr = ((ptr) as *mut common_header);
                    } else {
                        if (((((*(cmm_hdr)).cmd_type) as i32)) == ((3 as i32))) {
                            pwr_dwn_cmd = ((ptr) as *mut cam_cmd_power);
                            scr = (((ptr) as *mut u8).wrapping_offset(((20u64)) as isize) as *mut core::ffi::c_void);
                            tot_size = ((((((tot_size) as u64)).wrapping_add((20u64)))) as i32);
                            if (((((((((((!((0 as u32)))) as u16)) as i32)).wrapping_sub((((*(power_info)).power_down_setting_size) as i32)))) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(pwr_dwn_cmd)).count)) as *const u32))) {
                                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1779 as i32), ((b"ERR: Overflow\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_free_power_settings;
                            }
                            { let __lp = ((&raw mut (*(power_info)).power_down_setting_size)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(pwr_dwn_cmd)).count)) as *const u32)) as u16)); *__lp = __nv; __nv };
                            if (((((((*(power_info)).power_down_setting_size) as i32)) > ((12 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(pwr_dwn_cmd)).count)) as *const u32)) >= ((((15 as i32)) as u32))))) {
                                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1792 as i32), ((b"pwr_down_setting_size %d, pwr_cmd->count: %d\0".as_ptr()) as *const u8), (((*(power_info)).power_down_setting_size) as i32), core::ptr::read_unaligned(((&raw mut (*(pwr_dwn_cmd)).count)) as *const u32));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_free_power_settings;
                            }
                            if ((core::ptr::read_unaligned(((&raw mut (*(pwr_dwn_cmd)).count)) as *const u32)) == ((0 as u32))) {
                                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1798 as i32), ((b"pwr_down size is zero\0".as_ptr()) as *const u8));
 };
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pwr_down; let __nv = (__old).wrapping_add(1); pwr_down = __nv; __old } }; }
                                    if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(pwr_dwn_cmd)).count)) as *const u32)))) { break '__kf_loop_3; }
                                    pwr_settings = (((((*(power_info)).power_down_setting).wrapping_offset((pwr_down) as isize))) as *mut cam_sensor_power_setting);
                                    (*(pwr_settings)).seq_type = ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pwr_dwn_cmd)).power_settings_flex)) as *mut cam_power_settings)).wrapping_offset((i) as isize))).power_seq_type)) as *const u16)) as u32);
                                    (*(pwr_settings)).config_val = ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pwr_dwn_cmd)).power_settings_flex)) as *mut cam_power_settings)).wrapping_offset((i) as isize))).config_val_low)) as *const u32)) as i64);
                                    ((*((*(power_info)).power_down_setting).wrapping_offset((pwr_down) as isize))).delay = (0 as u16);
                                    if (i) != 0 {
                                        scr = (((scr) as *mut u8).wrapping_offset(((12u64)) as isize) as *mut core::ffi::c_void);
                                        tot_size = ((((((tot_size) as u64)).wrapping_add((12u64)))) as i32);
                                    }
                                    if ((((tot_size) as u32)) > (cmd_length)) {
                                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1821 as i32), ((b"Command Buffer is wrong\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_free_power_settings;
                                    }
                                    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1828 as i32), ((b"Seq Type[%d]: %d Config_val: %ld\0".as_ptr()) as *const u8), pwr_down, (*(pwr_settings)).seq_type, (*(pwr_settings)).config_val);
 };
}
 };
                                }
                            }
                            last_cmd_type = (3 as i32);
                            ptr = scr;
                            cmm_hdr = ((ptr) as *mut common_header);
                        } else {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_update_power_settings\0".as_ptr()) as *const u8), (1836 as i32), ((b"Error: Un expected Header Type: %d\0".as_ptr()) as *const u8), (((*(cmm_hdr)).cmd_type) as i32));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_free_power_settings;
                        }
                    }
                }
            }
            break '__lbl_free_power_command;
        } // label: free_power_settings
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
        (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
        (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
        (*(power_info)).power_down_setting_size = (0 as u16);
        (*(power_info)).power_setting_size = (0 as u16);
    } // label: free_power_command
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((pwr_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((pwr_cmd) as *const core::ffi::c_void)); } });
    pwr_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_power);
    return rc;
    0 as i32
}

// source line 1856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_dt_power_setting_data(mut of_node: *mut device_node, mut soc_info: *mut cam_hw_soc_info, mut power_info: *mut cam_sensor_power_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut seq_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ps: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut c: i32 = 0 as i32;
    let mut end: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_ERROR1: {
        '__lbl_ERROR2: {
            rc = (0 as i32);
            count = (0 as i32);
            seq_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            if (!(!(power_info).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            count = of_property_count_strings(((of_node) as *const device_node), ((b"qcom,cam-power-seq-type\0".as_ptr()) as *const u8));
            if ((count) <= ((0 as i32))) {
                return (0 as i32);
            }
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1874 as i32), ((b"qcom,cam-power-seq-type count %d\0".as_ptr()) as *const u8), count);
 };
}
 };
            (*(power_info)).power_setting_size = ((count) as u16);
            ps = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((count) as u64)).wrapping_mul((112u64))), (3264 as u32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1877 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((112u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((112u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((count) as u64), (112u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((count) as u64), (112u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut cam_sensor_power_setting);
            if (!(!(ps).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(power_info)).power_setting = ps;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (count))) { break '__kf_loop_1; }
                    rc = of_property_read_string_index(((of_node) as *const device_node), ((b"qcom,cam-power-seq-type\0".as_ptr()) as *const u8), i, (((&raw mut (seq_name))) as *mut *const u8));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1886 as i32), ((b"failed\0".as_ptr()) as *const u8));
 };
                        break '__lbl_ERROR1;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1889 as i32), ((b"seq_name[%d] = %s\0".as_ptr()) as *const u8), i, seq_name);
 };
}
 };
                    if (!((strcmp(seq_name, ((b"cam_vio\0".as_ptr()) as *const u8))) != 0)) {
                        ((*(ps).wrapping_offset((i) as isize))).seq_type = (((3 as i32)) as u32);
                    } else {
                        if (!((strcmp(seq_name, ((b"cam_vana\0".as_ptr()) as *const u8))) != 0)) {
                            ((*(ps).wrapping_offset((i) as isize))).seq_type = (((1 as i32)) as u32);
                        } else {
                            if (!((strcmp(seq_name, ((b"cam_vana1\0".as_ptr()) as *const u8))) != 0)) {
                                ((*(ps).wrapping_offset((i) as isize))).seq_type = (((12 as i32)) as u32);
                            } else {
                                if (!((strcmp(seq_name, ((b"cam_clk\0".as_ptr()) as *const u8))) != 0)) {
                                    ((*(ps).wrapping_offset((i) as isize))).seq_type = (0 as u32);
                                } else {
                                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1900 as i32), ((b"unrecognized seq-type %s\0".as_ptr()) as *const u8), seq_name);
 };
                                    rc = ((84 as i32)).wrapping_neg();
                                    break '__lbl_ERROR1;
                                }
                            }
                        }
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1904 as i32), ((b"seq_type[%d] %d\0".as_ptr()) as *const u8), i, ((*(ps).wrapping_offset((i) as isize))).seq_type);
 };
}
 };
                }
            }
            array = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((count) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1907 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } }) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kvmalloc_array_node_noprof(((count) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kvmalloc_array_node_noprof(((count) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } } })) as *mut u32);
            if (!(!(array).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_ERROR1;
            }
            rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"qcom,cam-power-seq-cfg-val\0".as_ptr()) as *const u8), array, ((count) as u64));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1916 as i32), ((b"failed \0".as_ptr()) as *const u8));
 };
                break '__lbl_ERROR2;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (count))) { break '__kf_loop_2; }
                    ((*(ps).wrapping_offset((i) as isize))).config_val = (((*(array).wrapping_offset((i) as isize))) as i64);
                    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1923 as i32), ((b"power_setting[%d].config_val = %ld\0".as_ptr()) as *const u8), i, ((*(ps).wrapping_offset((i) as isize))).config_val);
 };
}
 };
                }
            }
            rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"qcom,cam-power-seq-delay\0".as_ptr()) as *const u8), array, ((count) as u64));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1929 as i32), ((b"failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_ERROR2;
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (count))) { break '__kf_loop_3; }
                    ((*(ps).wrapping_offset((i) as isize))).delay = (((*(array).wrapping_offset((i) as isize))) as u16);
                    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1935 as i32), ((b"power_setting[%d].delay = %d\0".as_ptr()) as *const u8), i, ((((*(ps).wrapping_offset((i) as isize))).delay) as i32));
 };
}
 };
                }
            }
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((array) as *const core::ffi::c_void)); } } else { { kvfree(((array) as *const core::ffi::c_void)); } });
            (*(power_info)).power_down_setting = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((count) as u64)).wrapping_mul((112u64))), (3264 as u32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1940 as i32)) } else { { { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((112u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__7 = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((112u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__7 } } }) } else { { { let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__9 = _kvmalloc_array_node_noprof(((count) as u64), (112u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__9 = _kvmalloc_array_node_noprof(((count) as u64), (112u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__9 } } })) as *mut cam_sensor_power_setting);
            if (!(!((*(power_info)).power_down_setting).is_null())) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_get_dt_power_setting_data\0".as_ptr()) as *const u8), (1943 as i32), ((b"failed\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_ERROR1;
            }
            (*(power_info)).power_down_setting_size = ((count) as u16);
            end = ((count).wrapping_sub((1 as i32)));
            {
                c = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                    if !(((c) < (count))) { break '__kf_loop_4; }
                    (*((*(power_info)).power_down_setting).wrapping_offset((c) as isize)) = (*(ps).wrapping_offset((end) as isize));
                    { let __old = end; let __nv = (__old).wrapping_sub(1); end = __nv; __old };
                }
            }
            return rc;
        } // label: ERROR2
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((array) as *const core::ffi::c_void)); } } else { { kvfree(((array) as *const core::ffi::c_void)); } });
    } // label: ERROR1
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ps) as *const core::ffi::c_void)); } } else { { kvfree(((ps) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 1964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_util_init_gpio_pin_tbl(mut soc_info: *mut cam_hw_soc_info, mut pgpio_num_info: *mut *mut msm_camera_gpio_num_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    let mut gpio_array_size: u32 = 0 as u32;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut gconf: *mut cam_soc_gpio_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_gpio_data);
    let mut gpio_num_info: *mut msm_camera_gpio_num_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_camera_gpio_num_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_gpio_info: {
        rc = (0 as i32);
        val = (0 as i32);
        of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        gconf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_gpio_data);
        gpio_num_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_camera_gpio_num_info);
        if (!(!((*(soc_info)).dev).is_null())) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (1975 as i32), ((b"device node NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        of_node = (*((*(soc_info)).dev)).of_node;
        gconf = (*(soc_info)).gpio_data;
        if (!(!(gconf).is_null())) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (1983 as i32), ((b"No gpio_common_table is found\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*(gconf)).cam_gpio_common_tbl).is_null())) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (1988 as i32), ((b"gpio_common_table is not initialized\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        gpio_array_size = (((*(gconf)).cam_gpio_common_tbl_size) as u32);
        if (!((gpio_array_size) != 0)) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (1995 as i32), ((b"invalid size of gpio table\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(pgpio_num_info)) = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((46u64), (3264 as u32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2000 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((46u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((46u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut msm_camera_gpio_num_info);
        if (!(!((*(pgpio_num_info))).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        gpio_num_info = (*(pgpio_num_info));
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-vana\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2008 as i32), ((b"read gpio-vana failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2011 as i32), ((b"gpio-vana invalid %d\0".as_ptr()) as *const u8), val);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2020 as i32), ((b"gpio-vana %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32));
 };
}
 };
        }
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-vana1\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2026 as i32), ((b"read gpio-vana1 failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2029 as i32), ((b"gpio-vana1 invalid %d\0".as_ptr()) as *const u8), val);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((12 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2038 as i32), ((b"gpio-vana1 %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((12 as i32)) as isize))) as i32));
 };
}
 };
        }
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-vio\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2044 as i32), ((b"read gpio-vio failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2047 as i32), ((b"gpio-vio invalid %d\0".as_ptr()) as *const u8), val);
 };
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2055 as i32), ((b"gpio-vio %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32));
 };
}
 };
        }
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-vaf\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2061 as i32), ((b"read gpio-vaf failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2064 as i32), ((b"gpio-vaf invalid %d\0".as_ptr()) as *const u8), val);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2073 as i32), ((b"gpio-vaf %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32));
 };
}
 };
        }
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-vdig\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2079 as i32), ((b"read gpio-vdig failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2082 as i32), ((b"gpio-vdig invalid %d\0".as_ptr()) as *const u8), val);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2091 as i32), ((b"gpio-vdig %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32));
 };
}
 };
        }
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-reset\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2097 as i32), ((b"read gpio-reset failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2100 as i32), ((b"gpio-reset invalid %d\0".as_ptr()) as *const u8), val);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((8 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2109 as i32), ((b"gpio-reset %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((8 as i32)) as isize))) as i32));
 };
}
 };
        }
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-standby\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2116 as i32), ((b"read gpio-standby failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2119 as i32), ((b"gpio-standby invalid %d\0".as_ptr()) as *const u8), val);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((9 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((9 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2128 as i32), ((b"gpio-standby %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((9 as i32)) as isize))) as i32));
 };
}
 };
        }
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-af-pwdm\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2135 as i32), ((b"read gpio-af-pwdm failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2138 as i32), ((b"gpio-af-pwdm invalid %d\0".as_ptr()) as *const u8), val);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((5 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2147 as i32), ((b"gpio-af-pwdm %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as i32));
 };
}
 };
        }
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-custom1\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2154 as i32), ((b"read gpio-custom1 failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2157 as i32), ((b"gpio-custom1 invalid %d\0".as_ptr()) as *const u8), val);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((10 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((10 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2166 as i32), ((b"gpio-custom1 %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((10 as i32)) as isize))) as i32));
 };
}
 };
        }
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"gpio-custom2\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if ((rc) != (((22 as i32)).wrapping_neg())) {
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2173 as i32), ((b"read gpio-custom2 failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_info;
            } else {
                if ((((val) as u32)) >= (gpio_array_size)) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2176 as i32), ((b"gpio-custom2 invalid %d\0".as_ptr()) as *const u8), val);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_info;
                }
            }
            (*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((11 as i32)) as isize)) = ((((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((val) as isize))).gpio) as u16);
            (*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((11 as i32)) as isize)) = (((1 as i32)) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_init_gpio_pin_tbl\0".as_ptr()) as *const u8), (2185 as i32), ((b"gpio-custom2 %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32));
 };
}
 };
        } else {
            rc = (0 as i32);
        }
        return rc;
    } // label: free_gpio_info
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((gpio_num_info) as *const core::ffi::c_void)); } } else { { kvfree(((gpio_num_info) as *const core::ffi::c_void)); } });
    gpio_num_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_camera_gpio_num_info);
    return rc;
    0 as i32
}

// source line 2198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_camera_pinctrl_init(mut sensor_pctrl: *mut msm_pinctrl_info, mut dev: *mut device) -> i32 {
    (*(sensor_pctrl)).pinctrl = devm_pinctrl_get(dev);
    if IS_ERR_OR_NULL((((*(sensor_pctrl)).pinctrl) as *const core::ffi::c_void)) {
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_camera_pinctrl_init\0".as_ptr()) as *const u8), (2204 as i32), ((b"Getting pinctrl handle failed\0".as_ptr()) as *const u8));
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(sensor_pctrl)).gpio_state_active = pinctrl_lookup_state((*(sensor_pctrl)).pinctrl, ((b"cam_default\0".as_ptr()) as *const u8));
    if IS_ERR_OR_NULL((((*(sensor_pctrl)).gpio_state_active) as *const core::ffi::c_void)) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"msm_camera_pinctrl_init\0".as_ptr()) as *const u8), (2212 as i32), ((b"Failed to get the active state pinctrl handle\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(sensor_pctrl)).gpio_state_suspend = pinctrl_lookup_state((*(sensor_pctrl)).pinctrl, ((b"cam_suspend\0".as_ptr()) as *const u8));
    if IS_ERR_OR_NULL((((*(sensor_pctrl)).gpio_state_suspend) as *const core::ffi::c_void)) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"msm_camera_pinctrl_init\0".as_ptr()) as *const u8), (2220 as i32), ((b"Failed to get the suspend state pinctrl handle\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_bob_pwm_mode_switch(mut soc_info: *mut cam_hw_soc_info, mut bob_reg_idx: i32, mut flag: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut op_current: u32 = (if ((((flag) as i32)) == ((1 as i32))) { (*((((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32)).wrapping_offset((bob_reg_idx) as isize)) } else { (0 as u32) });
    if (((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((bob_reg_idx) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator))) {
        rc = cam_wrapper_regulator_set_load((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((bob_reg_idx) as isize)), ((op_current) as i32), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((bob_reg_idx) as isize)));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (35 as i32), (2 as i32), ((b"cam_sensor_bob_pwm_mode_switch\0".as_ptr()) as *const u8), (2239 as i32), ((b"BoB PWM SetLoad failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    return rc;
}

// source line 2245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cam_sensor_handle_reg_gpio(mut seq_type: i32, mut gpio_num_info: *mut msm_camera_gpio_num_info, mut val: i32) -> i32 {
    let mut gpio_offset: i32 = ((1 as i32)).wrapping_neg();
    if (!(!(gpio_num_info).is_null())) {
        { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"msm_cam_sensor_handle_reg_gpio\0".as_ptr()) as *const u8), (2251 as i32), ((b"Input Parameters are not proper\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_cam_sensor_handle_reg_gpio\0".as_ptr()) as *const u8), (2255 as i32), ((b"Seq type: %d, config: %d\0".as_ptr()) as *const u8), seq_type, val);
 };
}
 };
    gpio_offset = seq_type;
    if (((((*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset((gpio_offset) as isize))) as i32)) == ((1 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"msm_cam_sensor_handle_reg_gpio\0".as_ptr()) as *const u8), (2261 as i32), ((b"VALID GPIO offset: %d, seqtype: %d\0".as_ptr()) as *const u8), gpio_offset, seq_type);
 };
}
 };
        cam_res_mgr_gpio_set_value((((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset((gpio_offset) as isize))) as u32), val);
    }
    return (0 as i32);
}

// source line 2270
unsafe extern "C" fn cam_config_mclk_reg(mut ctrl: *mut cam_sensor_power_ctrl_t, mut soc_info: *mut cam_hw_soc_info, mut index: i32) -> i32 {
    let mut num_vreg: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut idx: i32 = (0 as i32);
    let mut ps: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut pd: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    num_vreg = (((*(soc_info)).num_rgltr) as i32);
    pd = (((((*(ctrl)).power_down_setting).wrapping_offset((index) as isize))) as *mut cam_sensor_power_setting);
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (num_vreg))) { break '__kf_loop_1; }
            if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_clk\0".as_ptr()) as *const u8))) != 0)) {
                ps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                {
                    idx = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((idx) < ((((*(ctrl)).power_setting_size) as i32)))) { break '__kf_loop_2; }
                        if ((((*((*(ctrl)).power_setting).wrapping_offset((idx) as isize))).seq_type) == ((*(pd)).seq_type)) {
                            ps = (((((*(ctrl)).power_setting).wrapping_offset((idx) as isize))) as *mut cam_sensor_power_setting);
                            break '__kf_loop_2;
                        }
                    }
                }
                if ((ps) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_config_mclk_reg\0".as_ptr()) as *const u8), (2293 as i32), ((b"Disable MCLK Regulator\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = cam_soc_util_regulator_disable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_delay)) as *mut u32)).wrapping_offset((j) as isize)));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_config_mclk_reg\0".as_ptr()) as *const u8), (2305 as i32), ((b"MCLK REG DISALBE FAILED: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                    (*((((&raw mut (*(ps)).data)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void);
                }
            }
        }
    }
    return rc;
}

// source line 2318
unsafe extern "C" fn cam_sensor_check_skip_delay(mut ctrl: *mut cam_sensor_power_ctrl_t, mut power_setting: *mut cam_sensor_power_setting, mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut num_vreg: i32 = (0 as i32);
    let mut vreg_idx: i32 = (0 as i32);
    let mut gpio_num_info: *mut msm_camera_gpio_num_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_camera_gpio_num_info);
    let mut skip_flag: bool = ((0 as i32)) != 0;
    num_vreg = (((*(soc_info)).num_rgltr) as i32);
    gpio_num_info = (*(ctrl)).gpio_num_info;
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting)) != (power_setting)) {
        match (((*(power_setting)).seq_type) as i128) {
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            8 | 9 | 10 | 11 => '__kf_sw_1: {
                if (!(!(gpio_num_info).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_check_skip_delay\0".as_ptr()) as *const u8), (2337 as i32), ((b"Invalid gpio_num_info\0".as_ptr()) as *const u8));
 };
}
 };
                    return ((skip_flag) as i32);
                }
                rc = cam_res_mgr_gpio_get_value((((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((*(power_setting)).seq_type) as isize))) as u32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"cam_sensor_check_skip_delay\0".as_ptr()) as *const u8), (2352 as i32), ((b"Get GPIO status failed\0".as_ptr()) as *const u8));
 };
                } else {
                    skip_flag = ((if (((((*(power_setting)).config_val) == (((rc) as i64)))) && ((cam_power_up_optimize_debug) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
                    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_check_skip_delay\0".as_ptr()) as *const u8), (2357 as i32), ((b"gpio %d, rc:%d target val:%d, skip flag:%d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((*(power_setting)).seq_type) as isize))) as i32), rc, (((*(power_setting)).config_val) as i32), ((skip_flag) as i32));
 };
}
 };
                    return ((skip_flag) as i32);
                }
                break '__kf_sw_1;
            },
            1 | 12 | 2 | 3 | 4 | 5 | 6 | 7 | 13 | 14 => '__kf_sw_1: {
                if (((((*(power_setting)).seq_val) as i32)) == ((100 as i32))) {
                    return ((skip_flag) as i32);
                }
                if (((((*(power_setting)).seq_val) as i32)) >= ((9 as i32))) {
                    { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"cam_sensor_check_skip_delay\0".as_ptr()) as *const u8), (2378 as i32), ((b"vreg index %d >= max %d\0".as_ptr()) as *const u8), (((*(power_setting)).seq_val) as i32), (9 as i32));
 };
                    return ((skip_flag) as i32);
                }
                if (((((*(power_setting)).seq_val) as i32)) < (num_vreg)) {
                    vreg_idx = (((*(power_setting)).seq_val) as i32);
                    if IS_ERR_OR_NULL((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize))) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize))) as *const core::ffi::c_void))) as i32);
                        rc = (if (rc) != 0 { rc } else { ((22 as i32)).wrapping_neg() });
                        { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"cam_sensor_check_skip_delay\0".as_ptr()) as *const u8), (2389 as i32), ((b"%s get failed %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((vreg_idx) as isize)), rc);
 };
                        return ((skip_flag) as i32);
                    }
                    rc = cam_soc_util_get_regulator_enable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((vreg_idx) as isize)));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"cam_sensor_check_skip_delay\0".as_ptr()) as *const u8), (2396 as i32), ((b"get enable status failed,rc %d\0".as_ptr()) as *const u8), rc);
 };
                    } else {
                        skip_flag = ((if ((((rc) != ((0 as i32)))) && ((cam_power_up_optimize_debug) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
                        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_check_skip_delay\0".as_ptr()) as *const u8), (2401 as i32), ((b"seq_type %d enable status %d, skip flag:%d\0".as_ptr()) as *const u8), (*(power_setting)).seq_type, rc, ((skip_flag) as i32));
 };
}
 };
                        return ((skip_flag) as i32);
                    }
                } else {
                    { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"cam_sensor_check_skip_delay\0".as_ptr()) as *const u8), (2406 as i32), ((b"usr_idx:%d dts_idx:%d\0".as_ptr()) as *const u8), (((*(power_setting)).seq_val) as i32), num_vreg);
 };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"cam_sensor_check_skip_delay\0".as_ptr()) as *const u8), (2411 as i32), ((b"error power seq type %d\0".as_ptr()) as *const u8), (*(power_setting)).seq_type);
 };
                break '__kf_sw_1;
            },
        }
    }
    return ((skip_flag) as i32);
}

// source line 2418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_core_power_up(mut ctrl: *mut cam_sensor_power_ctrl_t, mut soc_info: *mut cam_hw_soc_info, mut i3c_probe_status: *mut completion) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut num_vreg: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vreg_idx: i32 = 0 as i32;
    let mut power_setting: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut next_power_setting: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut gpio_num_info: *mut msm_camera_gpio_num_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_camera_gpio_num_info);
    let mut time_left: i64 = 0 as i64;
    let mut seq_min_volt: u32 = 0 as u32;
    let mut seq_max_volt: u32 = 0 as u32;
    let mut delay_skip: bool = false;
    '__lbl_power_up_failed: {
        rc = (0 as i32);
        index = (0 as i32);
        ret = (0 as i32);
        j = (0 as i32);
        i = (0 as i32);
        vreg_idx = ((1 as i32)).wrapping_neg();
        power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
        next_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
        gpio_num_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_camera_gpio_num_info);
        seq_min_volt = (0 as u32);
        seq_max_volt = (0 as u32);
        delay_skip = ((0 as i32)) != 0;
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2431 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
        if (!(!(ctrl).is_null())) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2433 as i32), ((b"Invalid ctrl handle\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        gpio_num_info = (*(ctrl)).gpio_num_info;
        num_vreg = (((*(soc_info)).num_rgltr) as i32);
        if ((((num_vreg) <= ((0 as i32)))) || (((num_vreg) > ((10 as i32))))) {
            if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2443 as i32), ((b"Bypass parameter check num_vreg %d\0".as_ptr()) as *const u8), num_vreg);
 };
}
 };
            } else {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2445 as i32), ((b"failed: num_vreg %d\0".as_ptr()) as *const u8), num_vreg);
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
        ret = msm_camera_pinctrl_init((((&raw mut (*(ctrl)).pinctrl_info)) as *mut msm_pinctrl_info), (*(ctrl)).dev);
        if ((ret) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2453 as i32), ((b"Initialization of pinctrl failed\0".as_ptr()) as *const u8));
 };
}
 };
            (*(ctrl)).cam_pinctrl_status = (0 as u8);
        } else {
            (*(ctrl)).cam_pinctrl_status = (((1 as i32)) as u8);
        }
        rc = cam_sensor_util_request_gpio_table(soc_info, (1 as i32));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2461 as i32), ((b"request gpio table failed\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((*(ctrl)).cam_pinctrl_status) != 0 {
            ret = pinctrl_select_state(((*(ctrl)).pinctrl_info).pinctrl, ((*(ctrl)).pinctrl_info).gpio_state_active);
            if (ret) != 0 {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2470 as i32), ((b"cannot set pin to active state\0".as_ptr()) as *const u8));
 };
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2473 as i32), ((b"power setting size: %d\0".as_ptr()) as *const u8), (((*(ctrl)).power_setting_size) as i32));
 };
}
 };
        {
            index = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((index) < ((((*(ctrl)).power_setting_size) as i32)))) { break '__kf_loop_1; }
                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2476 as i32), ((b"index: %d\0".as_ptr()) as *const u8), index);
 };
}
 };
                power_setting = (((((*(ctrl)).power_setting).wrapping_offset((index) as isize))) as *mut cam_sensor_power_setting);
                if (!(!(power_setting).is_null())) {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2481 as i32), ((b"Invalid power up settings for index %d\0".as_ptr()) as *const u8), index);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                next_power_setting = (if ((((index).wrapping_add((1 as i32)))) < ((((*(ctrl)).power_setting_size) as i32))) { (((((*(ctrl)).power_setting).wrapping_offset((((index).wrapping_add((1 as i32)))) as isize))) as *mut cam_sensor_power_setting) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting) });
                { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2488 as i32), ((b"seq_type %d\0".as_ptr()) as *const u8), (*(power_setting)).seq_type);
 };
}
 };
                match (((*(power_setting)).seq_type) as i128) {
                    0 => '__kf_sw_2: {
                        if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
                            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2493 as i32), ((b"Bypass mclk enable\0".as_ptr()) as *const u8));
 };
}
 };
                            continue '__kf_loop_1;
                        }
                        if (((((*(power_setting)).seq_val) as u32)) >= ((*(soc_info)).num_clk)) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2500 as i32), ((b"clk index %d >= max %u\0".as_ptr()) as *const u8), (((*(power_setting)).seq_val) as i32), (*(soc_info)).num_clk);
 };
                            break '__lbl_power_up_failed;
                        }
                        {
                            j = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < (num_vreg))) { break '__kf_loop_3; }
                                if (!((strcmp((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((b"cam_clk\0".as_ptr()) as *const u8))) != 0)) {
                                    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2507 as i32), ((b"Enable cam_clk: %d\0".as_ptr()) as *const u8), j);
 };
}
 };
                                    if IS_ERR_OR_NULL((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize))) as *const core::ffi::c_void)) {
                                        rc = ((__kforge_ptr_err((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize))) as *const core::ffi::c_void))) as i32);
                                        rc = (if (rc) != 0 { rc } else { ((22 as i32)).wrapping_neg() });
                                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2517 as i32), ((b"vreg %s %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), rc);
 };
                                        break '__lbl_power_up_failed;
                                    }
                                    rc = cam_soc_util_regulator_enable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_delay)) as *mut u32)).wrapping_offset((j) as isize)));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2530 as i32), ((b"Reg enable failed\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_power_up_failed;
                                    }
                                    (*((((&raw mut (*(power_setting)).data)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void);
                                }
                            }
                        }
                        if ((*(power_setting)).config_val) != 0 {
                            (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((*(power_setting)).seq_val) as isize)) = (((*(power_setting)).config_val) as i32);
                        }
                        {
                            j = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_4; }
                                rc = cam_soc_util_clk_enable(soc_info, ((1 as i32)).wrapping_neg(), ((0 as i32)) != 0, j, (0 as i32));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2546 as i32), ((b"Failed in clk enable %d\0".as_ptr()) as *const u8), i);
 };
                                    break '__kf_loop_4;
                                }
                            }
                        }
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2552 as i32), ((b"clk enable failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_power_up_failed;
                        }
                        break '__kf_sw_2;
                    },
                    8 | 9 | 10 | 11 => '__kf_sw_2: {
                        if (!(!(gpio_num_info).is_null())) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2561 as i32), ((b"Invalid gpio_num_info\0".as_ptr()) as *const u8));
 };
                            break '__lbl_power_up_failed;
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2566 as i32), ((b"gpio set val %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((*(power_setting)).seq_type) as isize))) as i32));
 };
}
 };
                        rc = msm_cam_sensor_handle_reg_gpio((((*(power_setting)).seq_type) as i32), gpio_num_info, (((*(power_setting)).config_val) as i32));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2574 as i32), ((b"Error in handling VREG GPIO\0".as_ptr()) as *const u8));
 };
                            break '__lbl_power_up_failed;
                        }
                        break '__kf_sw_2;
                    },
                    1 | 12 | 2 | 3 | 4 | 5 | 6 | 7 | 13 | 14 => '__kf_sw_2: {
                        if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
                            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2592 as i32), ((b"Bypass regulator enable seq_type %d\0".as_ptr()) as *const u8), (*(power_setting)).seq_type);
 };
}
 };
                            continue '__kf_loop_1;
                        }
                        if (((((*(power_setting)).seq_val) as i32)) == ((100 as i32))) {
                            break '__kf_sw_2;
                        }
                        if (((((*(power_setting)).seq_val) as i32)) >= ((9 as i32))) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2602 as i32), ((b"vreg index %d >= max %d\0".as_ptr()) as *const u8), (((*(power_setting)).seq_val) as i32), (9 as i32));
 };
                            break '__lbl_power_up_failed;
                        }
                        if (((((*(power_setting)).seq_val) as i32)) < (num_vreg)) {
                            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2606 as i32), ((b"Enable Regulator\0".as_ptr()) as *const u8));
 };
}
 };
                            vreg_idx = (((*(power_setting)).seq_val) as i32);
                            if IS_ERR_OR_NULL((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize))) as *const core::ffi::c_void)) {
                                rc = ((__kforge_ptr_err((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize))) as *const core::ffi::c_void))) as i32);
                                rc = (if (rc) != 0 { rc } else { ((22 as i32)).wrapping_neg() });
                                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2616 as i32), ((b"%s get failed %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((vreg_idx) as isize)), rc);
 };
                                break '__lbl_power_up_failed;
                            }
                            if (*(power_setting)).valid_config {
                                seq_min_volt = (((*(power_setting)).config_val) as u32);
                                seq_max_volt = (((*(power_setting)).config_val) as u32);
                            } else {
                                seq_min_volt = (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((vreg_idx) as isize));
                                seq_max_volt = (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((vreg_idx) as isize));
                            }
                            rc = cam_soc_util_regulator_enable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((vreg_idx) as isize)), seq_min_volt, seq_max_volt, (*((((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32)).wrapping_offset((vreg_idx) as isize)), (*((((&raw mut (*(soc_info)).rgltr_delay)) as *mut u32)).wrapping_offset((vreg_idx) as isize)));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2639 as i32), ((b"Reg Enable failed for %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((vreg_idx) as isize)));
 };
                                break '__lbl_power_up_failed;
                            }
                            (*((((&raw mut (*(power_setting)).data)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize))) as *mut core::ffi::c_void);
                        } else {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2646 as i32), ((b"usr_idx:%d dts_idx:%d\0".as_ptr()) as *const u8), (((*(power_setting)).seq_val) as i32), num_vreg);
 };
                        }
                        rc = msm_cam_sensor_handle_reg_gpio((((*(power_setting)).seq_type) as i32), gpio_num_info, (1 as i32));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2654 as i32), ((b"Error in handling VREG GPIO\0".as_ptr()) as *const u8));
 };
                            break '__lbl_power_up_failed;
                        }
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2660 as i32), ((b"error power seq type %d\0".as_ptr()) as *const u8), (*(power_setting)).seq_type);
 };
                        break '__kf_sw_2;
                    },
                }
                delay_skip = (cam_sensor_check_skip_delay(ctrl, next_power_setting, soc_info)) != 0;
                if (!(delay_skip)) {
                    if (((((*(power_setting)).delay) as i32)) > ((20 as i32))) {
                        msleep((((*(power_setting)).delay) as u32));
                    } else {
                        if ((*(power_setting)).delay) != 0 {
                            usleep_range((((((((*(power_setting)).delay) as i32)).wrapping_mul((1000 as i32)))) as u64), (((((((((*(power_setting)).delay) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((5 as i32)))) as u64));
                        }
                    }
                }
            }
        }
        if !(i3c_probe_status).is_null() {
            time_left = ((cam_common_wait_for_completion_timeout(i3c_probe_status, msecs_to_jiffies((((10 as i32)) as u32)))) as i64);
            if (!((time_left) != 0)) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2679 as i32), ((b"Wait for I3C probe timedout\0".as_ptr()) as *const u8));
 };
                rc = ((110 as i32)).wrapping_neg();
                break '__lbl_power_up_failed;
            }
        }
        return (0 as i32);
    } // label: power_up_failed
    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2687 as i32), ((b"failed. rc:%d\0".as_ptr()) as *const u8), rc);
 };
    {
        { let __old = index; let __nv = (__old).wrapping_sub(1); index = __nv; __old };
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = index; let __nv = (__old).wrapping_sub(1); index = __nv; __old }; }
            if !(((index) >= ((0 as i32)))) { break '__kf_loop_5; }
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2689 as i32), ((b"index %d\0".as_ptr()) as *const u8), index);
 };
}
 };
            power_setting = (((((*(ctrl)).power_setting).wrapping_offset((index) as isize))) as *mut cam_sensor_power_setting);
            (*(ctrl)).fail_type = (*(power_setting)).seq_type;
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2695 as i32), ((b"type %d\0".as_ptr()) as *const u8), (*(power_setting)).seq_type);
 };
}
 };
            match (((*(power_setting)).seq_type) as i128) {
                0 => '__kf_sw_6: {
                    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
                        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2699 as i32), ((b"Bypass mclk disable\0".as_ptr()) as *const u8));
 };
}
 };
                        continue '__kf_loop_5;
                    }
                    {
                        i = (((((*(soc_info)).num_clk).wrapping_sub((((1 as i32)) as u32)))) as i32);
                        let mut __kf_first_7: bool = true;
                        '__kf_loop_7: loop {
                            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                            if !(((i) >= ((0 as i32)))) { break '__kf_loop_7; }
                            cam_soc_util_clk_disable(soc_info, ((1 as i32)).wrapping_neg(), ((0 as i32)) != 0, i);
                        }
                    }
                    ret = cam_config_mclk_reg(ctrl, soc_info, index);
                    if ((ret) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2709 as i32), ((b"config clk reg failed rc: %d\0".as_ptr()) as *const u8), ret);
 };
                        continue '__kf_loop_5;
                    }
                    break '__kf_sw_6;
                },
                8 | 9 | 10 | 11 => '__kf_sw_6: {
                    if (!(!(gpio_num_info).is_null())) {
                        continue '__kf_loop_5;
                    }
                    if (!(((*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((*(power_setting)).seq_type) as isize))) != 0)) {
                        continue '__kf_loop_5;
                    }
                    cam_res_mgr_gpio_set_value((((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((*(power_setting)).seq_type) as isize))) as u32), (0 as i32));
                    break '__kf_sw_6;
                },
                1 | 12 | 2 | 3 | 4 | 5 | 6 | 7 | 13 | 14 => '__kf_sw_6: {
                    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
                        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2740 as i32), ((b"Bypass regulator disable seq_type %d\0".as_ptr()) as *const u8), (*(power_setting)).seq_type);
 };
}
 };
                        continue '__kf_loop_5;
                    }
                    if (((((*(power_setting)).seq_val) as i32)) < (num_vreg)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2745 as i32), ((b"Disable Regulator\0".as_ptr()) as *const u8));
 };
}
 };
                        vreg_idx = (((*(power_setting)).seq_val) as i32);
                        rc = cam_soc_util_regulator_disable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((vreg_idx) as isize)), (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((vreg_idx) as isize)), (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((vreg_idx) as isize)), (*((((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32)).wrapping_offset((vreg_idx) as isize)), (*((((&raw mut (*(soc_info)).rgltr_delay)) as *mut u32)).wrapping_offset((vreg_idx) as isize)));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2759 as i32), ((b"Fail to disalbe reg: %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((vreg_idx) as isize)));
 };
                            (*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                            msm_cam_sensor_handle_reg_gpio((((*(power_setting)).seq_type) as i32), gpio_num_info, (0 as i32));
                            continue '__kf_loop_5;
                        }
                        (*((((&raw mut (*(power_setting)).data)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((vreg_idx) as isize))) as *mut core::ffi::c_void);
                    } else {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2772 as i32), ((b"seq_val:%d > num_vreg: %d\0".as_ptr()) as *const u8), (((*(power_setting)).seq_val) as i32), num_vreg);
 };
                    }
                    msm_cam_sensor_handle_reg_gpio((((*(power_setting)).seq_type) as i32), gpio_num_info, (0 as i32));
                    break '__kf_sw_6;
                },
                _ => '__kf_sw_6: {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2781 as i32), ((b"error power seq type %d\0".as_ptr()) as *const u8), (*(power_setting)).seq_type);
 };
                    break '__kf_sw_6;
                },
            }
            if (((((*(power_setting)).delay) as i32)) > ((20 as i32))) {
                msleep((((*(power_setting)).delay) as u32));
            } else {
                if ((*(power_setting)).delay) != 0 {
                    usleep_range((((((((*(power_setting)).delay) as i32)).wrapping_mul((1000 as i32)))) as u64), (((((((((*(power_setting)).delay) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((5 as i32)))) as u64));
                }
            }
        }
    }
    if ((*(ctrl)).cam_pinctrl_status) != 0 {
        ret = pinctrl_select_state(((*(ctrl)).pinctrl_info).pinctrl, ((*(ctrl)).pinctrl_info).gpio_state_suspend);
        if (ret) != 0 {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_core_power_up\0".as_ptr()) as *const u8), (2797 as i32), ((b"cannot set pin to suspend state\0".as_ptr()) as *const u8));
 };
        }
        devm_pinctrl_put(((*(ctrl)).pinctrl_info).pinctrl);
    }
    (*(ctrl)).cam_pinctrl_status = (0 as u8);
    cam_sensor_util_request_gpio_table(soc_info, (0 as i32));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2808
unsafe extern "C" fn msm_camera_get_power_settings(mut ctrl: *mut cam_sensor_power_ctrl_t, mut seq_type: u32, mut seq_val: u16) -> *mut cam_sensor_power_setting {
    let mut power_setting: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut ps: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut idx: i32 = 0 as i32;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((((*(ctrl)).power_setting_size) as i32)))) { break '__kf_loop_1; }
            power_setting = (((((*(ctrl)).power_setting).wrapping_offset((idx) as isize))) as *mut cam_sensor_power_setting);
            if (((((*(power_setting)).seq_type) == (seq_type))) && ((((((*(power_setting)).seq_val) as i32)) == (((seq_val) as i32))))) {
                ps = power_setting;
                return ps;
            }
        }
    }
    return ps;
}

// source line 2828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_util_power_down(mut ctrl: *mut cam_sensor_power_ctrl_t, mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut index: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut num_vreg: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut pd: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut ps: *mut cam_sensor_power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    let mut gpio_num_info: *mut msm_camera_gpio_num_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_camera_gpio_num_info);
    { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2836 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
    if (((!(!(ctrl).is_null()))) || ((!(!(soc_info).is_null())))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2838 as i32), ((b"failed ctrl %pK\0".as_ptr()) as *const u8), ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    gpio_num_info = (*(ctrl)).gpio_num_info;
    num_vreg = (((*(soc_info)).num_rgltr) as i32);
    if ((((num_vreg) <= ((0 as i32)))) || (((num_vreg) > ((10 as i32))))) {
        if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2848 as i32), ((b"Bypass parameter check num_vreg %d\0".as_ptr()) as *const u8), num_vreg);
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2850 as i32), ((b"failed: num_vreg %d\0".as_ptr()) as *const u8), num_vreg);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((((*(ctrl)).power_down_setting_size) as i32)) > ((12 as i32))) {
        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2857 as i32), ((b"Invalid: power setting size %d\0".as_ptr()) as *const u8), (((*(ctrl)).power_setting_size) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((((*(ctrl)).power_down_setting_size) as i32)))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2862 as i32), ((b"power_down_index %d\0".as_ptr()) as *const u8), index);
 };
}
 };
            pd = (((((*(ctrl)).power_down_setting).wrapping_offset((index) as isize))) as *mut cam_sensor_power_setting);
            if (!(!(pd).is_null())) {
                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2867 as i32), ((b"Invalid power down settings for index %d\0".as_ptr()) as *const u8), index);
 };
                return ((22 as i32)).wrapping_neg();
            }
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2871 as i32), ((b"seq_type %d\0".as_ptr()) as *const u8), (*(pd)).seq_type);
 };
}
 };
            match (((*(pd)).seq_type) as i128) {
                0 => '__kf_sw_2: {
                    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
                        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2875 as i32), ((b"Bypass mclk disable\0".as_ptr()) as *const u8));
 };
}
 };
                        continue '__kf_loop_1;
                    }
                    {
                        i = (((((*(soc_info)).num_clk).wrapping_sub((((1 as i32)) as u32)))) as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
                            cam_soc_util_clk_disable(soc_info, ((1 as i32)).wrapping_neg(), ((0 as i32)) != 0, i);
                        }
                    }
                    ret = cam_config_mclk_reg(ctrl, soc_info, index);
                    if ((ret) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2886 as i32), ((b"config clk reg failed rc: %d\0".as_ptr()) as *const u8), ret);
 };
                        continue '__kf_loop_1;
                    }
                    break '__kf_sw_2;
                },
                8 | 9 | 10 | 11 => '__kf_sw_2: {
                    if (!(((*((((&raw mut (*(gpio_num_info)).valid)) as *mut u8)).wrapping_offset(((*(pd)).seq_type) as isize))) != 0)) {
                        continue '__kf_loop_1;
                    }
                    cam_res_mgr_gpio_set_value((((*((((&raw mut (*(gpio_num_info)).gpio_num)) as *mut u16)).wrapping_offset(((*(pd)).seq_type) as isize))) as u32), (((*(pd)).config_val) as i32));
                    break '__kf_sw_2;
                },
                1 | 12 | 2 | 3 | 4 | 5 | 6 | 7 | 13 | 14 => '__kf_sw_2: {
                    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
                        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2918 as i32), ((b"Bypass regulator disable seq_type %d\0".as_ptr()) as *const u8), (*(pd)).seq_type);
 };
}
 };
                        continue '__kf_loop_1;
                    }
                    if (((((*(pd)).seq_val) as i32)) == ((100 as i32))) {
                        break '__kf_sw_2;
                    }
                    ps = msm_camera_get_power_settings(ctrl, (*(pd)).seq_type, (*(pd)).seq_val);
                    if !(ps).is_null() {
                        if (((((*(pd)).seq_val) as i32)) < (num_vreg)) {
                            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2931 as i32), ((b"Disable Regulator\0".as_ptr()) as *const u8));
 };
}
 };
                            ret = cam_soc_util_regulator_disable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset(((*(ps)).seq_val) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset(((*(ps)).seq_val) as isize)), (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset(((*(ps)).seq_val) as isize)), (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset(((*(ps)).seq_val) as isize)), (*((((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32)).wrapping_offset(((*(ps)).seq_val) as isize)), (*((((&raw mut (*(soc_info)).rgltr_delay)) as *mut u32)).wrapping_offset(((*(ps)).seq_val) as isize)));
                            if (ret) != 0 {
                                { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2943 as i32), ((b"Reg: %s disable failed\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset(((*(ps)).seq_val) as isize)));
 };
                                msm_cam_sensor_handle_reg_gpio((((*(pd)).seq_type) as i32), gpio_num_info, (0 as i32));
                                continue '__kf_loop_1;
                            }
                            (*((((&raw mut (*(ps)).data)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset(((*(ps)).seq_val) as isize))) as *mut core::ffi::c_void);
                        } else {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2956 as i32), ((b"seq_val:%d > num_vreg: %d\0".as_ptr()) as *const u8), (((*(pd)).seq_val) as i32), num_vreg);
 };
                        }
                    } else {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2960 as i32), ((b"error in power up/down seq\0".as_ptr()) as *const u8));
 };
                    }
                    ret = msm_cam_sensor_handle_reg_gpio((((*(pd)).seq_type) as i32), gpio_num_info, (0 as i32));
                    if ((ret) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2967 as i32), ((b"Error disabling VREG GPIO\0".as_ptr()) as *const u8));
 };
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2971 as i32), ((b"error power seq type %d\0".as_ptr()) as *const u8), (*(pd)).seq_type);
 };
                    break '__kf_sw_2;
                },
            }
            if (((((*(pd)).delay) as i32)) > ((20 as i32))) {
                msleep((((*(pd)).delay) as u32));
            } else {
                if ((*(pd)).delay) != 0 {
                    usleep_range((((((((*(pd)).delay) as i32)).wrapping_mul((1000 as i32)))) as u64), (((((((((*(pd)).delay) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((5 as i32)))) as u64));
                }
            }
        }
    }
    if ((*(ctrl)).cam_pinctrl_status) != 0 {
        ret = pinctrl_select_state(((*(ctrl)).pinctrl_info).pinctrl, ((*(ctrl)).pinctrl_info).gpio_state_suspend);
        if (ret) != 0 {
            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_sensor_util_power_down\0".as_ptr()) as *const u8), (2986 as i32), ((b"cannot set pin to suspend state\0".as_ptr()) as *const u8));
 };
        }
        devm_pinctrl_put(((*(ctrl)).pinctrl_info).pinctrl);
    }
    cam_sensor_util_request_gpio_table(soc_info, (0 as i32));
    (*(ctrl)).cam_pinctrl_status = (0 as u8);
    return (0 as i32);
}

// source line 2997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_utils_parse_pm_ctrl_flag(mut of_node: *mut device_node, mut io_master_info: *mut camera_io_master) {
    let mut of_parent: *mut device_node = of_get_next_parent(of_node);
    if ((((((of_parent) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) && (((io_master_info) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_io_master)))))) && ((((*(io_master_info)).qup_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client))))) {
        (*((*(io_master_info)).qup_client)).pm_ctrl_client_enable = of_property_read_bool(((of_parent) as *const device_node), ((b"qcom,pm-ctrl-client\0".as_ptr()) as *const u8));
    }
}

// source line 3011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_power_sync_mutex(mut cci_client: *mut cam_sensor_cci_client, mut master: i32) {
    if ((((!(cci_client).is_null()) && ((((((*(cci_client)).cci_device) as i32)) < ((4 as i32)))))) && (((master) < ((3 as i32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"init_power_sync_mutex\0".as_ptr()) as *const u8), (3014 as i32), ((b"[ParklensLog] init cam_power_up_sync_mutex cci[%d],master[%d]\0".as_ptr()) as *const u8), (((*(cci_client)).cci_device) as i32), master);
 };
}
 };
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            __mutex_init((((((((((((&raw mut (cam_power_up_sync_mutex))) as *mut [mutex; 3])).wrapping_offset(((*(cci_client)).cci_device) as isize))) as *mut mutex)).wrapping_offset((master) as isize))) as *mut mutex), ((b"&cam_power_up_sync_mutex[cci_client->cci_device][master]\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
    } else {
        if (!(!(cci_client).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"init_power_sync_mutex\0".as_ptr()) as *const u8), (3017 as i32), ((b"[ParklensLog] cci_client %pK\0".as_ptr()) as *const u8), cci_client);
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"init_power_sync_mutex\0".as_ptr()) as *const u8), (3019 as i32), ((b"[ParklensLog] cci[%d]! MAX:%d, master[%d] MAX\0".as_ptr()) as *const u8), (((*(cci_client)).cci_device) as i32), (4 as i32), master, (3 as i32));
 };
        }
    }
}

// source line 3023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lock_power_sync_mutex(mut cci_client: *mut cam_sensor_cci_client, mut master: i32) {
    if ((((!(cci_client).is_null()) && ((((((*(cci_client)).cci_device) as i32)) < ((4 as i32)))))) && (((master) < ((3 as i32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"lock_power_sync_mutex\0".as_ptr()) as *const u8), (3026 as i32), ((b"[ParklensLog] mutex_lock cci[%d],master[%d]\0".as_ptr()) as *const u8), (((*(cci_client)).cci_device) as i32), master);
 };
}
 };
        mutex_lock((((((((((((&raw mut (cam_power_up_sync_mutex))) as *mut [mutex; 3])).wrapping_offset(((*(cci_client)).cci_device) as isize))) as *mut mutex)).wrapping_offset((master) as isize))) as *mut mutex));
    } else {
        if (!(!(cci_client).is_null())) {
            { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"lock_power_sync_mutex\0".as_ptr()) as *const u8), (3029 as i32), ((b"[ParklensLog] cci_client %pK\0".as_ptr()) as *const u8), cci_client);
 };
        } else {
            { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"lock_power_sync_mutex\0".as_ptr()) as *const u8), (3031 as i32), ((b"[ParklensLog] cci[%d]! MAX:%d, master[%d] MAX\0".as_ptr()) as *const u8), (((*(cci_client)).cci_device) as i32), (4 as i32), master, (3 as i32));
 };
        }
    }
}

// source line 3035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn unlock_power_sync_mutex(mut cci_client: *mut cam_sensor_cci_client, mut master: i32) {
    if ((((!(cci_client).is_null()) && ((((((*(cci_client)).cci_device) as i32)) < ((4 as i32)))))) && (((master) < ((3 as i32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((34359738368 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (35 as i32), (4 as i32), ((b"unlock_power_sync_mutex\0".as_ptr()) as *const u8), (3038 as i32), ((b"[ParklensLog] mutex_unlock cci[%d],master[%d]\0".as_ptr()) as *const u8), (((*(cci_client)).cci_device) as i32), master);
 };
}
 };
        mutex_unlock((((((((((((&raw mut (cam_power_up_sync_mutex))) as *mut [mutex; 3])).wrapping_offset(((*(cci_client)).cci_device) as isize))) as *mut mutex)).wrapping_offset((master) as isize))) as *mut mutex));
    } else {
        if (!(!(cci_client).is_null())) {
            { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"unlock_power_sync_mutex\0".as_ptr()) as *const u8), (3041 as i32), ((b"[ParklensLog] cci_client %pK\0".as_ptr()) as *const u8), cci_client);
 };
        } else {
            { cam_print_log((3 as i32), (35 as i32), (3 as i32), ((b"unlock_power_sync_mutex\0".as_ptr()) as *const u8), (3043 as i32), ((b"[ParklensLog] cci[%d]! MAX:%d, master[%d] MAX\0".as_ptr()) as *const u8), (((*(cci_client)).cci_device) as i32), (4 as i32), master, (3 as i32));
 };
        }
    }
}

// source line 3047
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_notify_v4l2_error_event(mut name: *mut u8, mut ctrl: *mut core::ffi::c_void, mut id: u32, mut error_type: u32, mut error_code: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut req_msg: cam_req_mgr_message = core::mem::zeroed::<cam_req_mgr_message>();
    if ((ctrl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        if !(strnstr(((name) as *const u8), ((b"cam-sensor\0".as_ptr()) as *const u8), strlen(((b"cam-sensor\0".as_ptr()) as *const u8)))).is_null() {
            let mut s_ctrl: *mut cam_sensor_ctrl_t = ((ctrl) as *mut cam_sensor_ctrl_t);
            (req_msg).session_hdl = ((*(s_ctrl)).bridge_intf).session_hdl;
            (((req_msg).u).err_msg).device_hdl = ((*(s_ctrl)).bridge_intf).device_hdl;
            (((req_msg).u).err_msg).link_hdl = ((*(s_ctrl)).bridge_intf).link_hdl;
            (((req_msg).u).err_msg).error_type = error_type;
            (((req_msg).u).err_msg).request_id = (0 as u32);
            (((req_msg).u).err_msg).resource_size = (0 as u32);
            (((req_msg).u).err_msg).error_code = error_code;
        } else {
            if !(strnstr(((name) as *const u8), ((b"cam-actuator\0".as_ptr()) as *const u8), strlen(((b"cam-actuator\0".as_ptr()) as *const u8)))).is_null() {
                let mut a_ctrl: *mut cam_actuator_ctrl_t = ((ctrl) as *mut cam_actuator_ctrl_t);
                (req_msg).session_hdl = ((*(a_ctrl)).bridge_intf).session_hdl;
                (((req_msg).u).err_msg).device_hdl = ((*(a_ctrl)).bridge_intf).device_hdl;
                (((req_msg).u).err_msg).link_hdl = ((*(a_ctrl)).bridge_intf).link_hdl;
                (((req_msg).u).err_msg).error_type = error_type;
                (((req_msg).u).err_msg).request_id = (0 as u32);
                (((req_msg).u).err_msg).resource_size = (0 as u32);
                (((req_msg).u).err_msg).error_code = error_code;
            } else {
                if !(strnstr(((name) as *const u8), ((b"cam-eeprom\0".as_ptr()) as *const u8), strlen(((b"cam-eeprom\0".as_ptr()) as *const u8)))).is_null() {
                    let mut e_ctrl: *mut cam_eeprom_ctrl_t = ((ctrl) as *mut cam_eeprom_ctrl_t);
                    (req_msg).session_hdl = ((*(e_ctrl)).bridge_intf).session_hdl;
                    (((req_msg).u).err_msg).device_hdl = ((*(e_ctrl)).bridge_intf).device_hdl;
                    (((req_msg).u).err_msg).link_hdl = ((*(e_ctrl)).bridge_intf).link_hdl;
                    (((req_msg).u).err_msg).error_type = error_type;
                    (((req_msg).u).err_msg).request_id = (0 as u32);
                    (((req_msg).u).err_msg).resource_size = (0 as u32);
                    (((req_msg).u).err_msg).error_code = error_code;
                } else {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_hw_notify_v4l2_error_event\0".as_ptr()) as *const u8), (3087 as i32), ((b"Invalid device_name: %s\0".as_ptr()) as *const u8), name);
 };
                    rc = ((22 as i32)).wrapping_neg();
                }
            }
        }
        if (!((rc) != 0)) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_hw_notify_v4l2_error_event\0".as_ptr()) as *const u8), (3093 as i32), ((b"v4l2 error event [type: %u code: %u]\0".as_ptr()) as *const u8), (((req_msg).u).err_msg).error_type, (((req_msg).u).err_msg).error_code);
 };
            rc = cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), id, (((134217729 as i32)) as u32));
        }
    }
    return rc;
}

// source line 3103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_get_cci_ops(mut i2c_list: *mut i2c_settings_list) -> u32 {
    let mut error_code: u32 = (0 as u32);
    match (((*(i2c_list)).op_code) as i128) {
        0 | 1 | 2 => '__kf_sw_1: {
            {
                error_code = (((1 as i32)) as u32);
                break '__kf_sw_1;
            }
        },
        3 | 4 => '__kf_sw_1: {
            {
                error_code = (0 as u32);
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                error_code = (((2 as i32)) as u32);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_hw_get_cci_ops\0".as_ptr()) as *const u8), (3125 as i32), ((b"Failed to get cci op_code %d\0".as_ptr()) as *const u8), (*(i2c_list)).op_code);
 };
            break '__kf_sw_1;
        },
    }
    return error_code;
}

// source line 3132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_util_add_read_buf_to_list(mut read_buf_list: *mut list_head, mut read_buffer_handle: i32) -> i32 {
    let mut tmp_buf: *mut cam_sensor_read_buf_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_read_buf_list);
    tmp_buf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (3264 as u32), ((b"cam_sensor_util_add_read_buf_to_list\0".as_ptr()) as *const u8), (3137 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sensor_read_buf_list);
    if (!(!(tmp_buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(tmp_buf)).read_buf_handle = read_buffer_handle;
    list_add_tail((((&raw mut (*(tmp_buf)).list)) as *mut list_head), read_buf_list);
    return (0 as i32);
}

// source line 3147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_util_release_read_buf(mut read_buf_list: *mut list_head) {
    let mut buf_list: *mut cam_sensor_read_buf_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_read_buf_list);
    let mut buf_next: *mut cam_sensor_read_buf_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_read_buf_list);
    {
        { { let __v: *mut cam_sensor_read_buf_list = { {
}
((((((((*(read_buf_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sensor_read_buf_list) }; buf_list = __v; __v }; { let __v: *mut cam_sensor_read_buf_list = { {
}
(((((((((*(buf_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sensor_read_buf_list) }; buf_next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_sensor_read_buf_list = buf_next; buf_list = __v; __v }; { let __v: *mut cam_sensor_read_buf_list = { {
}
(((((((((*(buf_next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sensor_read_buf_list) }; buf_next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(buf_list)).list)) as *mut list_head)) as *const list_head), ((read_buf_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((*(buf_list)).read_buf_handle) != 0 {
                cam_mem_put_cpu_buf((*(buf_list)).read_buf_handle);
            }
            list_del((((&raw mut (*(buf_list)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((buf_list) as *const core::ffi::c_void)); } } else { { kvfree(((buf_list) as *const core::ffi::c_void)); } });
        }
    }
}

