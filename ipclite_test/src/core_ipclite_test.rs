// ===========================================================================
// LAYER 1: Module Core Logic — ipclite_test
// Source: qcom/opensource/synx-kernel/msm/synx/test/ipclite_test.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    #[unsafe(no_mangle)]
    pub static mut api_list_t: ipclite_api_list = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static default_partition_hdr: ipcmem_partition_header = unsafe { { let mut __init: ipcmem_partition_header = core::mem::zeroed();
__init.r#type = (0 as u32);
__init.desc_offset = (((1024 as i32)) as u32);
__init.desc_size = (((3072 as i32)) as u32);
__init.fifo0_offset = (((4096 as i32)) as u32);
__init.fifo0_size = (((8192 as i32)) as u32);
__init.fifo1_offset = (((12288 as i32)) as u32);
__init.fifo1_size = (((8192 as i32)) as u32);
__init.status = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static loopback_partition_hdr: ipcmem_partition_header = unsafe { { let mut __init: ipcmem_partition_header = core::mem::zeroed();
__init.r#type = (((1 as i32)) as u32);
__init.desc_offset = (((1024 as i32)) as u32);
__init.desc_size = (((3072 as i32)) as u32);
__init.fifo0_offset = (((4096 as i32)) as u32);
__init.fifo0_size = (((8192 as i32)) as u32);
__init.fifo1_offset = (((4096 as i32)) as u32);
__init.fifo1_size = (((8192 as i32)) as u32);
__init.status = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static global_partition_hdr: global_partition_header = unsafe { { let mut __init: global_partition_header = core::mem::zeroed();
__init.partition_type = (((255 as i32)) as u32);
__init.region_offset = (((4096 as i32)) as u32);
__init.region_size = (((126976 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut sysfs_dir: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    pub static mut threads_completed: i32 = 0 as i32;
    pub static mut cores_completed: i32 = 0 as i32;
    pub static mut pingsend_fail: u32 = 0 as u32;
    pub static mut corestatus: bool = false;
    #[unsafe(no_mangle)]
    pub static mut thread_wq: wait_queue_head = unsafe { { let mut __init: wait_queue_head = core::mem::zeroed();
__init.lock.rlock.raw_lock.val.counter = (0 as i32);
__init.head.next = (((&raw mut (thread_wq).head)) as *mut list_head);
__init.head.prev = (((&raw mut (thread_wq).head)) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut test_done: completion = unsafe { { let mut __init: completion = core::mem::zeroed();
__init.done = (0 as u32);
__init.wait.lock.raw_lock.val.counter = (0 as i32);
__init.wait.task_list.next = (((&raw mut ((test_done).wait).task_list)) as *mut list_head);
__init.wait.task_list.prev = (((&raw mut ((test_done).wait).task_list)) as *mut list_head);
__init } };
    pub static mut m_thread: ipclite_thread_data = unsafe { core::mem::zeroed() };
    pub static mut wakeup_check: ipclite_thread_data = unsafe { core::mem::zeroed() };
    pub static mut bg_pings: ipclite_thread_data = unsafe { core::mem::zeroed() };
    pub static mut th_arr: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    pub static mut global_memory: global_region_info = unsafe { core::mem::zeroed() };
    pub static mut ssr_client: i32 = 0 as i32;
    pub static mut test_params: ipclite_test_params = unsafe { core::mem::zeroed() };
    pub static mut core_name: [[u8; 13]; 9] = unsafe { { let mut __init: [[u8; 13]; 9] = core::mem::zeroed();
__init[0][0] = 73u8;
__init[0][1] = 80u8;
__init[0][2] = 67u8;
__init[0][3] = 77u8;
__init[0][4] = 69u8;
__init[0][5] = 77u8;
__init[0][6] = 95u8;
__init[0][7] = 65u8;
__init[0][8] = 80u8;
__init[0][9] = 80u8;
__init[0][10] = 83u8;
__init[1][0] = 73u8;
__init[1][1] = 80u8;
__init[1][2] = 67u8;
__init[1][3] = 77u8;
__init[1][4] = 69u8;
__init[1][5] = 77u8;
__init[1][6] = 95u8;
__init[1][7] = 77u8;
__init[1][8] = 79u8;
__init[1][9] = 68u8;
__init[1][10] = 69u8;
__init[1][11] = 77u8;
__init[2][0] = 73u8;
__init[2][1] = 80u8;
__init[2][2] = 67u8;
__init[2][3] = 77u8;
__init[2][4] = 69u8;
__init[2][5] = 77u8;
__init[2][6] = 95u8;
__init[2][7] = 76u8;
__init[2][8] = 80u8;
__init[2][9] = 65u8;
__init[2][10] = 83u8;
__init[2][11] = 83u8;
__init[3][0] = 73u8;
__init[3][1] = 80u8;
__init[3][2] = 67u8;
__init[3][3] = 77u8;
__init[3][4] = 69u8;
__init[3][5] = 77u8;
__init[3][6] = 95u8;
__init[3][7] = 83u8;
__init[3][8] = 76u8;
__init[3][9] = 80u8;
__init[3][10] = 73u8;
__init[4][0] = 73u8;
__init[4][1] = 80u8;
__init[4][2] = 67u8;
__init[4][3] = 77u8;
__init[4][4] = 69u8;
__init[4][5] = 77u8;
__init[4][6] = 95u8;
__init[4][7] = 71u8;
__init[4][8] = 80u8;
__init[4][9] = 85u8;
__init[5][0] = 73u8;
__init[5][1] = 80u8;
__init[5][2] = 67u8;
__init[5][3] = 77u8;
__init[5][4] = 69u8;
__init[5][5] = 77u8;
__init[5][6] = 95u8;
__init[5][7] = 67u8;
__init[5][8] = 68u8;
__init[5][9] = 83u8;
__init[5][10] = 80u8;
__init[6][0] = 73u8;
__init[6][1] = 80u8;
__init[6][2] = 67u8;
__init[6][3] = 77u8;
__init[6][4] = 69u8;
__init[6][5] = 77u8;
__init[6][6] = 95u8;
__init[6][7] = 67u8;
__init[6][8] = 86u8;
__init[6][9] = 80u8;
__init[7][0] = 73u8;
__init[7][1] = 80u8;
__init[7][2] = 67u8;
__init[7][3] = 77u8;
__init[7][4] = 69u8;
__init[7][5] = 77u8;
__init[7][6] = 95u8;
__init[7][7] = 67u8;
__init[7][8] = 65u8;
__init[7][9] = 77u8;
__init[8][0] = 73u8;
__init[8][1] = 80u8;
__init[8][2] = 67u8;
__init[8][3] = 77u8;
__init[8][4] = 69u8;
__init[8][5] = 77u8;
__init[8][6] = 95u8;
__init[8][7] = 86u8;
__init[8][8] = 80u8;
__init[8][9] = 85u8;
__init } };
    pub static mut test_name: [[u8; 14]; 6] = unsafe { { let mut __init: [[u8; 14]; 6] = core::mem::zeroed();
__init[0][0] = 80u8;
__init[0][1] = 73u8;
__init[0][2] = 78u8;
__init[0][3] = 71u8;
__init[1][0] = 78u8;
__init[1][1] = 69u8;
__init[1][2] = 71u8;
__init[1][3] = 65u8;
__init[1][4] = 84u8;
__init[1][5] = 73u8;
__init[1][6] = 86u8;
__init[1][7] = 69u8;
__init[2][0] = 71u8;
__init[2][1] = 76u8;
__init[2][2] = 79u8;
__init[2][3] = 66u8;
__init[2][4] = 65u8;
__init[2][5] = 76u8;
__init[2][6] = 95u8;
__init[2][7] = 65u8;
__init[2][8] = 84u8;
__init[2][9] = 79u8;
__init[2][10] = 77u8;
__init[2][11] = 73u8;
__init[2][12] = 67u8;
__init[3][0] = 68u8;
__init[3][1] = 69u8;
__init[3][2] = 66u8;
__init[3][3] = 85u8;
__init[3][4] = 71u8;
__init[4][0] = 83u8;
__init[4][1] = 83u8;
__init[4][2] = 82u8;
__init[5][0] = 72u8;
__init[5][1] = 87u8;
__init[5][2] = 95u8;
__init[5][3] = 77u8;
__init[5][4] = 85u8;
__init[5][5] = 84u8;
__init[5][6] = 69u8;
__init[5][7] = 88u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut ipclite_test_params: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"ipclite_test_params\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(ipclite_test_params_write);
__init } };
}
pub use __globals::api_list_t;
pub use __globals::default_partition_hdr;
pub use __globals::loopback_partition_hdr;
pub use __globals::global_partition_hdr;
pub use __globals::sysfs_dir;
use __globals::threads_completed;
use __globals::cores_completed;
use __globals::pingsend_fail;
use __globals::corestatus;
pub use __globals::thread_wq;
pub use __globals::test_done;
use __globals::m_thread;
use __globals::wakeup_check;
use __globals::bg_pings;
use __globals::th_arr;
use __globals::global_memory;
use __globals::ssr_client;
use __globals::test_params;
use __globals::core_name;
use __globals::test_name;
pub use __globals::ipclite_test_params;

core::arch::global_asm!(".globl init_module\n.set init_module, ipclite_test_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, ipclite_test_exit");

// source line 31
unsafe extern "C" fn init_test_params() {
    (test_params).wait = (((1 as i32)) as u32);
    (test_params).num_pings = (((1000 as i32)) as u32);
    (test_params).num_itr = (((1 as i32)) as u32);
    (test_params).selected_senders = (((1 as i32)) as u32);
    (test_params).selected_receivers = (((1 as i32)) as u32);
    (test_params).selected_test_case = (0 as u32);
    (test_params).num_thread = (((1 as i32)) as u32);
    (test_params).num_senders = (((1 as i32)) as u32);
    (test_params).num_receivers = (((1 as i32)) as u32);
}

// source line 52
unsafe extern "C" fn get_test_macro(mut test_info: u64, mut thread_count: u64, mut payload_info: u64, mut start_stop_info: u64, mut pass_fail_info: u64) -> u64 {
    let mut param_macro: u64 = (0 as u64);
    let mut parameter_info: u64 = (((1 as i32)) as u64);
    param_macro = (12249790986447749120 as u64);
    { let __old = param_macro; let __nv = (__old | (((((parameter_info) & ((255 as u64)))) << (((48 as i32)) as u32)))); param_macro = __nv; __nv };
    { let __old = param_macro; let __nv = (__old | (((((test_info) & ((255 as u64)))) << (((40 as i32)) as u32)))); param_macro = __nv; __nv };
    { let __old = param_macro; let __nv = (__old | (((((thread_count) & ((15 as u64)))) << (((36 as i32)) as u32)))); param_macro = __nv; __nv };
    { let __old = param_macro; let __nv = (__old | (((((payload_info) & ((1048575 as u64)))) << (((16 as i32)) as u32)))); param_macro = __nv; __nv };
    { let __old = param_macro; let __nv = (__old | (((((start_stop_info) & ((255 as u64)))) << (((8 as i32)) as u32)))); param_macro = __nv; __nv };
    { let __old = param_macro; let __nv = (__old | (((pass_fail_info) & ((255 as u64))))); param_macro = __nv; __nv };
    return param_macro;
}

// source line 76
unsafe extern "C" fn get_param_macro() -> u64 {
    let mut param_macro: u64 = (0 as u64);
    let mut parameter_info: u64 = (((2 as i32)) as u64);
    param_macro = (((((((test_params).wait) as u64)) & ((255 as u64)))) << (((56 as i32)) as u32));
    { let __old = param_macro; let __nv = (__old | (((((parameter_info) & ((255 as u64)))) << (((48 as i32)) as u32)))); param_macro = __nv; __nv };
    { let __old = param_macro; let __nv = (__old | ((((((((test_params).num_pings) as u64)) & ((1048575 as u64)))) << (((28 as i32)) as u32)))); param_macro = __nv; __nv };
    { let __old = param_macro; let __nv = (__old | ((((((((test_params).num_itr) as u64)) & ((4095 as u64)))) << (((16 as i32)) as u32)))); param_macro = __nv; __nv };
    { let __old = param_macro; let __nv = (__old | ((((((((test_params).selected_receivers) as u64)) & ((4095 as u64)))) << (((4 as i32)) as u32)))); param_macro = __nv; __nv };
    { let __old = param_macro; let __nv = (__old | ((((((test_params).num_thread) as u64)) & ((15 as u64))))); param_macro = __nv; __nv };
    return param_macro;
}

// source line 89
#[inline(always)]
unsafe extern "C" fn is_enabled_core(mut core_id: i32) -> bool {
    return ((if ((((((test_params).enabled_cores) as u64)) & ((((1 as u64)) << ((core_id) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 94
#[inline(always)]
unsafe extern "C" fn is_selected_receiver(mut core_id: i32) -> bool {
    return ((if ((((((test_params).selected_receivers) as u64)) & ((((1 as u64)) << ((core_id) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 99
#[inline(always)]
unsafe extern "C" fn is_selected_sender(mut core_id: i32) -> bool {
    return ((if ((((((test_params).selected_senders) as u64)) & ((((1 as u64)) << ((core_id) as u32))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 104
unsafe extern "C" fn ping_receive(mut data: *mut core::ffi::c_void, mut client_id: i32) {
    let mut pings: i32 = 0 as i32;
    let mut th_data: *mut ipclite_thread_data = ((data) as *mut ipclite_thread_data);
    (0 as i32);
    { let __lp = ((((((&raw mut (*(th_data)).pings_received)) as *mut i32)).wrapping_offset((client_id) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    pings = (*((((&raw mut (*(th_data)).pings_received)) as *mut i32)).wrapping_offset((client_id) as isize));
    if (((test_params).wait) == ((0 as u32))) {
        return;
    }
    if (((({ let __a: u32 = ((pings) as u32); let __b: u32 = (test_params).wait; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32)))) || (((pings) == ((*(th_data)).num_pings)))) {
        __wake_up((((&raw mut (*(th_data)).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 118
unsafe extern "C" fn check_pings() -> i32 {
    let mut fail: bool = ((0 as i32)) != 0;
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            if (!(is_selected_receiver(i))) {
                continue '__kf_loop_1;
            }
            {
                let mut id: i32 = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                    if !(((((id) as u32)) < ((test_params).num_thread))) { break '__kf_loop_2; }
                    if (((*((((&raw mut ((*(th_arr).wrapping_offset((id) as isize))).pings_received)) as *mut i32)).wrapping_offset((i) as isize))) != (((*(th_arr).wrapping_offset((id) as isize))).num_pings)) {
                        { {
}
_printk(((b"\x013%s:%s: fail: host :%d, thread :%d, send:%d, receive:%d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"check_pings\0".as_ptr()) as *const u8), i, id, (*((((&raw mut ((*(th_arr).wrapping_offset((id) as isize))).pings_sent)) as *mut i32)).wrapping_offset((i) as isize)), (*((((&raw mut ((*(th_arr).wrapping_offset((id) as isize))).pings_received)) as *mut i32)).wrapping_offset((i) as isize))) };
                        fail = ((1 as i32)) != 0;
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
    return (if (((fail) as i32)) != 0 { ((1 as i32)).wrapping_neg() } else { (0 as i32) });
}

// source line 137
unsafe extern "C" fn ping_sel_senders(mut msg: u64) {
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            if ((((i) == ((0 as i32)))) || ((!(is_selected_sender(i))))) {
                continue '__kf_loop_1;
            }
            ipclite_test_msg_send(i, msg);
        }
    }
}

// source line 146
unsafe extern "C" fn thread_init(mut th_data: *mut ipclite_thread_data, mut fptr: *mut core::ffi::c_void) -> i32 {
    (*(th_data)).run = ((0 as i32)) != 0;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(th_data)).wq)) as *mut wait_queue_head), ((b"&th_data->wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(th_data)).thread = { let mut __k: *mut task_struct = kthread_create_on_node(core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>>((fptr) as *const ()), ((th_data) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"test thread\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
    if __kforge_is_err((((*(th_data)).thread) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s:%s: Thread creation failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"thread_init\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 158
unsafe extern "C" fn ping_selected_receivers(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut ret: i32 = 0 as i32;
    let mut fail: bool = false;
    let mut macro_to_ping: u64 = 0 as u64;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut i: i32 = 0 as i32;
    let mut host: i32 = 0 as i32;
    let mut __ret__2: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __cond__6: bool = false;
    let mut __cond__7: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                ret = (0 as i32);
                fail = ((0 as i32)) != 0;
                macro_to_ping = get_test_macro((((test_params).selected_test_case) as u64), (((*(t_data)).t_id) as u64), (((10 as i32)) as u64), (0 as u64), (0 as u64));
                (*(t_data)).num_pings = (({ let __a: u32 = (test_params).num_pings; let __b: u32 = (test_params).num_thread; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                if (((*(t_data)).t_id) == ((0 as i32))) {
                    { let __lp = ((&raw mut (*(t_data)).num_pings)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((({ let __a: u32 = (test_params).num_pings; let __b: u32 = (test_params).num_thread; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32)); *__lp = __nv; __nv };
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((!(kthread_should_stop())))) {
                    __kforge_lbl = 9; continue '__kforge_sm;
                }
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if kthread_should_stop() {
                    __kforge_lbl = 9; continue '__kforge_sm;
                }
                (*(t_data)).run = ((0 as i32)) != 0;
                i = (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_1
            2 => {
                if (!(((i) < ((*(t_data)).num_pings)))) {
                    __kforge_lbl = 8; continue '__kforge_sm;
                }
                host = (0 as i32);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_2
            3 => {
                if (!(((host) < ((9 as i32))))) {
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (!(is_selected_receiver(host))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: retry_ping
            4 => {
                ret = ipclite_test_msg_send(host, macro_to_ping);
                if ((ret) == ((0 as i32))) {
                    { let __lp = ((((((&raw mut (*(t_data)).pings_sent)) as *mut i32)).wrapping_offset((host) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } else {
                    if ((ret) == (((11 as i32)).wrapping_neg())) {
                        msleep_interruptible((((50 as i32)) as u32));
                        __kforge_lbl = 4; continue '__kforge_sm;
                    } else {
                        fail = ((1 as i32)) != 0;
                        __kforge_lbl = 6; continue '__kforge_sm;
                    }
                }
                if (((test_params).wait) == ((0 as u32))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((({ let __a: u32 = ((((i).wrapping_add((1 as i32)))) as u32); let __b: u32 = (test_params).wait; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32)))) || (((((i).wrapping_add((1 as i32)))) == ((*(t_data)).num_pings)))) {
                    ret = (({ let mut __ret__2: i64 = ((msecs_to_jiffies((((((2000 as i32)) as u32)).wrapping_add((((test_params).wait).wrapping_mul((((500 as i32)) as u32))))))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((*((((&raw mut (*(t_data)).pings_sent)) as *mut i32)).wrapping_offset((host) as isize))) == ((*((((&raw mut (*(t_data)).pings_received)) as *mut i32)).wrapping_offset((host) as isize))));
if (((((__cond) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0)) {
    __ret__2 = { let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __cond__6: bool = false;
let mut __cond__7: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = ((msecs_to_jiffies((((((2000 as i32)) as u32)).wrapping_add((((test_params).wait).wrapping_mul((((500 as i32)) as u32))))))) as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int__5 = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__6: bool = (((*((((&raw mut (*(t_data)).pings_sent)) as *mut i32)).wrapping_offset((host) as isize))) == ((*((((&raw mut (*(t_data)).pings_received)) as *mut i32)).wrapping_offset((host) as isize))));
if (((((__cond__6) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__6) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__4 = schedule_timeout(__ret__4);
        if ({ let mut __cond__7: bool = (((*((((&raw mut (*(t_data)).pings_sent)) as *mut i32)).wrapping_offset((host) as isize))) == ((*((((&raw mut (*(t_data)).pings_received)) as *mut i32)).wrapping_offset((host) as isize))));
if (((((__cond__7) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__7) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 };
}
__ret__2 }) as i32);
                    if ((ret) < ((1 as i32))) {
                        { {
}
_printk(((b"\x013%s:%s: Timeout occurred\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ping_selected_receivers\0".as_ptr()) as *const u8)) };
                        fail = ((1 as i32)) != 0;
                        __kforge_lbl = 6; continue '__kforge_sm;
                    }
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_2
            5 => {
                { let __old = host; let __nv = (__old).wrapping_add(1); host = __nv; __nv };
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_fend_2
            6 => {
                if fail {
                    __kforge_lbl = 8; continue '__kforge_sm;
                }
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_1
            7 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_fend_1
            8 => {
                (0 as i32);
                ipclite_global_atomic_inc((((((&raw mut (threads_completed))) as *mut i32)) as *mut atomic_t));
                __wake_up((((&raw mut (thread_wq))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 9;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            9 => {
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 215
unsafe extern "C" fn negative_tests(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut ret: i32 = 0 as i32;
    let mut fail: bool = false;
    let mut r#macro: u64 = 0 as u64;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut host: i32 = 0 as i32;
    let mut __ret__2: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __cond__6: bool = false;
    let mut __cond__7: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                ret = (0 as i32);
                fail = ((0 as i32)) != 0;
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if is_selected_sender((0 as i32)) {
                    { {
}
_printk(((b"\x016%s:%s: Test 1: Sending messages to disabled cores\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"negative_tests\0".as_ptr()) as *const u8)) };
                    r#macro = get_test_macro((((2 as i32)) as u64), (0 as u64), (((10 as i32)) as u64), (0 as u64), (0 as u64));
                    {
                        host = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = host; let __nv = (__old).wrapping_add(1); host = __nv; __nv }; }
                            if !(((host) < ((9 as i32)))) { break '__kf_loop_1; }
                            if (!(is_selected_receiver(host))) {
                                continue '__kf_loop_1;
                            }
                            ret = ipclite_test_msg_send(host, r#macro);
                            if ((ret) == ((0 as i32))) {
                                { {
}
_printk(((b"\x013%s:%s: Disabled core %d test failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"negative_tests\0".as_ptr()) as *const u8), host) };
                                fail = ((1 as i32)) != 0;
                            }
                        }
                    }
                    { {
}
_printk(((b"\x016%s:%s: Test 2: Passing NULL to get_global_parition_info\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"negative_tests\0".as_ptr()) as *const u8)) };
                    ret = get_global_partition_info((core::ptr::null_mut::<core::ffi::c_void>() as *mut global_region_info));
                    if ((ret) == ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s:%s: Passing NULL test failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"negative_tests\0".as_ptr()) as *const u8)) };
                        fail = ((1 as i32)) != 0;
                    }
                    if (!(fail)) {
                        { {
}
_printk(((b"\x016%s:%s: Negative test - pass\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"negative_tests\0".as_ptr()) as *const u8)) };
                    }
                    { let __old = cores_completed; let __nv = (__old).wrapping_add(1); cores_completed = __nv; __nv };
                }
                ret = (({ let mut __ret__2: i64 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((((cores_completed) as u32)) == ((test_params).num_senders));
if (((((__cond) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0)) {
    __ret__2 = { let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __cond__6: bool = false;
let mut __cond__7: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int__5 = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__6: bool = ((((cores_completed) as u32)) == ((test_params).num_senders));
if (((((__cond__6) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__6) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__4 = schedule_timeout(__ret__4);
        if ({ let mut __cond__7: bool = ((((cores_completed) as u32)) == ((test_params).num_senders));
if (((((__cond__7) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__7) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 };
}
__ret__2 }) as i32);
                if ((ret) < ((1 as i32))) {
                    { {
}
_printk(((b"\x013%s:%s: Timeout - other cores not completed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"negative_tests\0".as_ptr()) as *const u8)) };
                } else {
                    { {
}
_printk(((b"\x016%s:%s: Test completed on all cores\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"negative_tests\0".as_ptr()) as *const u8)) };
                }
                complete((((&raw mut (test_done))) as *mut completion));
                return (if (((fail) as i32)) != 0 { ((1 as i32)).wrapping_neg() } else { (0 as i32) });
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 257
unsafe extern "C" fn hw_unlock_test(mut hw_mutex_byte: *mut core::ffi::c_void, mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = ((data_ptr) as *mut ipclite_thread_data);
    let mut ret: i32 = (0 as i32);
    let mut r#macro: u64 = 0 as u64;
    if (!(!(hw_mutex_byte).is_null())) {
        { {
}
_printk(((b"\x013%s:%s: Byte for hardware mutex testing is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_unlock_test\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016%s:%s: Testing HW Mutex Lock Acquire Functionality\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_unlock_test\0".as_ptr()) as *const u8)) };
    (*(((hw_mutex_byte) as *mut i32))) = ((1 as i32)).wrapping_neg();
    (0 as i32);
    (0 as i32);
    ret = ipclite_hw_mutex_acquire();
    if ((ret) != ((0 as i32))) {
        { {
}
_printk(((b"\x013%s:%s: Could not acquire hw mutex from APPS side\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_unlock_test\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    (*(((hw_mutex_byte) as *mut i32))) = (0 as i32);
    (0 as i32);
    r#macro = get_test_macro((((6 as i32)) as u64), (0 as u64), (((1 as i32)) as u64), (((2 as i32)) as u64), (0 as u64));
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            if ((((i) == ((0 as i32)))) || ((!(is_selected_receiver(i))))) {
                continue '__kf_loop_1;
            }
            (*(t_data)).run = ((0 as i32)) != 0;
            (0 as i32);
            ipclite_test_msg_send(i, r#macro);
            { let mut __ms: u64 = (((100 as i32)) as u64);
'__kf_loop_102: while ({ let __old = __ms; let __nv = (__old).wrapping_sub(1); __ms = __nv; __old }) != 0 {
    udelay((((1000 as i32)) as u64));
}
 };
            if (((((*(t_data)).run) as i32)) == ((0 as i32))) {
                (0 as i32);
            }
            if (((*(((hw_mutex_byte) as *mut i32)))) != ((0 as i32))) {
                { {
}
_printk(((b"\x013%s:%s: hw_mutex acquired by %s core\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_unlock_test\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((i) as isize))) as *mut u8)) };
                return ((1 as i32)).wrapping_neg();
            }
        }
    }
    ret = ipclite_hw_mutex_release();
    if ((ret) != ((0 as i32))) {
        { {
}
_printk(((b"\x013%s:%s: Could not release mutex lock successfully\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_unlock_test\0".as_ptr()) as *const u8)) };
    }
    return ret;
}

// source line 308
unsafe extern "C" fn hw_mutex_test(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut ret: i32 = 0 as i32;
    let mut r#macro: u64 = 0 as u64;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __ret__2: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __cond__6: bool = false;
    let mut __cond__7: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                ret = (0 as i32);
                r#macro = get_test_macro((((6 as i32)) as u64), (0 as u64), (0 as u64), (((2 as i32)) as u64), (0 as u64));
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if is_selected_sender((0 as i32)) {
                    ret = hw_unlock_test((global_memory).virt_base, data_ptr);
                    if ((ret) != ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s:%s: HW Unlock test failed.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_mutex_test\0".as_ptr()) as *const u8)) };
                    }
                } else {
                    (*(t_data)).run = ((0 as i32)) != 0;
                    ping_sel_senders(r#macro);
                }
                ret = (({ let mut __ret__2: i64 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (*(t_data)).run;
if (((((__cond) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0)) {
    __ret__2 = { let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __cond__6: bool = false;
let mut __cond__7: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int__5 = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__6: bool = (*(t_data)).run;
if (((((__cond__6) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__6) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__4 = schedule_timeout(__ret__4);
        if ({ let mut __cond__7: bool = (*(t_data)).run;
if (((((__cond__7) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__7) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 };
}
__ret__2 }) as i32);
                if ((ret) < ((1 as i32))) {
                    { {
}
_printk(((b"\x013%s:%s: Timeout - other core not completed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_mutex_test\0".as_ptr()) as *const u8)) };
                } else {
                    { {
}
_printk(((b"\x016%s:%s: Test completed on all cores\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_mutex_test\0".as_ptr()) as *const u8)) };
                }
                complete((((&raw mut (test_done))) as *mut completion));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 336
unsafe extern "C" fn send_bg_pings(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut ret: i32 = 0 as i32;
    let mut failed_hosts: [i32; 9] = core::mem::zeroed::<[i32; 9]>();
    let mut r#macro: u64 = 0 as u64;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut host: i32 = 0 as i32;
    let mut __ret__2: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __cond__6: bool = false;
    let mut __cond__7: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                failed_hosts = { let mut __init: [i32; 9] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
                r#macro = get_test_macro((((5 as i32)) as u64), (0 as u64), (((10 as i32)) as u64), (0 as u64), (0 as u64));
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                '__kf_loop_1: while (!(kthread_should_stop())) {
                    (*(t_data)).run = ((0 as i32)) != 0;
                    {
                        host = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = host; let __nv = (__old).wrapping_add(1); host = __nv; __nv }; }
                            if !(((host) < ((9 as i32)))) { break '__kf_loop_2; }
                            if ((((((host) == ((0 as i32)))) || ((!(is_selected_receiver(host)))))) || (((*((((&raw mut (failed_hosts))) as *mut i32)).wrapping_offset((host) as isize))) != 0)) {
                                continue '__kf_loop_2;
                            }
                            ret = ipclite_test_msg_send(host, r#macro);
                            if ((ret) != ((0 as i32))) {
                                { {
}
_printk(((b"\x013%s:%s: Unable to ping core %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"send_bg_pings\0".as_ptr()) as *const u8), host) };
                                (*((((&raw mut (failed_hosts))) as *mut i32)).wrapping_offset((host) as isize)) = (1 as i32);
                                continue '__kf_loop_2;
                            }
                            ret = (({ let mut __ret__2: i64 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (*(t_data)).run;
if (((((__cond) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0)) {
    __ret__2 = { let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __cond__6: bool = false;
let mut __cond__7: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_203: loop {
        __int__5 = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__6: bool = (*(t_data)).run;
if (((((__cond__6) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__6) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__4 = schedule_timeout(__ret__4);
        if ({ let mut __cond__7: bool = (*(t_data)).run;
if (((((__cond__7) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__7) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 };
}
__ret__2 }) as i32);
                            if kthread_should_stop() {
                                break '__kf_loop_2;
                            }
                            if ((ret) < ((1 as i32))) {
                                { {
}
_printk(((b"\x013%s:%s: Timeout - waiting for %d core\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"send_bg_pings\0".as_ptr()) as *const u8), host) };
                            }
                        }
                    }
                }
                (0 as i32);
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 370
unsafe extern "C" fn ssr_wakeup_check(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut count: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut r#macro: u64 = 0 as u64;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __ret__2: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __cond__6: bool = false;
    let mut __cond__7: bool = false;
    let mut __ret__8: i64 = 0 as i64;
    let mut __cond__9: bool = false;
    let mut __wq_entry__10: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__11: i64 = 0 as i64;
    let mut __int__12: i64 = 0 as i64;
    let mut __cond__13: bool = false;
    let mut __cond__14: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                count = (0 as i32);
                ret = (0 as i32);
                r#macro = get_test_macro((((5 as i32)) as u64), (0 as u64), (((2 as i32)) as u64), (((2 as i32)) as u64), (0 as u64));
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                (*(t_data)).run = ((0 as i32)) != 0;
                msleep_interruptible((((30000 as i32)) as u32));
                '__kf_loop_1: while ((count) < ((10 as i32))) {
                    (0 as i32);
                    ipclite_test_msg_send(ssr_client, r#macro);
                    ret = (({ let mut __ret__2: i64 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (*(t_data)).run;
if (((((__cond) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0)) {
    __ret__2 = { let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __cond__6: bool = false;
let mut __cond__7: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int__5 = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__6: bool = (*(t_data)).run;
if (((((__cond__6) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__6) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__4 = schedule_timeout(__ret__4);
        if ({ let mut __cond__7: bool = (*(t_data)).run;
if (((((__cond__7) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__7) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 };
}
__ret__2 }) as i32);
                    if ((ret) > ((0 as i32))) {
                        break '__kf_loop_1;
                    }
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __nv };
                }
                kthread_stop((bg_pings).thread);
                if ((count) == ((10 as i32))) {
                    { {
}
_printk(((b"\x016%s:%s: FW Core wakeup failed.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ssr_wakeup_check\0".as_ptr()) as *const u8)) };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                (*(t_data)).run = ((0 as i32)) != 0;
                { {
}
_printk(((b"\x016%s:%s: FW Core wakeup completed successfully.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ssr_wakeup_check\0".as_ptr()) as *const u8)) };
                (0 as i32);
                r#macro = get_param_macro();
                ipclite_test_msg_send(ssr_client, r#macro);
                r#macro = get_test_macro((((1 as i32)) as u64), (0 as u64), (0 as u64), (((2 as i32)) as u64), (0 as u64));
                ipclite_test_msg_send(ssr_client, r#macro);
                { let mut __ret__8: i64 = ((msecs_to_jiffies((((((1000 as i32)) as u32)).wrapping_add({ let __a: u32 = (test_params).num_pings; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) as i64);
{
    {
    }
}
if (!(({ let mut __cond__9: bool = (*(t_data)).run;
if (((((__cond__9) as i32)) != 0) && ((!((__ret__8) != 0)))) {
    __ret__8 = (((1 as i32)) as i64);
}
(((((((__cond__9) as i32)) != 0) || ((!((__ret__8) != 0))))) as i32) }) != 0)) {
    __ret__8 = { let mut __wq_entry__10: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__11: i64 = 0 as i64;
let mut __int__12: i64 = 0 as i64;
let mut __cond__13: bool = false;
let mut __cond__14: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__11 = ((msecs_to_jiffies((((((1000 as i32)) as u32)).wrapping_add({ let __a: u32 = (test_params).num_pings; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) as i64);
init_wait_entry((((&raw mut (__wq_entry__10))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int__12 = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__10))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__13: bool = (*(t_data)).run;
if (((((__cond__13) as i32)) != 0) && ((!((__ret__11) != 0)))) {
    __ret__11 = (((1 as i32)) as i64);
}
(((((((__cond__13) as i32)) != 0) || ((!((__ret__11) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__12) != 0)) {
            __ret__11 = __int__12;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__11 = schedule_timeout(__ret__11);
        if ({ let mut __cond__14: bool = (*(t_data)).run;
if (((((__cond__14) as i32)) != 0) && ((!((__ret__11) != 0)))) {
    __ret__11 = (((1 as i32)) as i64);
}
(((((((__cond__14) as i32)) != 0) || ((!((__ret__11) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__10))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__11 };
}
__ret__8 };
                if (!((*(t_data)).run)) {
                    { {
}
_printk(((b"\x016%s:%s: SSR ping test failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ssr_wakeup_check\0".as_ptr()) as *const u8)) };
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                (m_thread).run = ((1 as i32)) != 0;
                __wake_up((((&raw mut (m_thread).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 411
unsafe extern "C" fn ssr_test(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut r#macro: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __ret__2: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __cond__6: bool = false;
    let mut __cond__7: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                r#macro = (0 as u64);
                ret = (0 as i32);
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                (*(t_data)).run = ((0 as i32)) != 0;
                ret = thread_init((((&raw mut (wakeup_check))) as *mut ipclite_thread_data), ((ssr_wakeup_check as *const ()) as *mut core::ffi::c_void));
                if ((ret) != ((0 as i32))) {
                    return ((22 as i32)).wrapping_neg();
                }
                ret = thread_init((((&raw mut (bg_pings))) as *mut ipclite_thread_data), ((send_bg_pings as *const ()) as *mut core::ffi::c_void));
                if ((ret) != ((0 as i32))) {
                    kthread_stop((wakeup_check).thread);
                    return ((22 as i32)).wrapping_neg();
                }
                memset((((((&raw mut (m_thread).pings_received)) as *mut i32)) as *mut core::ffi::c_void), (0 as i32), (36u64));
                r#macro = get_test_macro((((5 as i32)) as u64), (0 as u64), (((1 as i32)) as u64), (((2 as i32)) as u64), (0 as u64));
                ipclite_test_msg_send(ssr_client, r#macro);
                ret = (({ let mut __ret__2: i64 = ((msecs_to_jiffies((((((45000 as i32)) as u32)).wrapping_add({ let __a: u32 = (test_params).num_pings; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (*(t_data)).run;
if (((((__cond) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0)) {
    __ret__2 = { let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __cond__6: bool = false;
let mut __cond__7: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = ((msecs_to_jiffies((((((45000 as i32)) as u32)).wrapping_add({ let __a: u32 = (test_params).num_pings; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int__5 = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__6: bool = (*(t_data)).run;
if (((((__cond__6) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__6) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__4 = schedule_timeout(__ret__4);
        if ({ let mut __cond__7: bool = (*(t_data)).run;
if (((((__cond__7) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__7) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 };
}
__ret__2 }) as i32);
                if ((ret) < ((1 as i32))) {
                    { {
}
_printk(((b"\x013%s:%s: Timeout - SSR\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ssr_test\0".as_ptr()) as *const u8)) };
                }
                complete((((&raw mut (test_done))) as *mut completion));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 439
unsafe extern "C" fn inc_byte(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut addr: *mut atomic_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut i: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                addr = (((global_memory).virt_base) as *mut atomic_t);
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if kthread_should_stop() {
                    return (0 as i32);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                        if !(((((i) as u32)) < ((test_params).num_itr))) { break '__kf_loop_1; }
                        ipclite_global_atomic_inc(addr);
                    }
                }
                { let __old = threads_completed; let __nv = (__old).wrapping_add(1); threads_completed = __nv; __old };
                __wake_up((((&raw mut (thread_wq))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 454
unsafe extern "C" fn dec_byte(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut addr: *mut atomic_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut i: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                addr = (((global_memory).virt_base) as *mut atomic_t);
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if kthread_should_stop() {
                    return (0 as i32);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                        if !(((((i) as u32)) < ((test_params).num_itr))) { break '__kf_loop_1; }
                        ipclite_global_atomic_dec(addr);
                    }
                }
                { let __old = threads_completed; let __nv = (__old).wrapping_add(1); threads_completed = __nv; __old };
                __wake_up((((&raw mut (thread_wq))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 469
unsafe extern "C" fn global_atomics_test(mut test_number: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut threads_started: i32 = 0 as i32;
    let mut total_increment: i32 = 0 as i32;
    let mut r#macro: u64 = 0 as u64;
    let mut fail: bool = false;
    let mut ga_t1: ipclite_thread_data = core::mem::zeroed::<ipclite_thread_data>();
    let mut ga_t2: ipclite_thread_data = core::mem::zeroed::<ipclite_thread_data>();
    let mut thread_1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut thread_2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut gmem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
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
                total_increment = (0 as i32);
                fail = ((0 as i32)) != 0;
                gmem = (global_memory).virt_base;
                if (!(!(gmem).is_null())) {
                    { {
}
_printk(((b"\x013%s:%s: Error: gmem not initialized.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8)) };
                    return ((14 as i32)).wrapping_neg();
                }
                (0 as i32);
                threads_completed = (0 as i32);
                threads_started = (0 as i32);
                if is_selected_sender((0 as i32)) {
                    match ((test_number) as i128) {
                        1 => '__kf_sw_1: {
                            thread_1 = ((inc_byte as *const ()) as *mut core::ffi::c_void);
                            thread_2 = ((inc_byte as *const ()) as *mut core::ffi::c_void);
                            break '__kf_sw_1;
                        },
                        2 => '__kf_sw_1: {
                            thread_1 = ((dec_byte as *const ()) as *mut core::ffi::c_void);
                            thread_2 = ((dec_byte as *const ()) as *mut core::ffi::c_void);
                            break '__kf_sw_1;
                        },
                        3 => '__kf_sw_1: {
                            thread_1 = ((inc_byte as *const ()) as *mut core::ffi::c_void);
                            thread_2 = ((dec_byte as *const ()) as *mut core::ffi::c_void);
                            break '__kf_sw_1;
                        },
                        _ => '__kf_sw_1: {
                            { {
}
_printk(((b"\x013%s:%s: Wrong input provided\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8)) };
                            return ((22 as i32)).wrapping_neg();
                        },
                    }
                    ret = thread_init((((&raw mut (ga_t1))) as *mut ipclite_thread_data), thread_1);
                    if ((ret) != ((0 as i32))) {
                        return ((22 as i32)).wrapping_neg();
                    }
                    ret = thread_init((((&raw mut (ga_t2))) as *mut ipclite_thread_data), thread_2);
                    if ((ret) != ((0 as i32))) {
                        kthread_stop((ga_t1).thread);
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                r#macro = get_test_macro((((3 as i32)) as u64), (0 as u64), ((test_number) as u64), (((2 as i32)) as u64), (0 as u64));
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                        if !(((i) < ((9 as i32)))) { break '__kf_loop_2; }
                        if ((((i) == ((0 as i32)))) || ((!(is_selected_sender(i))))) {
                            continue '__kf_loop_2;
                        }
                        ret = ipclite_test_msg_send(i, r#macro);
                        if ((ret) == ((0 as i32))) {
                            { let __old = threads_started; let __nv = __old.wrapping_add((2 as i32)); threads_started = __nv; __nv };
                        } else {
                            { {
}
_printk(((b"\x013%s:%s: failed to start test in %s core\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((i) as isize))) as *mut u8)) };
                        }
                    }
                }
                if is_selected_sender((0 as i32)) {
                    (ga_t1).run = ((1 as i32)) != 0;
                    __wake_up((((&raw mut (ga_t1).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    (ga_t2).run = ((1 as i32)) != 0;
                    __wake_up((((&raw mut (ga_t2).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    { let __old = threads_started; let __nv = __old.wrapping_add((2 as i32)); threads_started = __nv; __nv };
                }
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((threads_completed) == (threads_started));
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
__ret__1 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_203: loop {
        __int = prepare_to_wait_event((((&raw mut (thread_wq))) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = ((threads_completed) == (threads_started));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = ((threads_completed) == (threads_started));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (thread_wq))) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                if ((ret) < ((1 as i32))) {
                    { {
}
_printk(((b"\x013%s:%s: Timeout - not all threads completed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8)) };
                    return ((1 as i32)).wrapping_neg();
                }
                (0 as i32);
                total_increment = (((((((((2 as i32)) as u32)).wrapping_mul((test_params).num_senders))).wrapping_mul((test_params).num_itr))) as i32);
                match ((test_number) as i128) {
                    1 => '__kf_sw_3: {
                        if (((*(((gmem) as *mut i32)))) == (total_increment)) {
                            { {
}
_printk(((b"\x016%s:%s: Increment Successful.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x013%s:%s: Increment Failed.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8)) };
                            fail = ((1 as i32)) != 0;
                        }
                        break '__kf_sw_3;
                    },
                    2 => '__kf_sw_3: {
                        if (((*(((gmem) as *mut i32)))) == ((0 as i32))) {
                            { {
}
_printk(((b"\x016%s:%s: Decrement Successful\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x013%s:%s: Decrement Failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8)) };
                            fail = ((1 as i32)) != 0;
                        }
                        break '__kf_sw_3;
                    },
                    3 => '__kf_sw_3: {
                        if (((*(((gmem) as *mut i32)))) == ((0 as i32))) {
                            { {
}
_printk(((b"\x016%s:%s: Increment and Decrement Successful\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x013%s:%s: Increment and Decrement Failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test\0".as_ptr()) as *const u8)) };
                            fail = ((1 as i32)) != 0;
                        }
                        break '__kf_sw_3;
                    },
                    _ => {}
                }
                return (if (((fail) as i32)) != 0 { ((1 as i32)).wrapping_neg() } else { (0 as i32) });
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 577
#[inline(always)]
unsafe extern "C" fn bitops_count_trailing_one(mut x: u32) -> u32 {
    let mut mask: u32 = (0 as u32);
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((32 as u64)))) { break '__kf_loop_1; }
            mask = (((((1 as i32)) << ((i) as u32))) as u32);
            if (!((((x) & (mask))) != 0)) {
                return ((i) as u32);
            }
        }
    }
    return (((32 as u64)) as u32);
}

// source line 596
unsafe extern "C" fn bitops_util_find_first_zero(mut bmap_addr: *mut u32, mut size: u32) -> u32 {
    let mut res: u32 = (0 as u32);
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u64)).wrapping_mul((32 as u64)))) < (((size) as u64)))) { break '__kf_loop_1; }
            if (((*(bmap_addr).wrapping_offset((i) as isize))) != ((!((0 as u32))))) {
                res = ((((((((i) as u64)).wrapping_mul((32 as u64)))).wrapping_add(((bitops_count_trailing_one((*(bmap_addr).wrapping_offset((i) as isize)))) as u64)))) as u32);
                return (if ((res) < (size)) { res } else { size });
            }
        }
    }
    return size;
}

// source line 610
unsafe extern "C" fn alloc_index(mut bitmap_base: *mut i32) -> i32 {
    let mut prev: u32 = (0 as u32);
    let mut index: u32 = (0 as u32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            index = bitops_util_find_first_zero(((bitmap_base) as *mut u32), (((4096 as i32)) as u32));
            if ((index) > ((((4096 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s:%s: No Memory Error. Exiting\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"alloc_index\0".as_ptr()) as *const u8)) };
                break '__kf_loop_1;
            }
            prev = ipclite_global_test_and_set_bit({ let __a: u32 = index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, (((bitmap_base).wrapping_offset(({ let __a: u32 = index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut atomic_t));
            if ((((((prev) as u64)) & ((((1 as u64)) << (({ let __a: u32 = index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32))))) == ((0 as u64))) {
                break '__kf_loop_1;
            }
        }
        if !(((1 as i32)) != 0) { break '__kf_loop_1; }
    }
    return ((index) as i32);
}

// source line 629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn clear_index(mut bitmap_base: *mut i32, mut index: u32) {
    let mut addr_idx: u32 = { let __a: u32 = index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    let mut ii: u32 = { let __a: u32 = index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    if ((bitmap_base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        { {
}
_printk(((b"\x013%s:%s: Invalid pointer passed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"clear_index\0".as_ptr()) as *const u8)) };
        return;
    }
    ipclite_global_test_and_clear_bit(ii, (((bitmap_base).wrapping_offset((addr_idx) as isize)) as *mut atomic_t));
}

// source line 640
unsafe extern "C" fn global_atomics_test_set_clear() -> i32 {
    let mut index: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut threads_started: i32 = 0 as i32;
    let mut hosts_created: i32 = 0 as i32;
    let mut fail: bool = false;
    let mut handle_ptr: *mut handle_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut handle_t);
    let mut r#macro: u64 = 0 as u64;
    let mut handle_data: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut itr: i32 = 0 as i32;
    let mut host: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut i__1: i32 = 0 as i32;
    let mut i__2: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__3: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__4: bool = false;
    let mut __cond__5: bool = false;
    let mut host__6: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                index = (0 as i32);
                ret = (0 as i32);
                fail = ((0 as i32)) != 0;
                handle_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((512 as i32)) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((512 as i32)) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
                if (!(!(handle_data).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                r#macro = get_test_macro((((3 as i32)) as u64), (0 as u64), (((4 as i32)) as u64), (((3 as i32)) as u64), (0 as u64));
                {
                    hosts_created = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hosts_created; let __nv = (__old).wrapping_add(1); hosts_created = __nv; __nv }; }
                        if !(((hosts_created) < ((9 as i32)))) { break '__kf_loop_1; }
                        if ((((hosts_created) == ((0 as i32)))) || ((!(is_selected_sender(hosts_created))))) {
                            continue '__kf_loop_1;
                        }
                        ret = ipclite_test_msg_send(hosts_created, r#macro);
                        if ((ret) != ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s:%s: failed to start test in core %s\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test_set_clear\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((hosts_created) as isize))) as *mut u8)) };
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                }
                handle_ptr = (((global_memory).virt_base) as *mut handle_t);
                { {
}
_printk(((b"\x016%s:%s: Starting global atomics Test 4.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test_set_clear\0".as_ptr()) as *const u8)) };
                (0 as i32);
                (0 as i32);
                (0 as i32);
                r#macro = get_test_macro((((3 as i32)) as u64), (0 as u64), (((4 as i32)) as u64), (((2 as i32)) as u64), (0 as u64));
                {
                    itr = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = itr; let __nv = (__old).wrapping_add(1); itr = __nv; __old }; }
                        if !(((((itr) as u32)) < ((test_params).num_itr))) { break '__kf_loop_2; }
                        threads_started = (0 as i32);
                        threads_completed = (0 as i32);
                        {
                            host = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = host; let __nv = (__old).wrapping_add(1); host = __nv; __nv }; }
                                if !(((host) < ((9 as i32)))) { break '__kf_loop_3; }
                                if ((((host) == ((0 as i32)))) || ((!(is_selected_sender(host))))) {
                                    continue '__kf_loop_3;
                                }
                                ret = ipclite_test_msg_send(host, r#macro);
                                if ((ret) == ((0 as i32))) {
                                    { let __old = threads_started; let __nv = (__old).wrapping_add(1); threads_started = __nv; __old };
                                }
                            }
                        }
                        if is_selected_sender((0 as i32)) {
                            { let __old = threads_started; let __nv = (__old).wrapping_add(1); threads_started = __nv; __old };
                            {
                                i = (0 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                                    if !(((i) < ((512 as i32)))) { break '__kf_loop_4; }
                                    index = alloc_index(((handle_ptr) as *mut i32));
                                    (*(handle_data).wrapping_offset((i) as isize)) = index;
                                    (*((((&raw mut (*(handle_ptr)).handle_data)) as *mut i32)).wrapping_offset((index) as isize)) = (0 as i32);
                                }
                            }
                            {
                                i__1 = (0 as i32);
                                let mut __kf_first_5: bool = true;
                                '__kf_loop_5: loop {
                                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i__1; let __nv = (__old).wrapping_add(1); i__1 = __nv; __nv }; }
                                    if !(((i__1) < ((512 as i32)))) { break '__kf_loop_5; }
                                    index = (*(handle_data).wrapping_offset((i__1) as isize));
                                    if (((*((((&raw mut (*(handle_ptr)).handle_data)) as *mut i32)).wrapping_offset((index) as isize))) != ((0 as i32))) {
                                        { {
}
_printk(((b"\x013%s:%s: Handle data has been overwritten.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test_set_clear\0".as_ptr()) as *const u8)) };
                                        { {
}
_printk(((b"\x013%s:%s: This is a bug : Core : %d Index : %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test_set_clear\0".as_ptr()) as *const u8), (*((((&raw mut (*(handle_ptr)).handle_data)) as *mut i32)).wrapping_offset((index) as isize)), index) };
                                        fail = ((1 as i32)) != 0;
                                    }
                                }
                            }
                            {
                                i__2 = (0 as i32);
                                let mut __kf_first_6: bool = true;
                                '__kf_loop_6: loop {
                                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i__2; let __nv = (__old).wrapping_add(1); i__2 = __nv; __nv }; }
                                    if !(((i__2) < ((512 as i32)))) { break '__kf_loop_6; }
                                    index = (*(handle_data).wrapping_offset((i__2) as isize));
                                    clear_index(((handle_ptr) as *mut i32), ((index) as u32));
                                }
                            }
                            if fail {
                                { {
}
_printk(((b"\x013%s:%s: %d iteration failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test_set_clear\0".as_ptr()) as *const u8), itr) };
                            } else {
                                { let __old = threads_completed; let __nv = (__old).wrapping_add(1); threads_completed = __nv; __old };
                            }
                        }
                        ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((threads_completed) == (threads_started));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__3: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__4: bool = false;
let mut __cond__5: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__3 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_207: loop {
        __int = prepare_to_wait_event((((&raw mut (thread_wq))) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__4: bool = ((threads_completed) == (threads_started));
if (((((__cond__4) as i32)) != 0) && ((!((__ret__3) != 0)))) {
    __ret__3 = (((1 as i32)) as i64);
}
(((((((__cond__4) as i32)) != 0) || ((!((__ret__3) != 0))))) as i32) }) != 0 {
            break '__kf_loop_207;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__3 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__3 = schedule_timeout(__ret__3);
        if ({ let mut __cond__5: bool = ((threads_completed) == (threads_started));
if (((((__cond__5) as i32)) != 0) && ((!((__ret__3) != 0)))) {
    __ret__3 = (((1 as i32)) as i64);
}
(((((((__cond__5) as i32)) != 0) || ((!((__ret__3) != 0))))) as i32) }) != 0 {
            break '__kf_loop_207;
        }
    }
}
finish_wait((((&raw mut (thread_wq))) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__3 };
}
__ret }) as i32);
                        if ((ret) < ((1 as i32))) {
                            { {
}
_printk(((b"\x013%s:%s: Timeout - not all cores completed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test_set_clear\0".as_ptr()) as *const u8)) };
                            break '__kf_loop_2;
                        }
                    }
                }
                if (((((is_selected_sender((0 as i32))) as i32)) != 0) && ((!(fail)))) {
                    { {
}
_printk(((b"\x016%s:%s: APPS - Global Atomics Set and Clear test passed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test_set_clear\0".as_ptr()) as *const u8)) };
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                r#macro = get_test_macro((((3 as i32)) as u64), (0 as u64), (((4 as i32)) as u64), (((4 as i32)) as u64), (0 as u64));
                {
                    host__6 = (0 as i32);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = host__6; let __nv = (__old).wrapping_add(1); host__6 = __nv; __nv }; }
                        if !(((host__6) < (hosts_created))) { break '__kf_loop_7; }
                        if ((((host__6) == ((0 as i32)))) || ((!(is_selected_sender(host__6))))) {
                            continue '__kf_loop_7;
                        }
                        ipclite_test_msg_send(host__6, r#macro);
                    }
                }
                kfree(((handle_data) as *const core::ffi::c_void));
                return (if (((fail) as i32)) != 0 { ((1 as i32)).wrapping_neg() } else { (0 as i32) });
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 727
unsafe extern "C" fn global_atomics_test_wrapper(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                result = (0 as i32);
                ret = (0 as i32);
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                (*((((global_memory).virt_base) as *mut i32))) = (0 as i32);
                result = global_atomics_test((1 as i32));
                msleep_interruptible((((10 as i32)) as u32));
                { let __old = result; let __nv = (__old | (global_atomics_test((2 as i32)))); result = __nv; __nv };
                msleep_interruptible((((10 as i32)) as u32));
                { let __old = result; let __nv = (__old | (global_atomics_test((3 as i32)))); result = __nv; __nv };
                msleep_interruptible((((10 as i32)) as u32));
                { let __old = result; let __nv = (__old | (global_atomics_test_set_clear())); result = __nv; __nv };
                if ((result) != ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s:%s: Global Atomics test failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test_wrapper\0".as_ptr()) as *const u8)) };
                    ret = ((1 as i32)).wrapping_neg();
                } else {
                    { {
}
_printk(((b"\x016%s:%s: Global Atomics test passed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"global_atomics_test_wrapper\0".as_ptr()) as *const u8)) };
                    ret = (0 as i32);
                }
                complete((((&raw mut (test_done))) as *mut completion));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 752
unsafe extern "C" fn ping_test() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                threads_completed = (0 as i32);
                {
                    id = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __nv }; }
                        if !(((((id) as u32)) < ((test_params).num_thread))) { break '__kf_loop_1; }
                        memset((((((&raw mut ((*(th_arr).wrapping_offset((id) as isize))).pings_sent)) as *mut i32)) as *mut core::ffi::c_void), (0 as i32), (36u64));
                        memset((((((&raw mut ((*(th_arr).wrapping_offset((id) as isize))).pings_received)) as *mut i32)) as *mut core::ffi::c_void), (0 as i32), (36u64));
                        ((*(th_arr).wrapping_offset((id) as isize))).run = ((1 as i32)) != 0;
                        __wake_up((((&raw mut ((*(th_arr).wrapping_offset((id) as isize))).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    }
                }
                ret = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(((((threads_completed) as u32)) == ((test_params).num_thread)))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (thread_wq))) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ((((threads_completed) as u32)) == ((test_params).num_thread)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if ((((threads_completed) as u32)) == ((test_params).num_thread)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (thread_wq))) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s:%s: Timeout - All threads not completed, completed %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ping_test\0".as_ptr()) as *const u8), threads_completed) };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                (0 as i32);
                (0 as i32);
                if (!(((test_params).wait) != 0)) {
                    msleep_interruptible((((((2000 as i32)) as u32)).wrapping_mul((test_params).num_receivers)));
                }
                ret = check_pings();
                if ((ret) == ((0 as i32))) {
                    { {
}
_printk(((b"\x016%s:%s: Ping test passed on IPCMEM_APPS\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ping_test\0".as_ptr()) as *const u8)) };
                } else {
                    { {
}
_printk(((b"\x013%s:%s: PING_SEND failed :%d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ping_test\0".as_ptr()) as *const u8), pingsend_fail) };
                    { {
}
_printk(((b"\x013%s:%s: Ping test failed on IPCMEM_APPS\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ping_test\0".as_ptr()) as *const u8)) };
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: stop
            1 => {
                { let __old = cores_completed; let __nv = (__old).wrapping_add(1); cores_completed = __nv; __nv };
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 787
unsafe extern "C" fn wrapper_ping_test(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut param_macro: u64 = 0 as u64;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut i: i32 = 0 as i32;
    let mut __ret__2: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __cond__6: bool = false;
    let mut __cond__7: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if is_selected_sender((0 as i32)) {
                    {
                        id = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __nv }; }
                            if !(((((id) as u32)) < ((test_params).num_thread))) { break '__kf_loop_1; }
                            ((*(th_arr).wrapping_offset((id) as isize))).t_id = id;
                            ret = thread_init(((((th_arr).wrapping_offset((id) as isize))) as *mut ipclite_thread_data), ((ping_selected_receivers as *const ()) as *mut core::ffi::c_void));
                            if ((ret) != ((0 as i32))) {
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                        }
                    }
                }
                param_macro = get_test_macro((((1 as i32)) as u64), (0 as u64), (0 as u64), (((2 as i32)) as u64), (0 as u64));
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                        if !(((((i) as u32)) < ((test_params).num_itr))) { break '__kf_loop_2; }
                        cores_completed = (0 as i32);
                        pingsend_fail = (0 as u32);
                        ping_sel_senders(param_macro);
                        if is_selected_sender((0 as i32)) {
                            ping_test();
                        }
                        ret = (({ let mut __ret__2: i64 = ((msecs_to_jiffies((((((((1000 as i32)) as u32)).wrapping_add({ let __a: u32 = (test_params).num_pings; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((test_params).num_senders).wrapping_add((((!(((test_params).wait) != 0))) as u32))))))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((((cores_completed) as u32)) == ((test_params).num_senders));
if (((((__cond) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0)) {
    __ret__2 = { let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __cond__6: bool = false;
let mut __cond__7: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = ((msecs_to_jiffies((((((((1000 as i32)) as u32)).wrapping_add({ let __a: u32 = (test_params).num_pings; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((test_params).num_senders).wrapping_add((((!(((test_params).wait) != 0))) as u32))))))) as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_203: loop {
        __int__5 = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__6: bool = ((((cores_completed) as u32)) == ((test_params).num_senders));
if (((((__cond__6) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__6) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__4 = schedule_timeout(__ret__4);
        if ({ let mut __cond__7: bool = ((((cores_completed) as u32)) == ((test_params).num_senders));
if (((((__cond__7) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__7) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 };
}
__ret__2 }) as i32);
                        if ((ret) < ((1 as i32))) {
                            { {
}
_printk(((b"\x013%s:%s: Timeout - Iteration %d of ping test failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"wrapper_ping_test\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32)))) };
                            break '__kf_loop_2;
                        }
                        { {
}
_printk(((b"\x016%s:%s: Iteration %d of ping test passed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"wrapper_ping_test\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32)))) };
                        if (((test_params).num_itr) > ((((1 as i32)) as u32))) {
                            msleep_interruptible((((500 as i32)) as u32));
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                if is_selected_sender((0 as i32)) {
                    '__kf_loop_3: while (({ let __old = id; let __nv = (__old).wrapping_sub(1); id = __nv; __old }) > ((0 as i32))) {
                        kthread_stop(((*(th_arr).wrapping_offset((id) as isize))).thread);
                    }
                }
                complete((((&raw mut (test_done))) as *mut completion));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 834
unsafe extern "C" fn debug_tests(mut data_ptr: *mut core::ffi::c_void) -> i32 {
    let mut t_data: *mut ipclite_thread_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    let mut r#macro: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut disabled_core: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __ret__2: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __cond__6: bool = false;
    let mut __cond__7: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                t_data = ((data_ptr) as *mut ipclite_thread_data);
                disabled_core = ((__ffs((((!((test_params).enabled_cores))) as u64))) as i32);
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((*(t_data)).run)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (*(t_data)).run {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if is_selected_sender((0 as i32)) {
                    r#macro = get_test_macro((((4 as i32)) as u64), (0 as u64), (((10 as i32)) as u64), (0 as u64), (0 as u64));
                    if ((disabled_core) == ((9 as i32))) {
                        { {
}
_printk(((b"\x013%s:%s: All cores are enabled. No Disabled cores\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"debug_tests\0".as_ptr()) as *const u8)) };
                    }
                    if ((disabled_core) < ((9 as i32))) {
                        ret = ipclite_test_msg_send(disabled_core, r#macro);
                        if ((ret) == ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s:%s: Debug test failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"debug_tests\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s:%s: Debug test passed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"debug_tests\0".as_ptr()) as *const u8)) };
                        }
                    }
                    { let __old = cores_completed; let __nv = (__old).wrapping_add(1); cores_completed = __nv; __nv };
                }
                ret = (({ let mut __ret__2: i64 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((((cores_completed) as u32)) == ((test_params).num_senders));
if (((((__cond) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0)) {
    __ret__2 = { let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __cond__6: bool = false;
let mut __cond__7: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int__5 = prepare_to_wait_event((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__6: bool = ((((cores_completed) as u32)) == ((test_params).num_senders));
if (((((__cond__6) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__6) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__4 = schedule_timeout(__ret__4);
        if ({ let mut __cond__7: bool = ((((cores_completed) as u32)) == ((test_params).num_senders));
if (((((__cond__7) as i32)) != 0) && ((!((__ret__4) != 0)))) {
    __ret__4 = (((1 as i32)) as i64);
}
(((((((__cond__7) as i32)) != 0) || ((!((__ret__4) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(t_data)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 };
}
__ret__2 }) as i32);
                if ((ret) < ((1 as i32))) {
                    { {
}
_printk(((b"\x013%s:%s: Timeout - other cores not completed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"debug_tests\0".as_ptr()) as *const u8)) };
                } else {
                    { {
}
_printk(((b"\x016%s:%s: Test completed on all cores\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"debug_tests\0".as_ptr()) as *const u8)) };
                }
                complete((((&raw mut (test_done))) as *mut completion));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 868
unsafe extern "C" fn ipclite_test_set_receivers() {
    if (((((test_params).selected_receivers) as u64)) > ((511 as u64))) {
        { {
}
_printk(((b"\x013%s:%s: Invalid value given to selected_receivers\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_receivers\0".as_ptr()) as *const u8)) };
        (test_params).selected_receivers = (((1 as i32)) as u32);
    }
    (test_params).num_receivers = ((hweight_long((((test_params).selected_receivers) as u64))) as u32);
    { {
}
_printk(((b"\x016%s:%s: selected_receivers set to %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_receivers\0".as_ptr()) as *const u8), (test_params).selected_receivers) };
}

// source line 881
unsafe extern "C" fn ipclite_test_set_senders() {
    if (((((test_params).selected_senders) as u64)) > ((511 as u64))) {
        { {
}
_printk(((b"\x013%s:%s: Invalid value given to selected_senders\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_senders\0".as_ptr()) as *const u8)) };
        (test_params).selected_senders = (((1 as i32)) as u32);
    }
    (test_params).num_senders = ((hweight_long((((test_params).selected_senders) as u64))) as u32);
    { {
}
_printk(((b"\x016%s:%s: selected_senders set to %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_senders\0".as_ptr()) as *const u8), (test_params).selected_senders) };
}

// source line 892
unsafe extern "C" fn main_thread_create(mut fptr: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = thread_init((((&raw mut (m_thread))) as *mut ipclite_thread_data), fptr);
    if ((ret) != ((0 as i32))) {
        return ret;
    }
    (m_thread).run = ((1 as i32)) != 0;
    __wake_up((((&raw mut (m_thread).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 904
unsafe extern "C" fn ipclite_test_set_test() {
    let mut ret: i32 = (0 as i32);
    let mut receiver: i32 = 0 as i32;
    let mut r#macro: u64 = 0 as u64;
    if (((test_params).selected_test_case) > ((((8 as i32)) as u32))) {
        { {
}
_printk(((b"\x013%s:%s: Error: Invalid value given to test_case\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
        return;
    }
    { {
}
_printk(((b"\x016%s:%s: selected_test_case set to %s\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8), (((((((&raw mut (test_name))) as *mut [u8; 14])).wrapping_offset(((((test_params).selected_test_case).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut u8)) };
    r#macro = get_test_macro((((test_params).selected_test_case) as u64), (0 as u64), (0 as u64), (((2 as i32)) as u64), (0 as u64));
    match (((test_params).selected_test_case) as i128) {
        1 => '__kf_sw_1: {
            th_arr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((test_params).num_thread) as u64), (120u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((test_params).num_thread) as u64), (120u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipclite_thread_data);
            if (!(!(th_arr).is_null())) {
                return;
            }
            ret = main_thread_create(((wrapper_ping_test as *const ()) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cores_completed = (0 as i32);
            receiver = (({ let __v = ((((test_params).selected_receivers) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)));
            if is_enabled_core(receiver) {
                { {
}
_printk(((b"\x013%s:%s: Error: selected receiver can't be a enabled core\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
                return;
            }
            ping_sel_senders(r#macro);
            ret = main_thread_create(((negative_tests as *const ()) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = main_thread_create(((global_atomics_test_wrapper as *const ()) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            cores_completed = (0 as i32);
            ping_sel_senders(r#macro);
            ret = main_thread_create(((debug_tests as *const ()) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (((test_params).num_senders) != ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s:%s: Error: SSR Testing requires only 1 core to be selected\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
                return;
            }
            if ((((test_params).selected_senders) & ((test_params).selected_receivers))) != 0 {
                { {
}
_printk(((b"\x013%s:%s: Error: SSR Testing can't be done within the same core\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
                return;
            }
            if (!(is_selected_receiver((0 as i32)))) {
                { {
}
_printk(((b"\x013%s:%s: Error: SSR Testing need apps to be one of the receiver\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
                return;
            }
            ssr_client = (({ let __v = ((((test_params).selected_senders) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)));
            if ((((ssr_client) == ((0 as i32)))) || ((!(is_enabled_core(ssr_client))))) {
                { {
}
_printk(((b"\x013%s:%s: Error: Invalid core selected for SSR Testing\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
                return;
            }
            { {
}
_printk(((b"\x016%s:%s: Starting SSR test for core %s\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((ssr_client) as isize))) as *mut u8)) };
            ret = main_thread_create(((ssr_test as *const ()) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (((test_params).num_senders) != ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s:%s: Error: HW Mutex Testing requires only 1 core to be selected\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
                return;
            }
            if ((((test_params).selected_senders) & ((test_params).selected_receivers))) != 0 {
                { {
}
_printk(((b"\x013%s:%s: Error: HW Mutex Testing can't be done within the same core\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
                return;
            }
            ret = main_thread_create(((hw_mutex_test as *const ()) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s:%s: Error: Wrong input provided\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
            return;
        },
    }
    if ((ret) == ((0 as i32))) {
        wait_for_completion((((&raw mut (test_done))) as *mut completion));
    }
    if (((test_params).selected_test_case) == ((((1 as i32)) as u32))) {
        kfree(((th_arr) as *const core::ffi::c_void));
        th_arr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_thread_data);
    }
    { {
}
_printk(((b"\x016%s:%s: Test completed successfully\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_set_test\0".as_ptr()) as *const u8)) };
}

// source line 990
unsafe extern "C" fn parse_param(mut temp_buf: *mut *mut u8, mut addr: *mut i32) -> i32 {
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    token = strsep(temp_buf, ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        { {
}
_printk(((b"\x013%s:%s: Token value is NULL in parse param\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"parse_param\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = kstrtoint(((token) as *const u8), (0 as u32), addr);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s:%s: Parameter value not read correctly\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"parse_param\0".as_ptr()) as *const u8)) };
        return ret;
    }
    return (0 as i32);
}

// source line 1008
unsafe extern "C" fn basic_ping_test() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut fail: bool = false;
    let mut r#macro: u64 = 0 as u64;
    let mut core: i32 = 0 as i32;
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
                fail = ((0 as i32)) != 0;
                r#macro = get_test_macro((((1 as i32)) as u64), (0 as u64), (((12 as i32)) as u64), (0 as u64), (0 as u64));
                {
                    core = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = core; let __nv = (__old).wrapping_add(1); core = __nv; __nv }; }
                        if !(((core) < ((9 as i32)))) { break '__kf_loop_1; }
                        if ((((core) == ((0 as i32)))) || ((!(is_enabled_core(core))))) {
                            continue '__kf_loop_1;
                        }
                        corestatus = ((0 as i32)) != 0;
                        ipclite_test_msg_send(core, r#macro);
                        ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((250 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = corestatus;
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
__ret__1 = ((msecs_to_jiffies((((250 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (thread_wq))) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = corestatus;
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = corestatus;
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (thread_wq))) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                        if ((ret) < ((1 as i32))) {
                            { {
}
_printk(((b"\x013%s:%s: Timeout - core %d not alive\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"basic_ping_test\0".as_ptr()) as *const u8), core) };
                            fail = ((1 as i32)) != 0;
                        }
                    }
                }
                if fail {
                    return ((1 as i32)).wrapping_neg();
                }
                return (2 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1031
unsafe extern "C" fn ipclite_test_params_write(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut temp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut temp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut common_cores: i32 = 0 as i32;
    let mut param_macro: u64 = 0 as u64;
    '__lbl_exit: {
        temp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((strlen(buf)).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((strlen(buf)).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        temp_ptr = temp_buf;
        if (!(!(temp_buf).is_null())) {
            { {
}
_printk(((b"\x013%s:%s: Error: Memory not allocated\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        ret = ((sized_strscpy(temp_buf, buf, ((strlen(buf)).wrapping_add((((1 as i32)) as u64))))) as i32);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s:%s: Error: User input is too large\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
            break '__lbl_exit;
        }
        init_test_params();
        ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).selected_test_case)) as *mut u32)) as *mut i32));
        if ((ret) != ((0 as i32))) {
            break '__lbl_exit;
        }
        match (((test_params).selected_test_case) as i128) {
            1 => '__kf_sw_1: {
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).selected_senders)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ipclite_test_set_senders();
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).selected_receivers)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ipclite_test_set_receivers();
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).num_pings)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).wait)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).num_itr)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).num_thread)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                if (((test_params).num_pings) > ((((200000 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013%s:%s: Invalid value given to pings\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
                    (test_params).num_pings = (((1 as i32)) as u32);
                }
                if (((test_params).num_thread) > ((((5 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013%s:%s: Invalid value given to num_thread\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
                    (test_params).num_thread = (((1 as i32)) as u32);
                } else {
                    if (((test_params).num_thread) > ((test_params).num_pings)) {
                        { {
}
_printk(((b"\x013%s:%s: Invalid num_thread for given number of pings\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
                        (test_params).num_thread = (test_params).num_pings;
                    }
                }
                common_cores = (((((test_params).selected_senders) & ((test_params).selected_receivers))) as i32);
                common_cores = (((if (common_cores) != 0 { hweight_long(((common_cores) as u64)) } else { (((1 as i32)) as u64) })) as i32);
                if (((((((test_params).wait).wrapping_mul((test_params).num_thread))).wrapping_mul(((common_cores) as u32)))) > ((((1000 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013%s:%s: Overall wait value is more then queue size. Setting max.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
                    (test_params).wait = { let __a: u32 = (((1000 as i32)) as u32); let __b: u32 = (((test_params).num_thread).wrapping_mul(((common_cores) as u32))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                } else {
                    if (((test_params).wait) > ((test_params).num_pings)) {
                        { {
}
_printk(((b"\x013%s:%s: Invalid value given to wait\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
                        (test_params).wait = (((1 as i32)) as u32);
                    }
                }
                if (((test_params).num_itr) > ((((4000 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013%s:%s: Invalid value given to itr\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
                    (test_params).num_itr = (((1 as i32)) as u32);
                }
                { {
}
_printk(((b"\x016%s:%s: num_pings set to %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8), (test_params).num_pings) };
                { {
}
_printk(((b"\x016%s:%s: num_itr set to %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8), (test_params).num_itr) };
                { {
}
_printk(((b"\x016%s:%s: wait set to %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8), (test_params).wait) };
                { {
}
_printk(((b"\x016%s:%s: num_thread set to %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8), (test_params).num_thread) };
                break '__kf_sw_1;
            },
            2 | 6 => '__kf_sw_1: {
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).selected_senders)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ipclite_test_set_senders();
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).selected_receivers)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ipclite_test_set_receivers();
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).selected_senders)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ipclite_test_set_senders();
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).num_itr)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                if (((test_params).num_itr) > ((((4000 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013%s:%s: Invalid value given to itr\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
                    (test_params).num_itr = (((1 as i32)) as u32);
                }
                { {
}
_printk(((b"\x016%s:%s: num_itr set to %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8), (test_params).num_itr) };
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).selected_senders)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ipclite_test_set_senders();
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).selected_senders)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ipclite_test_set_senders();
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).selected_receivers)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                ipclite_test_set_receivers();
                ret = parse_param((((&raw mut (temp_buf))) as *mut *mut u8), (((((&raw mut (test_params).num_pings)) as *mut u32)) as *mut i32));
                if ((ret) != ((0 as i32))) {
                    break '__kf_sw_1;
                }
                if (((test_params).num_pings) > ((((20000 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013%s:%s: Invalid value given to pings\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
                    (test_params).num_pings = (((1 as i32)) as u32);
                }
                { {
}
_printk(((b"\x016%s:%s: num_pings set to %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8), (test_params).num_pings) };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013%s:%s: Error: Wrong input provided\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_params_write\0".as_ptr()) as *const u8)) };
                break '__lbl_exit;
            },
        }
        if ((ret) != ((0 as i32))) {
            break '__lbl_exit;
        }
        (test_params).enabled_cores = (test_params).selected_senders;
        if (((test_params).selected_test_case) != ((((2 as i32)) as u32))) {
            { let __lp = ((&raw mut (test_params).enabled_cores)) as *mut u32; let __old = *__lp; let __nv = (__old | ((test_params).selected_receivers)); *__lp = __nv; __nv };
        }
        ret = basic_ping_test();
        if ((ret) != ((2 as i32))) {
            break '__lbl_exit;
        }
        param_macro = get_param_macro();
        ping_sel_senders(param_macro);
        ipclite_test_set_test();
    } // label: exit
    kfree(((temp_ptr) as *const core::ffi::c_void));
    return ((count) as i64);
    0 as i64
}

// source line 1178
unsafe extern "C" fn ping_callback(mut test_info: i32, mut t_id: i32, mut payload_info: i32, mut start_stop_info: i32, mut pass_fail_info: i32, mut client_id: i32) {
    let mut reply_macro: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    if ((payload_info) == ((10 as i32))) {
        reply_macro = get_test_macro(((test_info) as u64), ((t_id) as u64), (((11 as i32)) as u64), (0 as u64), (0 as u64));
        ret = ipclite_test_msg_send(client_id, reply_macro);
        if ((ret) == (((11 as i32)).wrapping_neg())) {
            { let __old = pingsend_fail; let __nv = (__old).wrapping_add(1); pingsend_fail = __nv; __nv };
        }
        return;
    }
    if ((payload_info) == ((11 as i32))) {
        if ((test_info) == ((1 as i32))) {
            ping_receive(((((((th_arr).wrapping_offset((t_id) as isize))) as *mut ipclite_thread_data)) as *mut core::ffi::c_void), client_id);
        }
        return;
    }
    if ((pass_fail_info) == ((2 as i32))) {
        { {
}
_printk(((b"\x016%s:%s: Test passed on core %s\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ping_callback\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((client_id) as isize))) as *mut u8)) };
    } else {
        if ((pass_fail_info) == ((1 as i32))) {
            { {
}
_printk(((b"\x013%s:%s: Test failed on core %s\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ping_callback\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((client_id) as isize))) as *mut u8)) };
        }
    }
    if ((start_stop_info) == ((1 as i32))) {
        if (((test_params).selected_test_case) == ((((5 as i32)) as u32))) {
            (wakeup_check).run = ((1 as i32)) != 0;
            __wake_up((((&raw mut (wakeup_check).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            return;
        }
        { let __old = cores_completed; let __nv = (__old).wrapping_add(1); cores_completed = __nv; __nv };
        if ((((cores_completed) as u32)) == ((test_params).num_senders)) {
            __wake_up((((&raw mut (m_thread).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        return;
    }
    if ((payload_info) == ((12 as i32))) {
        corestatus = ((1 as i32)) != 0;
        __wake_up((((&raw mut (thread_wq))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 1218
unsafe extern "C" fn hw_mutex_callback(mut test_info: i32, mut start_stop_info: i32, mut pass_fail_info: i32, mut client_id: i32) {
    let mut reply_macro: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    if ((start_stop_info) == ((2 as i32))) {
        ret = ipclite_hw_mutex_release();
        if ((ret) == ((0 as i32))) {
            (*((((global_memory).virt_base) as *mut i32))) = (0 as i32);
        }
        reply_macro = get_test_macro(((test_info) as u64), (0 as u64), (((1 as i32)) as u64), (((1 as i32)) as u64), (0 as u64));
        ipclite_test_msg_send(client_id, reply_macro);
    }
    if ((pass_fail_info) == ((2 as i32))) {
        { {
}
_printk(((b"\x016%s:%s: HW Unlock Test passed on core %s\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_mutex_callback\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((client_id) as isize))) as *mut u8)) };
    } else {
        if ((pass_fail_info) == ((1 as i32))) {
            { {
}
_printk(((b"\x013%s:%s: HW Unlock Test failed on core %s\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"hw_mutex_callback\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((client_id) as isize))) as *mut u8)) };
        }
    }
    if ((start_stop_info) == ((1 as i32))) {
        (m_thread).run = ((1 as i32)) != 0;
        if (!(is_selected_sender((0 as i32)))) {
            __wake_up((((&raw mut (m_thread).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
}

// source line 1245
unsafe extern "C" fn ssr_callback(mut payload_info: i32, mut start_stop_info: i32, mut client_id: i32) {
    if ((payload_info) == ((10 as i32))) {
        { let __lp = ((((((&raw mut (m_thread).pings_received)) as *mut i32)).wrapping_offset((client_id) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((((*((((&raw mut (m_thread).pings_received)) as *mut i32)).wrapping_offset((client_id) as isize))) as u32)) == ((test_params).num_pings)) {
            { {
}
_printk(((b"\x016%s:%s: Waking up ssr_wakeup_check_thread.\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ssr_callback\0".as_ptr()) as *const u8)) };
            { {
}
_printk(((b"\x016%s:%s: Signaling other cores to make sure there is no other crash\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ssr_callback\0".as_ptr()) as *const u8)) };
            (wakeup_check).run = ((1 as i32)) != 0;
            __wake_up((((&raw mut (wakeup_check).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            (bg_pings).run = ((1 as i32)) != 0;
            __wake_up((((&raw mut (bg_pings).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        return;
    }
    if ((payload_info) == ((2 as i32))) {
        if ((start_stop_info) == ((1 as i32))) {
            (wakeup_check).run = ((1 as i32)) != 0;
            { {
}
_printk(((b"\x016%s:%s: %s wakeup completed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ssr_callback\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((client_id) as isize))) as *mut u8)) };
            __wake_up((((&raw mut (wakeup_check).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        return;
    }
    if ((payload_info) == ((11 as i32))) {
        (bg_pings).run = ((1 as i32)) != 0;
        __wake_up((((&raw mut (bg_pings).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 1274
unsafe extern "C" fn atomic_callback(mut payload_info: i32, mut pass_fail_info: i32, mut client_id: i32) {
    if ((payload_info) == ((4 as i32))) {
        if ((pass_fail_info) == ((2 as i32))) {
            { let __old = threads_completed; let __nv = (__old).wrapping_add(1); threads_completed = __nv; __old };
            if ((((threads_completed) as u32)) == ((test_params).num_senders)) {
                __wake_up((((&raw mut (thread_wq))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        } else {
            { {
}
_printk(((b"\x013%s:%s: %s Global Atomics test failed\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"atomic_callback\0".as_ptr()) as *const u8), (((((((&raw mut (core_name))) as *mut [u8; 13])).wrapping_offset((client_id) as isize))) as *mut u8)) };
        }
    } else {
        { let __old = threads_completed; let __nv = __old.wrapping_add((2 as i32)); threads_completed = __nv; __nv };
        __wake_up((((&raw mut (thread_wq))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 1290
unsafe extern "C" fn ipclite_test_callback_fn(mut client_id: u32, mut msg: i64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut header: u64 = 0 as u64;
    let mut test_info: u64 = 0 as u64;
    let mut t_id: u64 = 0 as u64;
    let mut payload_info: u64 = 0 as u64;
    let mut start_stop_info: u64 = 0 as u64;
    let mut pass_fail_info: u64 = 0 as u64;
    header = ((((((msg) as u64)) & ((18374686479671623680 as u64)))) >> (((56 as i32)) as u32));
    test_info = ((((((msg) as u64)) & ((280375465082880 as u64)))) >> (((40 as i32)) as u32));
    t_id = ((((((msg) as u64)) & ((1030792151040 as u64)))) >> (((36 as i32)) as u32));
    payload_info = ((((((msg) as u64)) & ((68719411200 as u64)))) >> (((16 as i32)) as u32));
    start_stop_info = ((((((msg) as u64)) & ((65280 as u64)))) >> (((8 as i32)) as u32));
    pass_fail_info = ((((msg) as u64)) & ((255 as u64)));
    if ((header) != ((((170 as i32)) as u64))) {
        { {
}
_printk(((b"\x013%s:%s: Corrupted message - client_id:%d, msg:%llx\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_callback_fn\0".as_ptr()) as *const u8), client_id, msg) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    match ((test_info) as i128) {
        1 | 2 | 4 => '__kf_sw_1: {
            ping_callback(((test_info) as i32), ((t_id) as i32), ((payload_info) as i32), ((start_stop_info) as i32), ((pass_fail_info) as i32), ((client_id) as i32));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            hw_mutex_callback(((test_info) as i32), ((start_stop_info) as i32), ((pass_fail_info) as i32), ((client_id) as i32));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ssr_callback(((payload_info) as i32), ((start_stop_info) as i32), ((client_id) as i32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            atomic_callback(((payload_info) as i32), ((pass_fail_info) as i32), ((client_id) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x016%s:%s: Wrong input given\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_callback_fn\0".as_ptr()) as *const u8)) };
        },
    }
    return (0 as i32);
}

// source line 1338
unsafe extern "C" fn ipclite_test_sysfs_node_setup() -> i32 {
    let mut ret: i32 = (0 as i32);
    sysfs_dir = kobject_create_and_add(((b"ipclite_test\0".as_ptr()) as *const u8), kernel_kobj);
    if ((sysfs_dir) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject))) {
        { {
}
_printk(((b"\x013%s:%s: Cannot create sysfs directory\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_sysfs_node_setup\0".as_ptr()) as *const u8)) };
        return ((2 as i32)).wrapping_neg();
    }
    ret = sysfs_create_file(sysfs_dir, (((((&raw mut (ipclite_test_params).attr)) as *mut attribute)) as *const attribute));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s:%s: Cannot create sysfs file for ipclite test module. Error - %d\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_sysfs_node_setup\0".as_ptr()) as *const u8), ret) };
        return ((2 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1357
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn ipclite_test_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_bail: {
        ret = (0 as i32);
        ret = get_global_partition_info((((&raw mut (global_memory))) as *mut global_region_info));
        if ((ret) != ((0 as i32))) {
            { {
}
_printk(((b"\x013%s:%s: Unable to load global partition information\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_init\0".as_ptr()) as *const u8)) };
            break '__lbl_bail;
        }
        ret = ipclite_register_test_client(Some(ipclite_test_callback_fn), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if ((ret) != ((0 as i32))) {
            { {
}
_printk(((b"\x013%s:%s: Could not register client\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_init\0".as_ptr()) as *const u8)) };
            break '__lbl_bail;
        }
        ret = ipclite_test_sysfs_node_setup();
        if ((ret) != ((0 as i32))) {
            { {
}
_printk(((b"\x013%s:%s: Failed to create sysfs interface\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_init\0".as_ptr()) as *const u8)) };
            break '__lbl_bail;
        }
    } // label: bail
    return ret;
    0 as i32
}

// source line 1383
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn ipclite_test_exit() {
    { {
}
_printk(((b"\x016%s:%s: Removing IPCLite Test Module\n\0".as_ptr()) as *const u8), ((b"ipclite_test\0".as_ptr()) as *mut u8), ((b"ipclite_test_exit\0".as_ptr()) as *const u8)) };
    sysfs_remove_file(sysfs_dir, (((((&raw mut (ipclite_test_params).attr)) as *mut attribute)) as *const attribute));
    kobject_put(sysfs_dir);
}

