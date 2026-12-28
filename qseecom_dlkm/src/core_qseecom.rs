// ===========================================================================
// LAYER 1: Module Core Logic — qseecom
// Source: qcom/opensource/securemsm-kernel/qseecom/qseecom.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut qsee_bw_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut app_access_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut clk_access_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut listener_access_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut unload_app_pending_list_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut qseecom: qseecom_control = unsafe { core::mem::zeroed() };
    pub static mut key_id_array: [qseecom_key_id_usage_desc; 5] = unsafe { { let mut __init: [qseecom_key_id_usage_desc; 5] = core::mem::zeroed();
__init[0].desc[0] = 85u8;
__init[0].desc[1] = 110u8;
__init[0].desc[2] = 100u8;
__init[0].desc[3] = 101u8;
__init[0].desc[4] = 102u8;
__init[0].desc[5] = 105u8;
__init[0].desc[6] = 110u8;
__init[0].desc[7] = 101u8;
__init[0].desc[8] = 100u8;
__init[0].desc[9] = 32u8;
__init[0].desc[10] = 85u8;
__init[0].desc[11] = 115u8;
__init[0].desc[12] = 97u8;
__init[0].desc[13] = 103u8;
__init[0].desc[14] = 101u8;
__init[0].desc[15] = 32u8;
__init[0].desc[16] = 73u8;
__init[0].desc[17] = 110u8;
__init[0].desc[18] = 100u8;
__init[0].desc[19] = 101u8;
__init[0].desc[20] = 120u8;
__init[1].desc[0] = 70u8;
__init[1].desc[1] = 117u8;
__init[1].desc[2] = 108u8;
__init[1].desc[3] = 108u8;
__init[1].desc[4] = 32u8;
__init[1].desc[5] = 68u8;
__init[1].desc[6] = 105u8;
__init[1].desc[7] = 115u8;
__init[1].desc[8] = 107u8;
__init[1].desc[9] = 32u8;
__init[1].desc[10] = 69u8;
__init[1].desc[11] = 110u8;
__init[1].desc[12] = 99u8;
__init[1].desc[13] = 114u8;
__init[1].desc[14] = 121u8;
__init[1].desc[15] = 112u8;
__init[1].desc[16] = 116u8;
__init[1].desc[17] = 105u8;
__init[1].desc[18] = 111u8;
__init[1].desc[19] = 110u8;
__init[2].desc[0] = 80u8;
__init[2].desc[1] = 101u8;
__init[2].desc[2] = 114u8;
__init[2].desc[3] = 32u8;
__init[2].desc[4] = 70u8;
__init[2].desc[5] = 105u8;
__init[2].desc[6] = 108u8;
__init[2].desc[7] = 101u8;
__init[2].desc[8] = 32u8;
__init[2].desc[9] = 69u8;
__init[2].desc[10] = 110u8;
__init[2].desc[11] = 99u8;
__init[2].desc[12] = 114u8;
__init[2].desc[13] = 121u8;
__init[2].desc[14] = 112u8;
__init[2].desc[15] = 116u8;
__init[2].desc[16] = 105u8;
__init[2].desc[17] = 111u8;
__init[2].desc[18] = 110u8;
__init[3].desc[0] = 85u8;
__init[3].desc[1] = 70u8;
__init[3].desc[2] = 83u8;
__init[3].desc[3] = 32u8;
__init[3].desc[4] = 73u8;
__init[3].desc[5] = 67u8;
__init[3].desc[6] = 69u8;
__init[3].desc[7] = 32u8;
__init[3].desc[8] = 70u8;
__init[3].desc[9] = 117u8;
__init[3].desc[10] = 108u8;
__init[3].desc[11] = 108u8;
__init[3].desc[12] = 32u8;
__init[3].desc[13] = 68u8;
__init[3].desc[14] = 105u8;
__init[3].desc[15] = 115u8;
__init[3].desc[16] = 107u8;
__init[3].desc[17] = 32u8;
__init[3].desc[18] = 69u8;
__init[3].desc[19] = 110u8;
__init[3].desc[20] = 99u8;
__init[3].desc[21] = 114u8;
__init[3].desc[22] = 121u8;
__init[3].desc[23] = 112u8;
__init[3].desc[24] = 116u8;
__init[3].desc[25] = 105u8;
__init[3].desc[26] = 111u8;
__init[3].desc[27] = 110u8;
__init[4].desc[0] = 83u8;
__init[4].desc[1] = 68u8;
__init[4].desc[2] = 67u8;
__init[4].desc[3] = 67u8;
__init[4].desc[4] = 32u8;
__init[4].desc[5] = 73u8;
__init[4].desc[6] = 67u8;
__init[4].desc[7] = 69u8;
__init[4].desc[8] = 32u8;
__init[4].desc[9] = 70u8;
__init[4].desc[10] = 117u8;
__init[4].desc[11] = 108u8;
__init[4].desc[12] = 108u8;
__init[4].desc[13] = 32u8;
__init[4].desc[14] = 68u8;
__init[4].desc[15] = 105u8;
__init[4].desc[16] = 115u8;
__init[4].desc[17] = 107u8;
__init[4].desc[18] = 32u8;
__init[4].desc[19] = 69u8;
__init[4].desc[20] = 110u8;
__init[4].desc[21] = 99u8;
__init[4].desc[22] = 114u8;
__init[4].desc[23] = 121u8;
__init[4].desc[24] = 112u8;
__init[4].desc[25] = 116u8;
__init[4].desc[26] = 105u8;
__init[4].desc[27] = 111u8;
__init[4].desc[28] = 110u8;
__init } };
    pub static qseecom_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(qseecom_ioctl);
__init.open = Some(qseecom_open);
__init.release = Some(qseecom_release);
__init } };
    pub static qseecom_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 113u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 101u8;
__init[0].compatible[8] = 101u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 111u8;
__init[0].compatible[11] = 109u8;
__init } };
    pub static mut qseecom_plat_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(qseecom_probe);
__init.remove = Some(qseecom_remove);
__init.suspend = Some(qseecom_suspend);
__init.resume = Some(qseecom_resume);
__init.driver.name = ((b"qseecom\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (qseecom_match))) as *const of_device_id);
__init } };
}
use __globals::qsee_bw_mutex;
use __globals::app_access_lock;
use __globals::clk_access_lock;
use __globals::listener_access_lock;
use __globals::unload_app_pending_list_lock;
use __globals::qseecom;
use __globals::key_id_array;
use __globals::qseecom_fops;
use __globals::qseecom_match;
use __globals::qseecom_plat_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, qseecom_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, qseecom_exit");

// source line 558
unsafe extern "C" fn __qseecom_scm_call2_locked(mut smc_id: u32, mut desc: *mut qseecom_scm_desc) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tz_busy_timeout: u64 = 0 as u64;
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
                ret = (0 as i32);
                tz_busy_timeout = msecs_to_jiffies((((30000 as i32)) as u32));
                if (!(!(desc).is_null())) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Invalid buffer pointer\n\0".as_ptr()) as *const u8), ((b"__qseecom_scm_call2_locked\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                '__kf_loop_1: loop {
                    '__kf_dw_1: {
                        ret = qcom_scm_qseecom_call(smc_id, desc, ((0 as i32)) != 0);
                        if ((((ret) != (((16 as i32)).wrapping_neg()))) && ((((*((((&raw mut (*(desc)).ret)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) != (((((315 as i32)).wrapping_neg()) as u64))))) {
                            break '__kf_loop_1;
                        }
                        if (((qseecom).app_block_ref_cnt) == ((0 as u32))) {
                            mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                            msleep((((30 as i32)) as u32));
                            mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                            if ((tz_busy_timeout) >= (msecs_to_jiffies((((30 as i32)) as u32)))) {
                                { let __old = tz_busy_timeout; let __nv = __old.wrapping_sub(msecs_to_jiffies((((30 as i32)) as u32))); tz_busy_timeout = __nv; __nv };
                            } else {
                                tz_busy_timeout = (0 as u64);
                            }
                        } else {
                            mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                            ret = (({ let mut __ret: i64 = ((tz_busy_timeout) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (!(((qseecom).app_block_ref_cnt) != 0));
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
__ret__1 = ((tz_busy_timeout) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (qseecom).app_block_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (!(((qseecom).app_block_ref_cnt) != 0));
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
        if ({ let mut __cond__3: bool = (!(((qseecom).app_block_ref_cnt) != 0));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (qseecom).app_block_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                            mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                            if ((ret) > ((0 as i32))) {
                                tz_busy_timeout = ((ret) as u64);
                            } else {
                                if ((ret) < ((0 as i32))) {
                                    { {
}
_printk(((b"\x013QSEECOM: %s: Waiting for TZ free is interrupted\0".as_ptr()) as *const u8), ((b"__qseecom_scm_call2_locked\0".as_ptr()) as *const u8)) };
                                    return ret;
                                } else {
                                    tz_busy_timeout = (0 as u64);
                                }
                            }
                        }
                        if ((tz_busy_timeout) == ((0 as u64))) {
                            { {
}
_printk(((b"\x013QSEECOM: %s: Secure World has been busy for 30 seconds!\0".as_ptr()) as *const u8), ((b"__qseecom_scm_call2_locked\0".as_ptr()) as *const u8)) };
                            ret = ((16 as i32)).wrapping_neg();
                            (*((((&raw mut (*(desc)).ret)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((((315 as i32)).wrapping_neg()) as u64);
                            break '__kf_loop_1;
                        }
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__qseecom_scm_call2_locked\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016QSEECOM: %s: re-sending syscall with TZ busy\0".as_ptr()) as *const u8), ((b"__qseecom_scm_call2_locked\0".as_ptr()) as *const u8)) };
}
 };
                    }
                    if !(((1 as i32)) != 0) { break '__kf_loop_1; }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 612
unsafe extern "C" fn __qseecom_alloc_tzbuf(mut size: u32, mut pa: *mut u64, mut shm: *mut qtee_shm) -> *mut u8 {
    let mut tzbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = qtee_shmbridge_allocate_shm(((size) as u64), shm);
    if (ret) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    tzbuf = (((*(shm)).vaddr) as *mut u8);
    memset(((tzbuf) as *mut core::ffi::c_void), (0 as i32), ((size) as u64));
    (*(pa)) = (*(shm)).paddr;
    return tzbuf;
}

// source line 626
unsafe extern "C" fn __qseecom_free_tzbuf(mut shm: *mut qtee_shm) {
    qtee_shmbridge_free_shm(shm);
}

// source line 631
unsafe extern "C" fn qseecom_dma_buf_map_init_vaddr_wrapper(mut vaddr: *mut core::ffi::c_void, mut vmap: *mut qseecom_dma_buf_vmap_data) {
    (*(vmap)).map = { let mut __init: iosys_map = core::mem::zeroed();
__init.vaddr = vaddr;
__init.is_iomem = ((0 as i32)) != 0;
__init };
}

// source line 643
unsafe extern "C" fn qseecom_dma_buf_vmap_wrapper(mut dmabuf: *mut dma_buf, mut vmap: *mut qseecom_dma_buf_vmap_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = dma_buf_vmap_unlocked(dmabuf, (((&raw mut (*(vmap)).map)) as *mut iosys_map));
    (*(vmap)).vaddr = ((*(vmap)).map).vaddr;
    return ret;
}

// source line 662
unsafe extern "C" fn qseecom_dma_buf_vunmap_wrapper(mut dmabuf: *mut dma_buf, mut vmap: *mut qseecom_dma_buf_vmap_data) {
    dma_buf_vunmap_unlocked(dmabuf, (((&raw mut (*(vmap)).map)) as *mut iosys_map));
}

// source line 674
unsafe extern "C" fn qseecom_dma_buf_map_attachment_wrapper(mut attachment: *mut dma_buf_attachment, mut direction: u32) -> *mut sg_table {
    let mut sg_table: *mut sg_table = dma_buf_map_attachment_unlocked(attachment, direction);
    return sg_table;
}

// source line 687
unsafe extern "C" fn qseecom_dma_buf_unmap_attachment_wrapper(mut attach: *mut dma_buf_attachment, mut sg_table: *mut sg_table, mut direction: u32) {
    dma_buf_unmap_attachment_unlocked(attach, sg_table, direction);
}

// source line 698
unsafe extern "C" fn qseecom_scm_call2(mut svc_id: u32, mut tz_cmd_id: u32, mut req_buf: *const core::ffi::c_void, mut resp_buf: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut smc_id: u32 = (0 as u32);
    let mut qseos_cmd_id: u32 = (0 as u32);
    let mut desc: qseecom_scm_desc = { let mut __init: qseecom_scm_desc = core::mem::zeroed();
__init.arginfo = (0 as u32);
__init };
    let mut scm_resp: *mut qseecom_command_scm_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_command_scm_resp);
    let mut shm: qtee_shm = { let mut __init: qtee_shm = core::mem::zeroed();
__init.paddr = (0 as u64);
__init };
    let mut pa: u64 = 0 as u64;
    if (((!(!(req_buf).is_null()))) || ((!(!(resp_buf).is_null())))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Invalid buffer pointer\n\0".as_ptr()) as *const u8), ((b"qseecom_scm_call2\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    qseos_cmd_id = (*(((req_buf) as *mut u32)));
    scm_resp = ((resp_buf) as *mut qseecom_command_scm_resp);
    match ((svc_id) as i128) {
        6 => '__kf_sw_1: {
            {
                if ((tz_cmd_id) == ((((3 as i32)) as u32))) {
                    smc_id = (((33555971 as i32)) as u32);
                    (desc).arginfo = (1 as u32);
                    (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (((*(((req_buf) as *mut u32)))) as u64);
                } else {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Unsupported svc_id %d, tz_cmd_id %d\n\0".as_ptr()) as *const u8), ((b"qseecom_scm_call2\0".as_ptr()) as *const u8), svc_id, tz_cmd_id) };
                    return ((22 as i32)).wrapping_neg();
                }
                ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                break '__kf_sw_1;
            }
        },
        16 => '__kf_sw_1: {
            {
                match ((tz_cmd_id) as i128) {
                    1 => '__kf_sw_2: {
                        {
                            let mut tzbuflen: u32 = (((4096 as i32)) as u32);
                            let mut p_hash_req: *mut qseecom_save_partition_hash_req = ((req_buf) as *mut qseecom_save_partition_hash_req);
                            let mut tzbuf: *mut u8 = __qseecom_alloc_tzbuf(tzbuflen, (((&raw mut (pa))) as *mut u64), (((&raw mut (shm))) as *mut qtee_shm));
                            if (!(!(tzbuf).is_null())) {
                                return ((12 as i32)).wrapping_neg();
                            }
                            memset(((tzbuf) as *mut core::ffi::c_void), (0 as i32), ((tzbuflen) as u64));
                            memcpy(((tzbuf) as *mut core::ffi::c_void), (((((&raw mut (*(p_hash_req)).digest)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
                            qtee_shmbridge_flush_shm_buf((((&raw mut (shm))) as *mut qtee_shm));
                            smc_id = (((33558529 as i32)) as u32);
                            (desc).arginfo = (131 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (((*(p_hash_req)).partition_id) as u64);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = pa;
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = (((32 as i32)) as u64);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            __qseecom_free_tzbuf((((&raw mut (shm))) as *mut qtee_shm));
                            break '__kf_sw_2;
                        }
                    },
                    _ => '__kf_sw_2: {
                        {
                            { {
}
_printk(((b"\x013QSEECOM: %s: tz_cmd_id %d is not supported\n\0".as_ptr()) as *const u8), ((b"qseecom_scm_call2\0".as_ptr()) as *const u8), tz_cmd_id) };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__kf_sw_2;
                        }
                    },
                }
                break '__kf_sw_1;
            }
        },
        252 => '__kf_sw_1: {
            {
                match ((qseos_cmd_id) as i128) {
                    1 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_load_app_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_load_app_ireq);
                            let mut req_64bit: *mut qseecom_load_app_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_load_app_64bit_ireq);
                            smc_id = (((838861057 as i32)) as u32);
                            (desc).arginfo = (3 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_load_app_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).mdt_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).img_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).phy_addr)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_load_app_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).mdt_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).img_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).phy_addr)) as *const u64);
                            }
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    2 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_unload_app_ireq = ((req_buf) as *mut qseecom_unload_app_ireq);
                            smc_id = (((838861058 as i32)) as u32);
                            (desc).arginfo = (1 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_id)) as *const u32)) as u64);
                            ret = qcom_scm_qseecom_call(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc), ((1 as i32)) != 0);
                            break '__kf_sw_3;
                        }
                    },
                    3 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_check_app_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_check_app_ireq);
                            let mut tzbuflen: u32 = (((4096 as u64)) as u32);
                            let mut tzbuf: *mut u8 = __qseecom_alloc_tzbuf(tzbuflen, (((&raw mut (pa))) as *mut u64), (((&raw mut (shm))) as *mut qtee_shm));
                            if (!(!(tzbuf).is_null())) {
                                return ((12 as i32)).wrapping_neg();
                            }
                            req = ((req_buf) as *mut qseecom_check_app_ireq);
                            (0 as i32);
                            sized_strscpy(tzbuf, (((((&raw mut (*(req)).app_name)) as *mut u8)) as *const u8), (64 as u64));
                            qtee_shmbridge_flush_shm_buf((((&raw mut (shm))) as *mut qtee_shm));
                            smc_id = (((838861059 as i32)) as u32);
                            (desc).arginfo = (34 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = pa;
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = strlen((((((&raw mut (*(req)).app_name)) as *mut u8)) as *const u8));
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            __qseecom_free_tzbuf((((&raw mut (shm))) as *mut qtee_shm));
                            break '__kf_sw_3;
                        }
                    },
                    13 => '__kf_sw_3: {
                        {
                            let mut req: *mut qsee_apps_region_info_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qsee_apps_region_info_ireq);
                            let mut req_64bit: *mut qsee_apps_region_info_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qsee_apps_region_info_64bit_ireq);
                            smc_id = (((838861061 as i32)) as u32);
                            (desc).arginfo = (34 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qsee_apps_region_info_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).addr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).size)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qsee_apps_region_info_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).addr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).size)) as *const u32)) as u64);
                            }
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    11 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_load_lib_image_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_load_lib_image_ireq);
                            let mut req_64bit: *mut qseecom_load_lib_image_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_load_lib_image_64bit_ireq);
                            smc_id = (((838861063 as i32)) as u32);
                            (desc).arginfo = (3 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_load_lib_image_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).mdt_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).img_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).phy_addr)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_load_lib_image_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).mdt_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).img_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).phy_addr)) as *const u64);
                            }
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    12 => '__kf_sw_3: {
                        {
                            smc_id = (((838861064 as i32)) as u32);
                            (desc).arginfo = (0 as u32);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    4 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_register_listener_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_register_listener_ireq);
                            let mut req_64bit: *mut qseecom_register_listener_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_register_listener_64bit_ireq);
                            (desc).arginfo = (131 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_register_listener_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).listener_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sb_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sb_len)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_register_listener_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).listener_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).sb_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).sb_len)) as *const u32)) as u64);
                            }
                            (qseecom).smcinvoke_support = ((1 as i32)) != 0;
                            smc_id = (((838861318 as i32)) as u32);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            if ((ret) == (((5 as i32)).wrapping_neg())) {
                                (qseecom).smcinvoke_support = ((0 as i32)) != 0;
                                smc_id = (((838861313 as i32)) as u32);
                                ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            }
                            break '__kf_sw_3;
                        }
                    },
                    5 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_unregister_listener_ireq = ((req_buf) as *mut qseecom_unregister_listener_ireq);
                            smc_id = (((838861314 as i32)) as u32);
                            (desc).arginfo = (1 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).listener_id)) as *const u32)) as u64);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    7 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_client_listener_data_irsp = ((req_buf) as *mut qseecom_client_listener_data_irsp);
                            smc_id = (((838861315 as i32)) as u32);
                            (desc).arginfo = (2 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).listener_id)) as *const u32)) as u64);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).status)) as *const u32)) as u64);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    31 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_client_listener_data_irsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_client_listener_data_irsp);
                            let mut req_64: *mut qseecom_client_listener_data_64bit_irsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_client_listener_data_64bit_irsp);
                            smc_id = (((838861317 as i32)) as u32);
                            (desc).arginfo = (516 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_client_listener_data_irsp);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).listener_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).status)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sglistinfo_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sglistinfo_len)) as *const u32)) as u64);
                            } else {
                                req_64 = ((req_buf) as *mut qseecom_client_listener_data_64bit_irsp);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64)).listener_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64)).status)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64)).sglistinfo_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64)).sglistinfo_len)) as *const u32)) as u64);
                            }
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    8 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_load_app_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_load_app_ireq);
                            let mut req_64bit: *mut qseecom_load_app_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_load_app_64bit_ireq);
                            smc_id = (((838861569 as i32)) as u32);
                            (desc).arginfo = (3 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_load_app_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).mdt_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).img_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).phy_addr)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_load_app_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).mdt_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).img_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).phy_addr)) as *const u64);
                            }
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    9 => '__kf_sw_3: {
                        {
                            smc_id = (((838861570 as i32)) as u32);
                            (desc).arginfo = (0 as u32);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    6 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_client_send_data_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_client_send_data_ireq);
                            let mut req_64bit: *mut qseecom_client_send_data_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_client_send_data_64bit_ireq);
                            smc_id = (((805306369 as i32)) as u32);
                            (desc).arginfo = (2181 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_client_send_data_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).rsp_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).rsp_len)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_client_send_data_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).rsp_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).rsp_len)) as *const u32)) as u64);
                            }
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    28 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_client_send_data_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_client_send_data_ireq);
                            let mut req_64bit: *mut qseecom_client_send_data_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_client_send_data_64bit_ireq);
                            smc_id = (((805306374 as i32)) as u32);
                            (desc).arginfo = (34951 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_client_send_data_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).rsp_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).rsp_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sglistinfo_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sglistinfo_len)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_client_send_data_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).rsp_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).rsp_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).sglistinfo_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).sglistinfo_len)) as *const u32)) as u64);
                            }
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    15 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_client_send_service_ireq = ((req_buf) as *mut qseecom_client_send_service_ireq);
                            smc_id = (((838861825 as i32)) as u32);
                            (desc).arginfo = (1 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).key_type)) as *const u32)) as u64);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    16 => '__kf_sw_3: {
                        {
                            smc_id = (((838861826 as i32)) as u32);
                            (desc).arginfo = (0 as u32);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    27 => '__kf_sw_3: {
                        {
                            smc_id = (((838861827 as i32)) as u32);
                            (desc).arginfo = (0 as u32);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    1281 | 1282 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_client_send_fsm_diag_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_client_send_fsm_diag_req);
                            smc_id = (((33556489 as i32)) as u32);
                            (desc).arginfo = (532 as u32);
                            req = ((req_buf) as *mut qseecom_client_send_fsm_diag_req);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_ptr)) as *const u32)) as u64);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_len)) as *const u32)) as u64);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).rsp_ptr)) as *const u32)) as u64);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).rsp_len)) as *const u32)) as u64);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    17 => '__kf_sw_3: {
                        {
                            let mut tzbuflen: u32 = (((4096 as u64)) as u32);
                            let mut tzbuf: *mut u8 = __qseecom_alloc_tzbuf(tzbuflen, (((&raw mut (pa))) as *mut u64), (((&raw mut (shm))) as *mut qtee_shm));
                            if (!(!(tzbuf).is_null())) {
                                return ((12 as i32)).wrapping_neg();
                            }
                            memset(((tzbuf) as *mut core::ffi::c_void), (0 as i32), ((tzbuflen) as u64));
                            memcpy(((tzbuf) as *mut core::ffi::c_void), (((req_buf) as *mut u8).wrapping_offset(((4u64)) as isize) as *const core::ffi::c_void), (68 as u64));
                            qtee_shmbridge_flush_shm_buf((((&raw mut (shm))) as *mut qtee_shm));
                            smc_id = (((838862081 as i32)) as u32);
                            (desc).arginfo = (34 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = pa;
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((tzbuflen) as u64);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            __qseecom_free_tzbuf((((&raw mut (shm))) as *mut qtee_shm));
                            break '__kf_sw_3;
                        }
                    },
                    18 => '__kf_sw_3: {
                        {
                            let mut tzbuflen: u32 = (((4096 as u64)) as u32);
                            let mut tzbuf: *mut u8 = __qseecom_alloc_tzbuf(tzbuflen, (((&raw mut (pa))) as *mut u64), (((&raw mut (shm))) as *mut qtee_shm));
                            if (!(!(tzbuf).is_null())) {
                                return ((12 as i32)).wrapping_neg();
                            }
                            memset(((tzbuf) as *mut core::ffi::c_void), (0 as i32), ((tzbuflen) as u64));
                            memcpy(((tzbuf) as *mut core::ffi::c_void), (((req_buf) as *mut u8).wrapping_offset(((4u64)) as isize) as *const core::ffi::c_void), (68 as u64));
                            qtee_shmbridge_flush_shm_buf((((&raw mut (shm))) as *mut qtee_shm));
                            smc_id = (((838862082 as i32)) as u32);
                            (desc).arginfo = (34 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = pa;
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((tzbuflen) as u64);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            __qseecom_free_tzbuf((((&raw mut (shm))) as *mut qtee_shm));
                            break '__kf_sw_3;
                        }
                    },
                    20 => '__kf_sw_3: {
                        {
                            let mut tzbuflen: u32 = (((4096 as u64)) as u32);
                            let mut tzbuf: *mut u8 = __qseecom_alloc_tzbuf(tzbuflen, (((&raw mut (pa))) as *mut u64), (((&raw mut (shm))) as *mut qtee_shm));
                            if (!(!(tzbuf).is_null())) {
                                return ((12 as i32)).wrapping_neg();
                            }
                            memset(((tzbuf) as *mut core::ffi::c_void), (0 as i32), ((tzbuflen) as u64));
                            memcpy(((tzbuf) as *mut core::ffi::c_void), (((req_buf) as *mut u8).wrapping_offset(((4u64)) as isize) as *const core::ffi::c_void), (80 as u64));
                            qtee_shmbridge_flush_shm_buf((((&raw mut (shm))) as *mut qtee_shm));
                            smc_id = (((838862084 as i32)) as u32);
                            (desc).arginfo = (34 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = pa;
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((tzbuflen) as u64);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            __qseecom_free_tzbuf((((&raw mut (shm))) as *mut qtee_shm));
                            break '__kf_sw_3;
                        }
                    },
                    21 => '__kf_sw_3: {
                        {
                            let mut tzbuflen: u32 = (((4096 as u64)) as u32);
                            let mut tzbuf: *mut u8 = __qseecom_alloc_tzbuf(tzbuflen, (((&raw mut (pa))) as *mut u64), (((&raw mut (shm))) as *mut qtee_shm));
                            if (!(!(tzbuf).is_null())) {
                                return ((12 as i32)).wrapping_neg();
                            }
                            memset(((tzbuf) as *mut core::ffi::c_void), (0 as i32), ((tzbuflen) as u64));
                            memcpy(((tzbuf) as *mut core::ffi::c_void), (((req_buf) as *mut u8).wrapping_offset(((4u64)) as isize) as *const core::ffi::c_void), (100 as u64));
                            qtee_shmbridge_flush_shm_buf((((&raw mut (shm))) as *mut qtee_shm));
                            smc_id = (((838862085 as i32)) as u32);
                            (desc).arginfo = (34 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = pa;
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((tzbuflen) as u64);
                            __qseecom_reentrancy_check_if_no_app_blocked(smc_id);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            __qseecom_free_tzbuf((((&raw mut (shm))) as *mut qtee_shm));
                            break '__kf_sw_3;
                        }
                    },
                    22 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_qteec_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_ireq);
                            let mut req_64bit: *mut qseecom_qteec_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_64bit_ireq);
                            smc_id = (((805306370 as i32)) as u32);
                            (desc).arginfo = (2181 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_qteec_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_len)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_qteec_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_len)) as *const u32)) as u64);
                            }
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    29 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_qteec_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_ireq);
                            let mut req_64bit: *mut qseecom_qteec_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_64bit_ireq);
                            smc_id = (((805306375 as i32)) as u32);
                            (desc).arginfo = (34951 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_qteec_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sglistinfo_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sglistinfo_len)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_qteec_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).sglistinfo_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).sglistinfo_len)) as *const u32)) as u64);
                            }
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    23 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_qteec_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_ireq);
                            let mut req_64bit: *mut qseecom_qteec_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_64bit_ireq);
                            smc_id = (((805306372 as i32)) as u32);
                            (desc).arginfo = (2181 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_qteec_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_len)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_qteec_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_len)) as *const u32)) as u64);
                            }
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    30 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_qteec_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_ireq);
                            let mut req_64bit: *mut qseecom_qteec_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_64bit_ireq);
                            smc_id = (((805306377 as i32)) as u32);
                            (desc).arginfo = (34951 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_qteec_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sglistinfo_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).sglistinfo_len)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_qteec_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).sglistinfo_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).sglistinfo_len)) as *const u32)) as u64);
                            }
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    24 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_qteec_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_ireq);
                            let mut req_64bit: *mut qseecom_qteec_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_64bit_ireq);
                            smc_id = (((805306371 as i32)) as u32);
                            (desc).arginfo = (2181 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_qteec_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_len)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_qteec_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_len)) as *const u32)) as u64);
                            }
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    25 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_qteec_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_ireq);
                            let mut req_64bit: *mut qseecom_qteec_64bit_ireq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_64bit_ireq);
                            smc_id = (((805306373 as i32)) as u32);
                            (desc).arginfo = (2181 as u32);
                            if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                                req = ((req_buf) as *mut qseecom_qteec_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_ptr)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).resp_len)) as *const u32)) as u64);
                            } else {
                                req_64bit = ((req_buf) as *mut qseecom_qteec_64bit_ireq);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).app_id)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).req_len)) as *const u32)) as u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_ptr)) as *const u64);
                                (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req_64bit)).resp_len)) as *const u32)) as u64);
                            }
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    26 => '__kf_sw_3: {
                        {
                            let mut req: *mut qseecom_continue_blocked_request_ireq = ((req_buf) as *mut qseecom_continue_blocked_request_ireq);
                            if (qseecom).smcinvoke_support {
                                smc_id = (((838861319 as i32)) as u32);
                            } else {
                                smc_id = (((838861316 as i32)) as u32);
                            }
                            (desc).arginfo = (1 as u32);
                            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = ((core::ptr::read_unaligned(((&raw mut (*(req)).app_or_session_id)) as *const u32)) as u64);
                            ret = __qseecom_scm_call2_locked(smc_id, (((&raw mut (desc))) as *mut qseecom_scm_desc));
                            break '__kf_sw_3;
                        }
                    },
                    _ => '__kf_sw_3: {
                        {
                            { {
}
_printk(((b"\x013QSEECOM: %s: qseos_cmd_id %d is not supported.\n\0".as_ptr()) as *const u8), ((b"qseecom_scm_call2\0".as_ptr()) as *const u8), qseos_cmd_id) };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__kf_sw_3;
                        }
                    },
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013QSEECOM: %s: svc_id 0x%x is not supported.\n\0".as_ptr()) as *const u8), ((b"qseecom_scm_call2\0".as_ptr()) as *const u8), svc_id) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
        },
    }
    core::ptr::write_unaligned(((&raw mut (*(scm_resp)).result)) as *mut u32, (((*((((&raw mut (desc).ret)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(scm_resp)).resp_type)) as *mut u32, (((*((((&raw mut (desc).ret)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(scm_resp)).data)) as *mut u32, (((*((((&raw mut (desc).ret)) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) as u32));
    (0 as i32);
    (0 as i32);
    return ret;
}

// source line 1375
unsafe extern "C" fn qseecom_scm_call(mut svc_id: u32, mut tz_cmd_id: u32, mut cmd_buf: *const core::ffi::c_void, mut cmd_len: u64, mut resp_buf: *mut core::ffi::c_void, mut resp_len: u64) -> i32 {
    return qseecom_scm_call2(svc_id, tz_cmd_id, cmd_buf, resp_buf);
}

// source line 1381
unsafe extern "C" fn __qseecom_find_svc(mut listener_id: i32) -> *mut qseecom_registered_listener_list {
    let mut entry: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    {
        entry = { {
}
((((((((*((((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_listener_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_listener_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_listener_list) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(entry)).svc).listener_id) == (((listener_id) as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list)))) && (((((*(entry)).svc).listener_id) != (((listener_id) as u32))))) {
        (0 as i32);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    }
    return entry;
}

// source line 1399
unsafe extern "C" fn qseecom_dmabuf_cache_operations(mut dmabuf: *mut dma_buf, mut cache_op: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        ret = (0 as i32);
        if (!(!(dmabuf).is_null())) {
            { {
}
_printk(((b"\x013QSEECOM: %s: dmabuf is NULL\n\0".as_ptr()) as *const u8), ((b"qseecom_dmabuf_cache_operations\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        match ((cache_op) as i128) {
            0 => '__kf_sw_1: {
                dma_buf_end_cpu_access(dmabuf, (0 as u32));
                dma_buf_begin_cpu_access(dmabuf, (0 as u32));
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                dma_buf_begin_cpu_access(dmabuf, (((2 as i32)) as u32));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013QSEECOM: %s: cache (%d) operation not supported\n\0".as_ptr()) as *const u8), ((b"qseecom_dmabuf_cache_operations\0".as_ptr()) as *const u8), cache_op) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            },
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 1428
unsafe extern "C" fn qseecom_destroy_bridge_callback(mut dtor_data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut handle: u64 = ((dtor_data) as u64);
    (0 as i32);
    ret = qtee_shmbridge_deregister(handle);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: failed to destroy shm bridge %lld\n\0".as_ptr()) as *const u8), ((b"qseecom_destroy_bridge_callback\0".as_ptr()) as *const u8), handle) };
        return ret;
    }
    return ret;
}

// source line 1442
unsafe extern "C" fn qseecom_create_bridge_for_secbuf(mut ion_fd: i32, mut dmabuf: *mut dma_buf, mut sgt: *mut sg_table) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut phys: u64 = 0 as u64;
    let mut size: u64 = 0 as u64;
    let mut handle: u64 = 0 as u64;
    let mut tz_perm: i32 = 0 as i32;
    let mut vmid_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut perms_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut nelems: u32 = 0 as u32;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    '__lbl_exit: {
        ret = (0 as i32);
        size = (0 as u64);
        handle = (0 as u64);
        tz_perm = (6 as i32);
        nelems = (0 as u32);
        sg = (*(sgt)).sgl;
        if (!(qtee_shmbridge_is_enabled())) {
            return (0 as i32);
        }
        phys = sg_phys(sg);
        size = (((*(sg)).length) as u64);
        ret = qtee_shmbridge_query(phys);
        if (ret) != 0 {
            (0 as i32);
            return (0 as i32);
        }
        if (((((mem_buf_dma_buf_exclusive_owner(dmabuf)) as i32)) != 0) || ((((*(sgt)).nents) != ((((1 as i32)) as u32))))) {
            (0 as i32);
            return (0 as i32);
        }
        ret = mem_buf_dma_buf_copy_vmperm(dmabuf, (((((&raw mut (vmid_list))) as *mut *mut u32)) as *mut *mut i32), (((((&raw mut (perms_list))) as *mut *mut u32)) as *mut *mut i32), (((((&raw mut (nelems))) as *mut u32)) as *mut i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: mem_buf_dma_buf_copy_vmperm failure, err=%d\n\0".as_ptr()) as *const u8), ((b"qseecom_create_bridge_for_secbuf\0".as_ptr()) as *const u8), ret) };
            return ret;
        }
        ret = qtee_shmbridge_register(phys, size, vmid_list, perms_list, nelems, ((tz_perm) as u32), (((&raw mut (handle))) as *mut u64));
        if (((ret) != 0) && (((ret) != (((17 as i32)).wrapping_neg())))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: creation of shm bridge failed with ret: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_create_bridge_for_secbuf\0".as_ptr()) as *const u8), ret) };
            break '__lbl_exit;
        }
        (0 as i32);
        mem_buf_dma_buf_set_destructor(dmabuf, Some(qseecom_destroy_bridge_callback), ((handle) as *mut core::ffi::c_void));
    } // label: exit
    kfree(((perms_list) as *const core::ffi::c_void));
    kfree(((vmid_list) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1498
unsafe extern "C" fn qseecom_dmabuf_map(mut ion_fd: i32, mut sgt: *mut *mut sg_table, mut attach: *mut *mut dma_buf_attachment, mut dmabuf: *mut *mut dma_buf) -> i32 {
    let mut new_dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut new_attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut new_sgt: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_err_put: {
            '__lbl_err_detach: {
                '__lbl_err_unmap_attachment: {
                    new_dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                    new_attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                    new_sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                    ret = (0 as i32);
                    new_dma_buf = dma_buf_get(ion_fd);
                    if IS_ERR_OR_NULL(((new_dma_buf) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: dma_buf_get() for ion_fd %d failed\n\0".as_ptr()) as *const u8), ((b"qseecom_dmabuf_map\0".as_ptr()) as *const u8), ion_fd) };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    new_attach = dma_buf_attach(new_dma_buf, (qseecom).dev);
                    if IS_ERR_OR_NULL(((new_attach) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: dma_buf_attach() for ion_fd %d failed\n\0".as_ptr()) as *const u8), ((b"qseecom_dmabuf_map\0".as_ptr()) as *const u8), ion_fd) };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err_put;
                    }
                    new_sgt = qseecom_dma_buf_map_attachment_wrapper(new_attach, (0 as u32));
                    if IS_ERR_OR_NULL(((new_sgt) as *const core::ffi::c_void)) {
                        ret = ((__kforge_ptr_err(((new_sgt) as *const core::ffi::c_void))) as i32);
                        { {
}
_printk(((b"\x013QSEECOM: %s: qseecom_dma_buf_map_attachment_wrapper for ion_fd %d failed ret = %d\n\0".as_ptr()) as *const u8), ((b"qseecom_dmabuf_map\0".as_ptr()) as *const u8), ion_fd, ret) };
                        break '__lbl_err_detach;
                    }
                    ret = qseecom_create_bridge_for_secbuf(ion_fd, new_dma_buf, new_sgt);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: failed to create bridge for fd %d\n\0".as_ptr()) as *const u8), ((b"qseecom_dmabuf_map\0".as_ptr()) as *const u8), ion_fd) };
                        break '__lbl_err_unmap_attachment;
                    }
                    (*(sgt)) = new_sgt;
                    (*(attach)) = new_attach;
                    (*(dmabuf)) = new_dma_buf;
                    return ret;
                } // label: err_unmap_attachment
                qseecom_dma_buf_unmap_attachment_wrapper(new_attach, new_sgt, (0 as u32));
            } // label: err_detach
            dma_buf_detach(new_dma_buf, new_attach);
        } // label: err_put
        dma_buf_put(new_dma_buf);
    } // label: err
    return ret;
    0 as i32
}

// source line 1549
unsafe extern "C" fn qseecom_dmabuf_unmap(mut sgt: *mut sg_table, mut attach: *mut dma_buf_attachment, mut dmabuf: *mut dma_buf) {
    qseecom_dma_buf_unmap_attachment_wrapper(attach, sgt, (0 as u32));
    dma_buf_detach(dmabuf, attach);
    dma_buf_put(dmabuf);
}

// source line 1559
unsafe extern "C" fn qseecom_vaddr_map(mut ion_fd: i32, mut paddr: *mut u64, mut vaddr: *mut *mut core::ffi::c_void, mut sgt: *mut *mut sg_table, mut attach: *mut *mut dma_buf_attachment, mut sb_length: *mut u64, mut dmabuf: *mut *mut dma_buf) -> i32 {
    let mut new_dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut new_attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut new_dma_buf_map: qseecom_dma_buf_vmap_data = core::mem::zeroed::<qseecom_dma_buf_vmap_data>();
    let mut new_sgt: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut new_va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_err_unmap: {
            new_dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
            new_attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
            new_dma_buf_map = { let mut __init: qseecom_dma_buf_vmap_data = core::mem::zeroed();
__init };
            new_sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
            new_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ret = (0 as i32);
            ret = qseecom_dmabuf_map(ion_fd, (((&raw mut (new_sgt))) as *mut *mut sg_table), (((&raw mut (new_attach))) as *mut *mut dma_buf_attachment), (((&raw mut (new_dma_buf))) as *mut *mut dma_buf));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: qseecom_dmabuf_map for ion_fd %d failed ret = %d\n\0".as_ptr()) as *const u8), ((b"qseecom_vaddr_map\0".as_ptr()) as *const u8), ion_fd, ret) };
                break '__lbl_err;
            }
            ret = (0 as i32);
            (*(paddr)) = (*((*(new_sgt)).sgl)).dma_address;
            (*(sb_length)) = (((*((*(new_sgt)).sgl)).length) as u64);
            dma_buf_begin_cpu_access(new_dma_buf, (0 as u32));
            ret = qseecom_dma_buf_vmap_wrapper(new_dma_buf, (((&raw mut (new_dma_buf_map))) as *mut qseecom_dma_buf_vmap_data));
            new_va = (if (ret) != 0 { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { (new_dma_buf_map).vaddr });
            if (!(!(new_va).is_null())) {
                { {
}
_printk(((b"\x013QSEECOM: %s: qseecom_dma_buf_vmap_wrapper failed\n\0".as_ptr()) as *const u8), ((b"qseecom_vaddr_map\0".as_ptr()) as *const u8)) };
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err_unmap;
            }
            (*(dmabuf)) = new_dma_buf;
            (*(attach)) = new_attach;
            (*(sgt)) = new_sgt;
            (*(vaddr)) = new_va;
            return ret;
        } // label: err_unmap
        dma_buf_end_cpu_access(new_dma_buf, (0 as u32));
        dma_buf_begin_cpu_access(new_dma_buf, (0 as u32));
        qseecom_dmabuf_unmap(new_sgt, new_attach, new_dma_buf);
        {
            (*(sgt)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
            (*(attach)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
            (*(dmabuf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
        }
    } // label: err
    return ret;
    0 as i32
}

// source line 1607
unsafe extern "C" fn qseecom_vaddr_unmap(mut vaddr: *mut core::ffi::c_void, mut sgt: *mut sg_table, mut attach: *mut dma_buf_attachment, mut dmabuf: *mut dma_buf) {
    let mut dmabufmap: qseecom_dma_buf_vmap_data = { let mut __init: qseecom_dma_buf_vmap_data = core::mem::zeroed();
__init };
    qseecom_dma_buf_map_init_vaddr_wrapper(vaddr, (((&raw mut (dmabufmap))) as *mut qseecom_dma_buf_vmap_data));
    if (((((((!(!(dmabuf).is_null()))) || ((!(!(vaddr).is_null()))))) || ((!(!(sgt).is_null()))))) || ((!(!(attach).is_null())))) {
        return;
    }
    (0 as i32);
    qseecom_dma_buf_vunmap_wrapper(dmabuf, (((&raw mut (dmabufmap))) as *mut qseecom_dma_buf_vmap_data));
    dma_buf_end_cpu_access(dmabuf, (0 as u32));
    qseecom_dmabuf_unmap(sgt, attach, dmabuf);
}

// source line 1624
unsafe extern "C" fn __qseecom_set_sb_memory(mut svc: *mut qseecom_registered_listener_list, mut handle: *mut qseecom_dev_handle, mut listener: *mut qseecom_register_listener_req) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: qseecom_register_listener_ireq = core::mem::zeroed::<qseecom_register_listener_ireq>();
    let mut req_64bit: qseecom_register_listener_64bit_ireq = core::mem::zeroed::<qseecom_register_listener_64bit_ireq>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    '__lbl_err: {
        ret = (0 as i32);
        cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ret = qseecom_vaddr_map((*(listener)).ifd_data_fd, (((&raw mut (*(svc)).sb_phys)) as *mut u64), (((((&raw mut (*(svc)).sb_virt)) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (*(svc)).sgt)) as *mut *mut sg_table), (((&raw mut (*(svc)).attach)) as *mut *mut dma_buf_attachment), (((&raw mut (*(svc)).sb_length)) as *mut u64), (((&raw mut (*(svc)).dmabuf)) as *mut *mut dma_buf));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: failed to convert ion_fd %d for lsnr %d with err: %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_sb_memory\0".as_ptr()) as *const u8), (*(listener)).ifd_data_fd, ((*(svc)).svc).listener_id, ret) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
            core::ptr::write_unaligned(((&raw mut (req).qsee_cmd_id)) as *mut u32, (4 as u32));
            core::ptr::write_unaligned(((&raw mut (req).listener_id)) as *mut u32, ((*(svc)).svc).listener_id);
            core::ptr::write_unaligned(((&raw mut (req).sb_len)) as *mut u32, (((*(svc)).sb_length) as u32));
            core::ptr::write_unaligned(((&raw mut (req).sb_ptr)) as *mut u32, (((*(svc)).sb_phys) as u32));
            cmd_buf = (((((&raw mut (req))) as *mut qseecom_register_listener_ireq)) as *mut core::ffi::c_void);
            cmd_len = (16u64);
        } else {
            core::ptr::write_unaligned(((&raw mut (req_64bit).qsee_cmd_id)) as *mut u32, (4 as u32));
            core::ptr::write_unaligned(((&raw mut (req_64bit).listener_id)) as *mut u32, ((*(svc)).svc).listener_id);
            core::ptr::write_unaligned(((&raw mut (req_64bit).sb_len)) as *mut u32, (((*(svc)).sb_length) as u32));
            core::ptr::write_unaligned(((&raw mut (req_64bit).sb_ptr)) as *mut u64, (*(svc)).sb_phys);
            cmd_buf = (((((&raw mut (req_64bit))) as *mut qseecom_register_listener_64bit_ireq)) as *mut core::ffi::c_void);
            cmd_len = (20u64);
        }
        core::ptr::write_unaligned(((&raw mut (resp).result)) as *mut u32, (1 as u32));
        mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
        mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
        __qseecom_reentrancy_check_if_no_app_blocked((((838861318 as i32)) as u32));
        ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
        mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
        mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: qseecom_scm_call failed with err: %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_sb_memory\0".as_ptr()) as *const u8), ret) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) != ((0 as u32))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Error SB registration req: resp.result = %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_sb_memory\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        return (0 as i32);
    } // label: err
    if !((*(svc)).dmabuf).is_null() {
        qseecom_vaddr_unmap((((*(svc)).sb_virt) as *mut core::ffi::c_void), (*(svc)).sgt, (*(svc)).attach, (*(svc)).dmabuf);
        {
            (*(svc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
            (*(svc)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
            (*(svc)).dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
        }
    }
    return ret;
    0 as i32
}

// source line 1693
unsafe extern "C" fn qseecom_register_listener(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rcvd_lstnr: qseecom_register_listener_req = core::mem::zeroed::<qseecom_register_listener_req>();
    let mut new_entry: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut ptr_svc: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                if ((*(data)).listener).register_pending {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Already a listner registration is in process on this FD\n\0".as_ptr()) as *const u8), ((b"qseecom_register_listener\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                {
                    ret = ((copy_from_user((((((&raw mut (rcvd_lstnr))) as *mut qseecom_register_listener_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (24u64))) as i32);
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_register_listener\0".as_ptr()) as *const u8)) };
                    return ret;
                }
                if (!((access_ok((((rcvd_lstnr).virt_sb_base) as *const core::ffi::c_void), (((rcvd_lstnr).sb_size) as u64))) != 0)) {
                    return ((14 as i32)).wrapping_neg();
                }
                ptr_svc = __qseecom_find_svc(((((*(data)).listener).id) as i32));
                if !(ptr_svc).is_null() {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Already a listener registered on this data: lid=%d\n\0".as_ptr()) as *const u8), ((b"qseecom_register_listener\0".as_ptr()) as *const u8), ((*(data)).listener).id) };
                    return ((22 as i32)).wrapping_neg();
                }
                ptr_svc = __qseecom_find_svc((((rcvd_lstnr).listener_id) as i32));
                if !(ptr_svc).is_null() {
                    if (!((*(ptr_svc)).unregister_pending)) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Service %d is not unique\n\0".as_ptr()) as *const u8), ((b"qseecom_register_listener\0".as_ptr()) as *const u8), (rcvd_lstnr).listener_id) };
                        (*(data)).released = ((1 as i32)) != 0;
                        return ((16 as i32)).wrapping_neg();
                    } else {
                        (0 as i32);
                        mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                        ret = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((list_empty((((((&raw mut (qseecom).unregister_lsnr_pending_list_head)) as *mut list_head)) as *const list_head))) != 0)) {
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
        __int = prepare_to_wait_event((((&raw mut (qseecom).register_lsnr_pending_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (list_empty((((((&raw mut (qseecom).unregister_lsnr_pending_list_head)) as *mut list_head)) as *const list_head))) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (list_empty((((((&raw mut (qseecom).unregister_lsnr_pending_list_head)) as *mut list_head)) as *const list_head))) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (qseecom).register_lsnr_pending_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013QSEECOM: %s: interrupted register_pending_wq %d, ret: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_register_listener\0".as_ptr()) as *const u8), (rcvd_lstnr).listener_id, ret) };
                            mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                            return ((512 as i32)).wrapping_neg();
                        }
                        mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                    }
                }
                new_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qseecom_registered_listener_list);
                if (!(!(new_entry).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                memcpy((((((&raw mut (*(new_entry)).svc)) as *mut qseecom_register_listener_req)) as *mut core::ffi::c_void), (((((&raw mut (rcvd_lstnr))) as *mut qseecom_register_listener_req)) as *const core::ffi::c_void), (24u64));
                (*(new_entry)).rcv_req_flag = (0 as i32);
                (*(new_entry)).sglistinfo_ptr = ((__qseecom_alloc_tzbuf((((32 as u64)) as u32), (((&raw mut ((*(new_entry)).sglistinfo_shm).paddr)) as *mut u64), (((&raw mut (*(new_entry)).sglistinfo_shm)) as *mut qtee_shm))) as *mut sglist_info);
                if (!(!((*(new_entry)).sglistinfo_ptr).is_null())) {
                    kfree(((new_entry) as *const core::ffi::c_void));
                    return ((12 as i32)).wrapping_neg();
                }
                ((*(new_entry)).svc).listener_id = (rcvd_lstnr).listener_id;
                (*(new_entry)).sb_length = (((rcvd_lstnr).sb_size) as u64);
                (*(new_entry)).user_virt_sb_base = (rcvd_lstnr).virt_sb_base;
                ((*(data)).listener).register_pending = ((1 as i32)) != 0;
                if (__qseecom_set_sb_memory(new_entry, data, (((&raw mut (rcvd_lstnr))) as *mut qseecom_register_listener_req))) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: qseecom_set_sb_memory failed for listener %d, size %d\n\0".as_ptr()) as *const u8), ((b"qseecom_register_listener\0".as_ptr()) as *const u8), (rcvd_lstnr).listener_id, (rcvd_lstnr).sb_size) };
                    __qseecom_free_tzbuf((((&raw mut (*(new_entry)).sglistinfo_shm)) as *mut qtee_shm));
                    kfree_sensitive(((new_entry) as *const core::ffi::c_void));
                    ((*(data)).listener).register_pending = ((0 as i32)) != 0;
                    return ((12 as i32)).wrapping_neg();
                }
                ((*(data)).listener).register_pending = ((0 as i32)) != 0;
                {
                    __init_waitqueue_head((((&raw mut (*(new_entry)).rcv_req_wq)) as *mut wait_queue_head), ((b"&new_entry->rcv_req_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                {
                    __init_waitqueue_head((((&raw mut (*(new_entry)).listener_block_app_wq)) as *mut wait_queue_head), ((b"&new_entry->listener_block_app_wq\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                }
                (*(new_entry)).send_resp_flag = (0 as i32);
                (*(new_entry)).listener_in_use = ((0 as i32)) != 0;
                list_add_tail((((&raw mut (*(new_entry)).list)) as *mut list_head), (((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head));
                ((*(data)).listener).id = (rcvd_lstnr).listener_id;
                (0 as i32);
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1786
unsafe extern "C" fn __qseecom_unregister_listener(mut data: *mut qseecom_dev_handle, mut ptr_svc: *mut qseecom_registered_listener_list) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: qseecom_register_listener_ireq = core::mem::zeroed::<qseecom_register_listener_ireq>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                core::ptr::write_unaligned(((&raw mut (req).qsee_cmd_id)) as *mut u32, (5 as u32));
                core::ptr::write_unaligned(((&raw mut (req).listener_id)) as *mut u32, ((*(data)).listener).id);
                core::ptr::write_unaligned(((&raw mut (resp).result)) as *mut u32, (1 as u32));
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                __qseecom_reentrancy_check_if_no_app_blocked((((838861314 as i32)) as u32));
                ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (req))) as *mut qseecom_register_listener_ireq)) as *const core::ffi::c_void), (16u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: scm_call() failed with err: %d (lstnr id=%d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_unregister_listener\0".as_ptr()) as *const u8), ret, ((*(data)).listener).id) };
                    return ret;
                }
                if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) != ((0 as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Failed resp.result=%d,(lstnr id=%d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_unregister_listener\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32), ((*(data)).listener).id) };
                    ret = ((1 as i32)).wrapping_neg();
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                '__kf_loop_1: while ((atomic_read((((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t)) as *const atomic_t))) > ((1 as i32))) {
                    if ({ let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(((atomic_read((((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t)) as *const atomic_t))) <= ((1 as i32))))) {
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
        __int = prepare_to_wait_event((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ((atomic_read((((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t)) as *const atomic_t))) <= ((1 as i32))) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if ((atomic_read((((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t)) as *const atomic_t))) <= ((1 as i32))) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret }) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Interrupted from abort\n\0".as_ptr()) as *const u8), ((b"__qseecom_unregister_listener\0".as_ptr()) as *const u8)) };
                        ret = ((512 as i32)).wrapping_neg();
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                if !((*(ptr_svc)).dmabuf).is_null() {
                    qseecom_vaddr_unmap((((*(ptr_svc)).sb_virt) as *mut core::ffi::c_void), (*(ptr_svc)).sgt, (*(ptr_svc)).attach, (*(ptr_svc)).dmabuf);
                    {
                        (*(ptr_svc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                        (*(ptr_svc)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                        (*(ptr_svc)).dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                    }
                }
                __qseecom_free_tzbuf((((&raw mut (*(ptr_svc)).sglistinfo_shm)) as *mut qtee_shm));
                list_del((((&raw mut (*(ptr_svc)).list)) as *mut list_head));
                kfree_sensitive(((ptr_svc) as *const core::ffi::c_void));
                (*(data)).released = ((1 as i32)) != 0;
                (0 as i32);
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1841
unsafe extern "C" fn qseecom_unregister_listener(mut data: *mut qseecom_dev_handle) -> i32 {
    let mut ptr_svc: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut entry: *mut qseecom_unregister_pending_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_unregister_pending_list);
    if (*(data)).released {
        { {
}
_printk(((b"\x013QSEECOM: %s: Don't unregister lsnr %d\n\0".as_ptr()) as *const u8), ((b"qseecom_unregister_listener\0".as_ptr()) as *const u8), ((*(data)).listener).id) };
        return ((22 as i32)).wrapping_neg();
    }
    ptr_svc = __qseecom_find_svc(((((*(data)).listener).id) as i32));
    if (!(!(ptr_svc).is_null())) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Unregiser invalid listener ID %d\n\0".as_ptr()) as *const u8), ((b"qseecom_unregister_listener\0".as_ptr()) as *const u8), ((*(data)).listener).id) };
        return ((61 as i32)).wrapping_neg();
    }
    (*(ptr_svc)).abort = (1 as i32);
    __wake_up((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (*(data)).abort = (1 as i32);
    __wake_up((((&raw mut (*(ptr_svc)).rcv_req_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (*(ptr_svc)).unregister_pending {
        return (0 as i32);
    }
    entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qseecom_unregister_pending_list);
    if (!(!(entry).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(entry)).data = data;
    list_add_tail((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (qseecom).unregister_lsnr_pending_list_head)) as *mut list_head));
    (*(ptr_svc)).unregister_pending = ((1 as i32)) != 0;
    (0 as i32);
    return (0 as i32);
}

// source line 1880
unsafe extern "C" fn __qseecom_processing_pending_lsnr_unregister() {
    let mut entry: *mut qseecom_unregister_pending_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_unregister_pending_list);
    let mut ptr_svc: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
    if (!((list_empty((((((&raw mut (qseecom).unregister_lsnr_pending_list_head)) as *mut list_head)) as *const list_head))) != 0)) {
        pos = ((qseecom).unregister_lsnr_pending_list_head).next;
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                entry = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_unregister_pending_list) };
                if ((!(entry).is_null()) && (!((*(entry)).data).is_null())) {
                    (0 as i32);
                    if (!(((*((*(entry)).data)).listener).release_called)) {
                        (0 as i32);
                        pos = (*(pos)).next;
                        break '__kf_dw_1;
                    }
                    ptr_svc = __qseecom_find_svc(((((*((*(entry)).data)).listener).id) as i32));
                    (0 as i32);
                    if !(ptr_svc).is_null() {
                        ret = __qseecom_unregister_listener((*(entry)).data, ptr_svc);
                        if (ret) != 0 {
                            (0 as i32);
                            mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                            return;
                        }
                    } else {
                        { {
}
_printk(((b"\x013QSEECOM: %s: invalid listener %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_processing_pending_lsnr_unregister\0".as_ptr()) as *const u8), ((*((*(entry)).data)).listener).id) };
                    }
                    __qseecom_free_tzbuf((((&raw mut (*((*(entry)).data)).sglistinfo_shm)) as *mut qtee_shm));
                    kfree_sensitive((((*(entry)).data) as *const core::ffi::c_void));
                }
                pos = (*(pos)).next;
                list_del((*(pos)).prev);
                kfree_sensitive(((entry) as *const core::ffi::c_void));
            }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (qseecom).unregister_lsnr_pending_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
        }
    }
    mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
    __wake_up((((&raw mut (qseecom).register_lsnr_pending_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1935
unsafe extern "C" fn __wakeup_unregister_listener_kthread() {
    atomic_inc((((&raw mut (qseecom).unregister_lsnr_kthread_work_pending)) as *mut atomic_t));
    __wake_up((((&raw mut (qseecom).unregister_lsnr_kthread_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1941
unsafe extern "C" fn __qseecom_unregister_listener_kthread_func(mut data: *mut core::ffi::c_void) -> i32 {
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                '__kf_loop_1: while (!(kthread_should_stop())) {
                    { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(((((atomic_read((((((&raw mut (qseecom).unregister_lsnr_kthread_work_pending)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)))) || ((((kthread_should_stop()) as i32)) != 0)))) {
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
        __int = prepare_to_wait_event((((&raw mut (qseecom).unregister_lsnr_kthread_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ((((atomic_read((((((&raw mut (qseecom).unregister_lsnr_kthread_work_pending)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)))) || ((((kthread_should_stop()) as i32)) != 0)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if ((((atomic_read((((((&raw mut (qseecom).unregister_lsnr_kthread_work_pending)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)))) || ((((kthread_should_stop()) as i32)) != 0)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (qseecom).unregister_lsnr_kthread_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                    '__kf_loop_2: while ((atomic_dec_if_positive((((&raw mut (qseecom).unregister_lsnr_kthread_work_pending)) as *mut atomic_t))) >= ((0 as i32))) {
                        (0 as i32);
                        __qseecom_processing_pending_lsnr_unregister();
                    }
                }
                { {
}
_printk(((b"\x014QSEECOM: %s: kthread to unregister listener stopped\n\0".as_ptr()) as *const u8), ((b"__qseecom_unregister_listener_kthread_func\0".as_ptr()) as *const u8)) };
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1960
unsafe extern "C" fn qseecom_bus_scale_update_request(mut client: i32, mut mode: i32) -> i32 {
    (0 as i32);
    if (!((mode) != 0)) {
        return icc_set_bw((qseecom).icc_path, (0 as u32), (0 as u32));
    } else {
        return icc_set_bw((qseecom).icc_path, (qseecom).avg_bw, (qseecom).peak_bw);
    }
    0 as i32
}

// source line 1972
unsafe extern "C" fn __qseecom_set_msm_bus_request(mut mode: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut qclk: *mut qseecom_clk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
    if (((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        if ((mode) == ((0 as u32))) {
            __qseecom_disable_clk((0 as u32));
        } else {
            ret = __qseecom_enable_clk((0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: CLK enabling failed (%d) MODE (%d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_msm_bus_request\0".as_ptr()) as *const u8), ret, mode) };
            }
        }
    }
    if (((!((ret) != 0))) && ((((qseecom).current_mode) != (mode)))) {
        ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), ((mode) as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: Bandwidth req failed(%d) MODE (%d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_msm_bus_request\0".as_ptr()) as *const u8), ret, mode) };
            if (((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                if ((mode) == ((0 as u32))) {
                    ret = __qseecom_enable_clk((0 as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: CLK enable failed\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_msm_bus_request\0".as_ptr()) as *const u8)) };
                    }
                } else {
                    __qseecom_disable_clk((0 as u32));
                }
            }
        }
        (qseecom).current_mode = mode;
    }
    return ret;
}

// source line 2009
unsafe extern "C" fn qseecom_bw_inactive_req_work(mut work: *mut work_struct) {
    mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
    mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
    if (qseecom).timer_running {
        __qseecom_set_msm_bus_request((0 as u32));
    }
    (0 as i32);
    (qseecom).timer_running = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
}

// source line 2022
unsafe extern "C" fn qseecom_scale_bus_bandwidth_timer_callback(mut data: *mut timer_list) {
    schedule_work((((&raw mut (qseecom).bw_inactive_req_ws)) as *mut work_struct));
}

// source line 2027
unsafe extern "C" fn __qseecom_decrease_clk_ref_count(mut ce: u32) -> i32 {
    let mut qclk: *mut qseecom_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_clk);
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (clk_access_lock))) as *mut mutex));
    if ((ce) == ((0 as u32))) {
        qclk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
    } else {
        qclk = (((&raw mut (qseecom).ce_drv)) as *mut qseecom_clk);
    }
    if (((*(qclk)).clk_access_cnt) > ((0 as u32))) {
        { let __lp = ((&raw mut (*(qclk)).clk_access_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } else {
        { {
}
_printk(((b"\x013QSEECOM: %s: Invalid clock ref count %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_decrease_clk_ref_count\0".as_ptr()) as *const u8), (*(qclk)).clk_access_cnt) };
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (clk_access_lock))) as *mut mutex));
    return ret;
}

// source line 2049
unsafe extern "C" fn qseecom_scale_bus_bandwidth_timer(mut mode: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut request_mode: i32 = 0 as i32;
    '__lbl_err_scale_timer: {
        ret = (0 as i32);
        request_mode = (0 as i32);
        mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
        if ((mode) == ((0 as u32))) {
            if (((qseecom).cumulative_mode) > ((((2 as i32)) as u32))) {
                request_mode = (3 as i32);
            } else {
                request_mode = (((qseecom).cumulative_mode) as i32);
            }
        } else {
            request_mode = ((mode) as i32);
        }
        ret = __qseecom_set_msm_bus_request(((request_mode) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: set msm bus request failed (%d),request_mode (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_scale_bus_bandwidth_timer\0".as_ptr()) as *const u8), ret, request_mode) };
            break '__lbl_err_scale_timer;
        }
        if (qseecom).timer_running {
            ret = __qseecom_decrease_clk_ref_count((0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: Failed to decrease clk ref count.\n\0".as_ptr()) as *const u8), ((b"qseecom_scale_bus_bandwidth_timer\0".as_ptr()) as *const u8)) };
                break '__lbl_err_scale_timer;
            }
            timer_delete_sync((((&raw mut (qseecom).bw_scale_down_timer)) as *mut timer_list));
            (qseecom).timer_running = ((0 as i32)) != 0;
        }
    } // label: err_scale_timer
    mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2086
unsafe extern "C" fn qseecom_unregister_bus_bandwidth_needs(mut data: *mut qseecom_dev_handle) -> i32 {
    { let __lp = ((&raw mut (qseecom).cumulative_mode)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(data)).mode); *__lp = __nv; __nv };
    (*(data)).mode = (0 as u32);
    return (0 as i32);
}

// source line 2095
unsafe extern "C" fn __qseecom_register_bus_bandwidth_needs(mut data: *mut qseecom_dev_handle, mut request_mode: u32) -> i32 {
    if (((*(data)).mode) == ((0 as u32))) {
        { let __lp = ((&raw mut (qseecom).cumulative_mode)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(request_mode); *__lp = __nv; __nv };
        (*(data)).mode = request_mode;
    } else {
        if (((*(data)).mode) != (request_mode)) {
            { let __lp = ((&raw mut (qseecom).cumulative_mode)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(data)).mode); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (qseecom).cumulative_mode)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(request_mode); *__lp = __nv; __nv };
            (*(data)).mode = request_mode;
        }
    }
    return (0 as i32);
}

// source line 2111
unsafe extern "C" fn qseecom_perf_enable(mut data: *mut qseecom_dev_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_perf_enable_exit: {
        ret = (0 as i32);
        ret = qsee_vote_for_clock(data, (0 as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: Failed to vote for DFAB clock with err %d\n\0".as_ptr()) as *const u8), ((b"qseecom_perf_enable\0".as_ptr()) as *const u8), ret) };
            break '__lbl_perf_enable_exit;
        }
        ret = qsee_vote_for_clock(data, (1 as i32));
        if (ret) != 0 {
            qsee_disable_clock_vote(data, (0 as i32));
            { {
}
_printk(((b"\x013QSEECOM: %s: Failed to vote for SFPB clock with err %d\n\0".as_ptr()) as *const u8), ((b"qseecom_perf_enable\0".as_ptr()) as *const u8), ret) };
            break '__lbl_perf_enable_exit;
        }
    } // label: perf_enable_exit
    return ret;
    0 as i32
}

// source line 2131
unsafe extern "C" fn __qseecom_add_bw_scale_down_timer(mut duration: u32) {
    if (qseecom).no_clock_support {
        return;
    }
    mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
    ((qseecom).bw_scale_down_timer).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(duration)));
    mod_timer((((&raw mut (qseecom).bw_scale_down_timer)) as *mut timer_list), ((qseecom).bw_scale_down_timer).expires);
    (qseecom).timer_running = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
}

// source line 2145
unsafe extern "C" fn __qseecom_disable_clk_scale_down(mut data: *mut qseecom_dev_handle) {
    if (!((qseecom).support_bus_scaling)) {
        qsee_disable_clock_vote(data, (1 as i32));
    } else {
        __qseecom_add_bw_scale_down_timer((((2000 as i32)) as u32));
    }
}

// source line 2154
unsafe extern "C" fn __qseecom_enable_clk_scale_up(mut data: *mut qseecom_dev_handle) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (qseecom).support_bus_scaling {
        ret = qseecom_scale_bus_bandwidth_timer((((2 as i32)) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: Failed to set bw MEDIUM.\n\0".as_ptr()) as *const u8), ((b"__qseecom_enable_clk_scale_up\0".as_ptr()) as *const u8)) };
        }
    } else {
        ret = qsee_vote_for_clock(data, (1 as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: Fail vote for clk SFPB ret %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_enable_clk_scale_up\0".as_ptr()) as *const u8), ret) };
        }
    }
    return ret;
}

// source line 2170
unsafe extern "C" fn qseecom_set_client_mem_param(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: qseecom_set_sb_mem_param_req = core::mem::zeroed::<qseecom_set_sb_mem_param_req>();
    let mut len: u64 = 0 as u64;
    '__lbl_exit: {
        ret = (0 as i32);
        {
            ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_set_sb_mem_param_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (24u64))) as i32);
        }
        if (ret) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
        if (((((((req).ifd_data_fd) <= ((0 as i32)))) || ((((req).virt_sb_base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) || ((((req).sb_len) == ((0 as u32))))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Invalid input(s)ion_fd(%d), sb_len(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_set_client_mem_param\0".as_ptr()) as *const u8), (req).ifd_data_fd, (req).sb_len) };
            return ((14 as i32)).wrapping_neg();
        }
        if (!((access_ok((((req).virt_sb_base) as *const core::ffi::c_void), (((req).sb_len) as u64))) != 0)) {
            return ((14 as i32)).wrapping_neg();
        }
        ret = qseecom_vaddr_map((req).ifd_data_fd, (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_phys)) as *mut u64), (((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sgt)) as *mut *mut sg_table), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).attach)) as *mut *mut dma_buf_attachment), (((&raw mut (len))) as *mut u64), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *mut *mut dma_buf));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: failed to convert ion_fd %d for lsnr %d with err: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_set_client_mem_param\0".as_ptr()) as *const u8), (req).ifd_data_fd, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), ret) };
            return ((22 as i32)).wrapping_neg();
        }
        if ((len) < ((((req).sb_len) as u64))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Requested length (0x%x) is > allocated (%zu)\n\0".as_ptr()) as *const u8), ((b"qseecom_set_client_mem_param\0".as_ptr()) as *const u8), (req).sb_len, len) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *mut u64, (((req).sb_len) as u64));
        core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *mut u64, (((req).virt_sb_base) as u64));
        return ret;
    } // label: exit
    if !(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf)).is_null() {
        qseecom_vaddr_unmap(((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)) as *mut core::ffi::c_void), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sgt)) as *const *mut sg_table), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).attach)) as *const *mut dma_buf_attachment), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf));
        {
            core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sgt)) as *mut *mut sg_table, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table));
            core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).attach)) as *mut *mut dma_buf_attachment, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment));
            core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *mut *mut dma_buf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf));
        }
    }
    return ret;
    0 as i32
}

// source line 2222
unsafe extern "C" fn __qseecom_listener_has_sent_rsp(mut data: *mut qseecom_dev_handle, mut ptr_svc: *mut qseecom_registered_listener_list) -> i32 {
    let mut ret: i32 = (((((qseecom).send_resp_flag) != ((0 as i32)))) as i32);
    return (((((((ret) != 0) || (((*(data)).abort) != 0))) || (((*(ptr_svc)).abort) != 0))) as i32);
}

// source line 2231
unsafe extern "C" fn __qseecom_reentrancy_listener_has_sent_rsp(mut data: *mut qseecom_dev_handle, mut ptr_svc: *mut qseecom_registered_listener_list) -> i32 {
    let mut ret: i32 = (((((*(ptr_svc)).send_resp_flag) != ((0 as i32)))) as i32);
    return (((((((ret) != 0) || (((*(data)).abort) != 0))) || (((*(ptr_svc)).abort) != 0))) as i32);
}

// source line 2241
unsafe extern "C" fn __qseecom_clean_listener_sglistinfo(mut ptr_svc: *mut qseecom_registered_listener_list) {
    if ((*(ptr_svc)).sglist_cnt) != 0 {
        memset((((*(ptr_svc)).sglistinfo_ptr) as *mut core::ffi::c_void), (0 as i32), (32 as u64));
        (*(ptr_svc)).sglist_cnt = (0 as u32);
    }
}

// source line 2251
unsafe extern "C" fn __qseecom_process_incomplete_cmd(mut data: *mut qseecom_dev_handle, mut resp: *mut qseecom_command_scm_resp) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut lstnr: u32 = 0 as u32;
    let mut send_data_rsp: qseecom_client_listener_data_irsp = core::mem::zeroed::<qseecom_client_listener_data_irsp>();
    let mut send_data_rsp_64bit: qseecom_client_listener_data_64bit_irsp = core::mem::zeroed::<qseecom_client_listener_data_64bit_irsp>();
    let mut ptr_svc: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut new_sigset: sigset_t = core::mem::zeroed::<sigset_t>();
    let mut status: u32 = 0 as u32;
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    let mut table: *mut sglist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sglist_info);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __ret__2: i32 = 0 as i32;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                rc = (0 as i32);
                send_data_rsp = { let mut __init: qseecom_client_listener_data_irsp = core::mem::zeroed();
__init.qsee_cmd_id = (0 as u32);
__init };
                send_data_rsp_64bit = { let mut __init: qseecom_client_listener_data_64bit_irsp = core::mem::zeroed();
__init.qsee_cmd_id = (0 as u32);
__init };
                ptr_svc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
                cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sglist_info);
                { let __lp = ((&raw mut (qseecom).app_block_ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) == ((1 as u32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                lstnr = core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32);
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                {
                    ptr_svc = { {
}
((((((((*((((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_listener_list) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_listener_list = { {
}
(((((((((*(ptr_svc)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_listener_list) }; ptr_svc = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(ptr_svc)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        if ((((*(ptr_svc)).svc).listener_id) == (lstnr)) {
                            (*(ptr_svc)).listener_in_use = ((1 as i32)) != 0;
                            (*(ptr_svc)).rcv_req_flag = (1 as i32);
                            ret = qseecom_dmabuf_cache_operations((*(ptr_svc)).dmabuf, (((1 as i32)) as u32));
                            if (ret) != 0 {
                                rc = ((22 as i32)).wrapping_neg();
                                status = (4294967295 as u32);
                                __kforge_lbl = 2; continue '__kforge_sm;
                            }
                            __wake_up((((&raw mut (*(ptr_svc)).rcv_req_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            break '__kf_loop_1;
                        }
                    }
                }
                if ((ptr_svc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Listener Svc %d does not exist\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_incomplete_cmd\0".as_ptr()) as *const u8), lstnr) };
                    rc = ((22 as i32)).wrapping_neg();
                    status = (4294967295 as u32);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(!((*(ptr_svc)).dmabuf).is_null())) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Client dmabuf is not initialized\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_incomplete_cmd\0".as_ptr()) as *const u8)) };
                    rc = ((22 as i32)).wrapping_neg();
                    status = (4294967295 as u32);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((((*(ptr_svc)).svc).listener_id) != (lstnr)) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Service %d does not exist\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_incomplete_cmd\0".as_ptr()) as *const u8), lstnr) };
                    rc = ((512 as i32)).wrapping_neg();
                    ptr_svc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
                    status = (4294967295 as u32);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((*(ptr_svc)).abort) == ((1 as i32))) {
                    (0 as i32);
                    rc = ((19 as i32)).wrapping_neg();
                    status = (4294967295 as u32);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (0 as i32);
                sigfillset((((&raw mut (new_sigset))) as *mut sigset_t));
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                '__kf_loop_2: loop {
                    '__kf_dw_2: {
                        if (((!(((qseecom).qsee_reentrancy_support) != 0))) && ((!(({ let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((__qseecom_listener_has_sent_rsp(data, ptr_svc)) != 0)) {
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
    '__kf_loop_203: loop {
        __int = prepare_to_wait_event((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (__qseecom_listener_has_sent_rsp(data, ptr_svc)) != 0 {
            break '__kf_loop_203;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (__qseecom_listener_has_sent_rsp(data, ptr_svc)) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret }) != 0)))) {
                            break '__kf_loop_2;
                        }
                        if ((((qseecom).qsee_reentrancy_support) != 0) && ((!(({ let mut __ret__2: i32 = (0 as i32);
{
    {
    }
}
if (!((__qseecom_reentrancy_listener_has_sent_rsp(data, ptr_svc)) != 0)) {
    __ret__2 = (({ let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_203: loop {
        __int__5 = prepare_to_wait_event((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if (__qseecom_reentrancy_listener_has_sent_rsp(data, ptr_svc)) != 0 {
            break '__kf_loop_203;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (__qseecom_reentrancy_listener_has_sent_rsp(data, ptr_svc)) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 }) as i32);
}
__ret__2 }) != 0)))) {
                            break '__kf_loop_2;
                        }
                    }
                    if !(((1 as i32)) != 0) { break '__kf_loop_2; }
                }
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                if ((((*(data)).abort) != 0) || (((*(ptr_svc)).abort) != 0)) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Abort clnt %d waiting on lstnr svc %d, ret %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_incomplete_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), lstnr, ret) };
                    rc = ((19 as i32)).wrapping_neg();
                    status = (4294967295 as u32);
                } else {
                    status = (0 as u32);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: err_resp
            2 => {
                (qseecom).send_resp_flag = (0 as i32);
                if !(ptr_svc).is_null() {
                    (*(ptr_svc)).send_resp_flag = (0 as i32);
                    table = (*(ptr_svc)).sglistinfo_ptr;
                }
                if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (send_data_rsp).listener_id)) as *mut u32, lstnr);
                    core::ptr::write_unaligned(((&raw mut (send_data_rsp).status)) as *mut u32, status);
                    if !(table).is_null() {
                        core::ptr::write_unaligned(((&raw mut (send_data_rsp).sglistinfo_ptr)) as *mut u32, ((virt_to_phys(((table) as *const core::ffi::c_void))) as u32));
                        core::ptr::write_unaligned(((&raw mut (send_data_rsp).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
                        qtee_shmbridge_flush_shm_buf((((&raw mut (*(ptr_svc)).sglistinfo_shm)) as *mut qtee_shm));
                    }
                    cmd_buf = (((((&raw mut (send_data_rsp))) as *mut qseecom_client_listener_data_irsp)) as *mut core::ffi::c_void);
                    cmd_len = (20u64);
                } else {
                    core::ptr::write_unaligned(((&raw mut (send_data_rsp_64bit).listener_id)) as *mut u32, lstnr);
                    core::ptr::write_unaligned(((&raw mut (send_data_rsp_64bit).status)) as *mut u32, status);
                    if !(table).is_null() {
                        core::ptr::write_unaligned(((&raw mut (send_data_rsp_64bit).sglistinfo_ptr)) as *mut u64, virt_to_phys(((table) as *const core::ffi::c_void)));
                        core::ptr::write_unaligned(((&raw mut (send_data_rsp_64bit).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
                        qtee_shmbridge_flush_shm_buf((((&raw mut (*(ptr_svc)).sglistinfo_shm)) as *mut qtee_shm));
                    }
                    cmd_buf = (((((&raw mut (send_data_rsp_64bit))) as *mut qseecom_client_listener_data_64bit_irsp)) as *mut core::ffi::c_void);
                    cmd_len = (24u64);
                }
                if (((!((qseecom).whitelist_support))) || (((table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sglist_info))))) {
                    (*(((cmd_buf) as *mut u32))) = (7 as u32);
                } else {
                    (*(((cmd_buf) as *mut u32))) = (31 as u32);
                }
                if ((((lstnr) == ((((8192 as i32)) as u32)))) || (((lstnr) == ((((12288 as i32)) as u32))))) {
                    ret = __qseecom_enable_clk((0 as u32));
                    if (ret) != 0 {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                if !(ptr_svc).is_null() {
                    ret = qseecom_dmabuf_cache_operations((*(ptr_svc)).dmabuf, (0 as u32));
                    if (ret) != 0 {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, ((resp) as *mut core::ffi::c_void), (12u64));
                    (*(ptr_svc)).listener_in_use = ((0 as i32)) != 0;
                    __qseecom_clean_listener_sglistinfo(ptr_svc);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call() failed with err: %d (app_id = %d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_incomplete_cmd\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                } else {
                    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, ((resp) as *mut core::ffi::c_void), (12u64));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call() failed with err: %d (app_id = %d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_incomplete_cmd\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                (0 as i32);
                if ((((core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) != ((0 as u32)))) && (((core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) != ((1 as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: fail:resp res= %d,app_id = %d,lstr = %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_incomplete_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), lstnr) };
                    ret = ((22 as i32)).wrapping_neg();
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: exit
            3 => {
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                if ((((lstnr) == ((((8192 as i32)) as u32)))) || (((lstnr) == ((((12288 as i32)) as u32))))) {
                    __qseecom_disable_clk((0 as u32));
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            4 => {
                { let __lp = ((&raw mut (qseecom).app_block_ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                __wake_up((((&raw mut (qseecom).app_block_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (rc) != 0 {
                    return rc;
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2453
unsafe extern "C" fn __qseecom_process_reentrancy_blocked_on_listener(mut resp: *mut qseecom_command_scm_resp, mut ptr_app: *mut qseecom_registered_app_list, mut data: *mut qseecom_dev_handle) -> i32 {
    let mut list_ptr: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut ret: i32 = 0 as i32;
    let mut ireq: qseecom_continue_blocked_request_ireq = core::mem::zeroed::<qseecom_continue_blocked_request_ireq>();
    let mut continue_resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut session_id: u32 = 0 as u32;
    let mut new_sigset: sigset_t = core::mem::zeroed::<sigset_t>();
    let mut flags: u64 = 0 as u64;
    let mut found_app: bool = false;
    let mut dummy_app_entry: qseecom_registered_app_list = core::mem::zeroed::<qseecom_registered_app_list>();
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                found_app = ((0 as i32)) != 0;
                dummy_app_entry = { let mut __init: qseecom_registered_app_list = core::mem::zeroed();
__init.list.next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
__init };
                if (((!(!(resp).is_null()))) || ((!(!(data).is_null())))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: invalid resp or data pointer\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy_blocked_on_listener\0".as_ptr()) as *const u8)) };
                    ret = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (!(!(ptr_app).is_null())) {
                    if (((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).from_smcinvoke)) as *const bool)) as i32)) != 0) || ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).from_loadapp)) as *const bool)) as i32)) != 0)) {
                        (0 as i32);
                        ptr_app = (((&raw mut (dummy_app_entry))) as *mut qseecom_registered_app_list);
                        (*(ptr_app)).app_id = core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32);
                    } else {
                        {
                            {
                                (1 as i32);
                                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
                            }
                            {
                            }
                            {
                            }
                        }
                        {
                            ptr_app = { {
}
((((((((*((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) };
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_app_list = { {
}
(((((((((*(ptr_app)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) }; ptr_app = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(ptr_app)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                                if (((((*(ptr_app)).app_id) == (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)))) && ((!((strcmp((((((&raw mut (*(ptr_app)).app_name)) as *mut u8)) as *const u8), (((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *const u8))) != 0)))) {
                                    found_app = ((1 as i32)) != 0;
                                    break '__kf_loop_1;
                                }
                            }
                        }
                        spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
                        if (!(found_app)) {
                            { {
}
_printk(((b"\x013QSEECOM: %s: app_id %d (%s) is not found\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy_blocked_on_listener\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) };
                            ret = ((2 as i32)).wrapping_neg();
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                }
                '__kf_loop_2: loop {
                    '__kf_dw_2: {
                        session_id = core::ptr::read_unaligned(((&raw mut (*(resp)).resp_type)) as *const u32);
                        mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                        list_ptr = __qseecom_find_svc(((core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32)) as i32));
                        if (!(!(list_ptr).is_null())) {
                            { {
}
_printk(((b"\x013QSEECOM: %s: Invalid listener ID %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy_blocked_on_listener\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32)) };
                            ret = ((61 as i32)).wrapping_neg();
                            mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        (*(ptr_app)).blocked_on_listener_id = core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32);
                        { {
}
_printk(((b"\x014QSEECOM: %s: Lsntr %d in_use %d, block session(%d) app(%d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy_blocked_on_listener\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32), (((*(list_ptr)).listener_in_use) as i32), session_id, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                        sigfillset((((&raw mut (new_sigset))) as *mut sigset_t));
                        '__kf_loop_3: loop {
                            '__kf_dw_3: {
                                { let __lp = ((&raw mut (qseecom).app_block_ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                (*(ptr_app)).app_blocked = ((1 as i32)) != 0;
                                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((!((*(list_ptr)).listener_in_use)))) {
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
    '__kf_loop_204: loop {
        __int = prepare_to_wait_event((((&raw mut (*(list_ptr)).listener_block_app_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (!((*(list_ptr)).listener_in_use)) {
            break '__kf_loop_204;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (!((*(list_ptr)).listener_in_use)) {
            break '__kf_loop_204;
        }
    }
}
finish_wait((((&raw mut (*(list_ptr)).listener_block_app_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                                (*(ptr_app)).app_blocked = ((0 as i32)) != 0;
                                { let __lp = ((&raw mut (qseecom).app_block_ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                            }
                            if !((*(list_ptr)).listener_in_use) { break '__kf_loop_3; }
                        }
                        (*(ptr_app)).blocked_on_listener_id = (0 as u32);
                        { {
}
_printk(((b"\x014QSEECOM: %s: Lsntr %d is available, unblock session(%d) app(%d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy_blocked_on_listener\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32), session_id, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                        core::ptr::write_unaligned(((&raw mut (ireq).qsee_cmd_id)) as *mut u32, (26 as u32));
                        if (qseecom).smcinvoke_support {
                            core::ptr::write_unaligned(((&raw mut (ireq).app_or_session_id)) as *mut u32, session_id);
                        } else {
                            core::ptr::write_unaligned(((&raw mut (ireq).app_or_session_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32));
                        }
                        ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (ireq))) as *mut qseecom_continue_blocked_request_ireq)) as *const core::ffi::c_void), (8u64), (((((&raw mut (continue_resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
                        if (((ret) != 0) && (((((qseecom).smcinvoke_support) as i32)) != 0)) {
                            { {
}
_printk(((b"\x014QSEECOM: %s: falling back to legacy method\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy_blocked_on_listener\0".as_ptr()) as *const u8)) };
                            (qseecom).smcinvoke_support = ((0 as i32)) != 0;
                            core::ptr::write_unaligned(((&raw mut (ireq).app_or_session_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32));
                            ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (ireq))) as *mut qseecom_continue_blocked_request_ireq)) as *const core::ffi::c_void), (8u64), (((((&raw mut (continue_resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
                            (qseecom).smcinvoke_support = ((1 as i32)) != 0;
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013QSEECOM: %s: unblock app %d or session %d fail\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy_blocked_on_listener\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), session_id) };
                                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                        }
                        mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                        core::ptr::write_unaligned(((&raw mut (*(resp)).result)) as *mut u32, core::ptr::read_unaligned(((&raw mut (continue_resp).result)) as *const u32));
                        core::ptr::write_unaligned(((&raw mut (*(resp)).resp_type)) as *mut u32, core::ptr::read_unaligned(((&raw mut (continue_resp).resp_type)) as *const u32));
                        core::ptr::write_unaligned(((&raw mut (*(resp)).data)) as *mut u32, core::ptr::read_unaligned(((&raw mut (continue_resp).data)) as *const u32));
                        { {
}
_printk(((b"\x013QSEECOM: %s: unblock resp = %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy_blocked_on_listener\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) };
                    }
                    if !(((core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) == ((2 as u32)))) { break '__kf_loop_2; }
                }
                if ((core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) != ((1 as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Unexpected unblock resp %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy_blocked_on_listener\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) };
                    ret = ((22 as i32)).wrapping_neg();
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2583
unsafe extern "C" fn __qseecom_reentrancy_process_incomplete_cmd(mut data: *mut qseecom_dev_handle, mut resp: *mut qseecom_command_scm_resp) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut lstnr: u32 = 0 as u32;
    let mut send_data_rsp: qseecom_client_listener_data_irsp = core::mem::zeroed::<qseecom_client_listener_data_irsp>();
    let mut send_data_rsp_64bit: qseecom_client_listener_data_64bit_irsp = core::mem::zeroed::<qseecom_client_listener_data_64bit_irsp>();
    let mut ptr_svc: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut new_sigset: sigset_t = core::mem::zeroed::<sigset_t>();
    let mut status: u32 = 0 as u32;
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    let mut table: *mut sglist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sglist_info);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                rc = (0 as i32);
                send_data_rsp = { let mut __init: qseecom_client_listener_data_irsp = core::mem::zeroed();
__init.qsee_cmd_id = (0 as u32);
__init };
                send_data_rsp_64bit = { let mut __init: qseecom_client_listener_data_64bit_irsp = core::mem::zeroed();
__init.qsee_cmd_id = (0 as u32);
__init };
                ptr_svc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
                cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sglist_info);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((((ret) == ((0 as i32)))) && (((core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) == ((1 as u32))))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                lstnr = core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32);
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                {
                    ptr_svc = { {
}
((((((((*((((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_listener_list) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_listener_list = { {
}
(((((((((*(ptr_svc)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_listener_list) }; ptr_svc = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(ptr_svc)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        if ((((*(ptr_svc)).svc).listener_id) == (lstnr)) {
                            (*(ptr_svc)).listener_in_use = ((1 as i32)) != 0;
                            (*(ptr_svc)).rcv_req_flag = (1 as i32);
                            ret = qseecom_dmabuf_cache_operations((*(ptr_svc)).dmabuf, (((1 as i32)) as u32));
                            if (ret) != 0 {
                                rc = ((22 as i32)).wrapping_neg();
                                status = (4294967295 as u32);
                                __kforge_lbl = 2; continue '__kforge_sm;
                            }
                            __wake_up((((&raw mut (*(ptr_svc)).rcv_req_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            break '__kf_loop_1;
                        }
                    }
                }
                if ((ptr_svc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Listener Svc %d does not exist\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), lstnr) };
                    rc = ((22 as i32)).wrapping_neg();
                    status = (4294967295 as u32);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(!((*(ptr_svc)).dmabuf).is_null())) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Client dmabuf is not initialized\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8)) };
                    rc = ((22 as i32)).wrapping_neg();
                    status = (4294967295 as u32);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((((*(ptr_svc)).svc).listener_id) != (lstnr)) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Service %d does not exist\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), lstnr) };
                    rc = ((512 as i32)).wrapping_neg();
                    ptr_svc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
                    table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sglist_info);
                    status = (4294967295 as u32);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((*(ptr_svc)).abort) == ((1 as i32))) {
                    (0 as i32);
                    rc = ((19 as i32)).wrapping_neg();
                    status = (4294967295 as u32);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (0 as i32);
                sigfillset((((&raw mut (new_sigset))) as *mut sigset_t));
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                '__kf_loop_2: loop {
                    '__kf_dw_2: {
                        if (!(({ let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((__qseecom_reentrancy_listener_has_sent_rsp(data, ptr_svc)) != 0)) {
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
    '__kf_loop_203: loop {
        __int = prepare_to_wait_event((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (__qseecom_reentrancy_listener_has_sent_rsp(data, ptr_svc)) != 0 {
            break '__kf_loop_203;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (__qseecom_reentrancy_listener_has_sent_rsp(data, ptr_svc)) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret }) != 0)) {
                            break '__kf_loop_2;
                        }
                    }
                    if !(((1 as i32)) != 0) { break '__kf_loop_2; }
                }
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                (*(ptr_svc)).send_resp_flag = (0 as i32);
                (qseecom).send_resp_flag = (0 as i32);
                if ((((*(data)).abort) != 0) || (((*(ptr_svc)).abort) != 0)) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Abort clnt %d waiting on lstnr svc %d, ret %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), lstnr, ret) };
                    rc = ((19 as i32)).wrapping_neg();
                    status = (4294967295 as u32);
                } else {
                    status = (0 as u32);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: err_resp
            2 => {
                if !(ptr_svc).is_null() {
                    table = (*(ptr_svc)).sglistinfo_ptr;
                }
                if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (send_data_rsp).listener_id)) as *mut u32, lstnr);
                    core::ptr::write_unaligned(((&raw mut (send_data_rsp).status)) as *mut u32, status);
                    if !(table).is_null() {
                        core::ptr::write_unaligned(((&raw mut (send_data_rsp).sglistinfo_ptr)) as *mut u32, ((virt_to_phys(((table) as *const core::ffi::c_void))) as u32));
                        core::ptr::write_unaligned(((&raw mut (send_data_rsp).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
                        qtee_shmbridge_flush_shm_buf((((&raw mut (*(ptr_svc)).sglistinfo_shm)) as *mut qtee_shm));
                    }
                    cmd_buf = (((((&raw mut (send_data_rsp))) as *mut qseecom_client_listener_data_irsp)) as *mut core::ffi::c_void);
                    cmd_len = (20u64);
                } else {
                    core::ptr::write_unaligned(((&raw mut (send_data_rsp_64bit).listener_id)) as *mut u32, lstnr);
                    core::ptr::write_unaligned(((&raw mut (send_data_rsp_64bit).status)) as *mut u32, status);
                    if !(table).is_null() {
                        core::ptr::write_unaligned(((&raw mut (send_data_rsp_64bit).sglistinfo_ptr)) as *mut u64, virt_to_phys(((table) as *const core::ffi::c_void)));
                        core::ptr::write_unaligned(((&raw mut (send_data_rsp_64bit).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
                        qtee_shmbridge_flush_shm_buf((((&raw mut (*(ptr_svc)).sglistinfo_shm)) as *mut qtee_shm));
                    }
                    cmd_buf = (((((&raw mut (send_data_rsp_64bit))) as *mut qseecom_client_listener_data_64bit_irsp)) as *mut core::ffi::c_void);
                    cmd_len = (24u64);
                }
                if (((!((qseecom).whitelist_support))) || (((table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sglist_info))))) {
                    (*(((cmd_buf) as *mut u32))) = (7 as u32);
                } else {
                    (*(((cmd_buf) as *mut u32))) = (31 as u32);
                }
                if ((lstnr) == ((((8192 as i32)) as u32))) {
                    ret = __qseecom_enable_clk((0 as u32));
                    if (ret) != 0 {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                if !(ptr_svc).is_null() {
                    ret = qseecom_dmabuf_cache_operations((*(ptr_svc)).dmabuf, (0 as u32));
                    if (ret) != 0 {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, ((resp) as *mut core::ffi::c_void), (12u64));
                    (*(ptr_svc)).listener_in_use = ((0 as i32)) != 0;
                    __qseecom_clean_listener_sglistinfo(ptr_svc);
                    __wake_up((((&raw mut (*(ptr_svc)).listener_block_app_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call() failed with err: %d (app_id = %d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                } else {
                    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, ((resp) as *mut core::ffi::c_void), (12u64));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call() failed with err: %d (app_id = %d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                let __kf_sw_s_3: usize = match ((core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) as i128) {
                    2 => 0,
                    0 => 1,
                    1 => 2,
                    3 => 3,
                    _ => 4,
                };
                '__kf_sw_3: {
                    if __kf_sw_s_3 <= 0 {
                        { {
}
_printk(((b"\x014QSEECOM: %s: send lsr %d rsp, but app %d block on lsr %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), lstnr, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32)) };
                        if ((lstnr) == (core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32))) {
                            { {
}
_printk(((b"\x013QSEECOM: %s: lstnr %d should not be blocked!\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), lstnr) };
                            ret = ((22 as i32)).wrapping_neg();
                            __kforge_lbl = 3; continue '__kforge_sm;
                        }
                        mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                        ret = __qseecom_process_reentrancy_blocked_on_listener(resp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list), data);
                        mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013QSEECOM: %s: failed to process App(%d) %s blocked on listener %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32)) };
                            __kforge_lbl = 3; continue '__kforge_sm;
                        }
                    }
                    if __kf_sw_s_3 <= 1 {
                        break '__kf_sw_3;
                    }
                    if __kf_sw_s_3 <= 2 {
                        break '__kf_sw_3;
                    }
                    if __kf_sw_s_3 <= 3 {
                        { {
}
_printk(((b"\x014QSEECOM: %s: get cback req app_id = %d, resp->data = %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32)) };
                        core::ptr::write_unaligned(((&raw mut (*(resp)).resp_type)) as *mut u32, (((3 as i32)) as u32));
                        break '__kf_sw_3;
                    }
                    if __kf_sw_s_3 <= 4 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: fail:resp res= %d,app_id = %d,lstr = %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_reentrancy_process_incomplete_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), lstnr) };
                        ret = ((22 as i32)).wrapping_neg();
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: exit
            3 => {
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                if ((lstnr) == ((((8192 as i32)) as u32))) {
                    __qseecom_disable_clk((0 as u32));
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            4 => {
                if (rc) != 0 {
                    return rc;
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2810
unsafe extern "C" fn __qseecom_reentrancy_check_if_no_app_blocked(mut smc_id: u32) {
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (((((((qseecom).qsee_reentrancy_support) > ((0 as u32)))) && ((((qseecom).qsee_reentrancy_support) < ((((3 as i32)) as u32)))))) && (((if ((((((((smc_id) & ((1056964608 as u32)))) >> (((24 as i32)) as u32))) >= ((((50 as i32)) as u32)))) && (((((((smc_id) & ((1056964608 as u32)))) >> (((24 as i32)) as u32))) <= ((((63 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0)) {
                    '__kf_loop_1: while (((qseecom).app_block_ref_cnt) > ((0 as u32))) {
                        mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                        { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((!(((qseecom).app_block_ref_cnt) != 0)))) {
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
        __int = prepare_to_wait_event((((&raw mut (qseecom).app_block_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (!(((qseecom).app_block_ref_cnt) != 0)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (!(((qseecom).app_block_ref_cnt) != 0)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (qseecom).app_block_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                        mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                    }
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2830
unsafe extern "C" fn __qseecom_reentrancy_check_if_this_app_blocked(mut ptr_app: *mut qseecom_registered_app_list) {
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if ((qseecom).qsee_reentrancy_support) != 0 {
                    { let __lp = ((&raw mut (*(ptr_app)).check_block)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    '__kf_loop_1: while ((((((*(ptr_app)).app_blocked) as i32)) != 0) || ((((qseecom).app_block_ref_cnt) > ((((1 as i32)) as u32))))) {
                        mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                        { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((((!((*(ptr_app)).app_blocked))) && ((((qseecom).app_block_ref_cnt) <= ((((1 as i32)) as u32))))))) {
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
        __int = prepare_to_wait_event((((&raw mut (qseecom).app_block_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (((!((*(ptr_app)).app_blocked))) && ((((qseecom).app_block_ref_cnt) <= ((((1 as i32)) as u32))))) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (((!((*(ptr_app)).app_blocked))) && ((((qseecom).app_block_ref_cnt) <= ((((1 as i32)) as u32))))) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (qseecom).app_block_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                        mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                    }
                    { let __lp = ((&raw mut (*(ptr_app)).check_block)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2847
unsafe extern "C" fn __qseecom_check_app_exists(mut req: qseecom_check_app_ireq, mut app_id: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut found_app: bool = ((0 as i32)) != 0;
    let mut entry: *mut qseecom_registered_app_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
    let mut flags: u64 = (0 as u64);
    if (!(!(app_id).is_null())) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Null pointer to app_id\n\0".as_ptr()) as *const u8), ((b"__qseecom_check_app_exists\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(app_id)) = (0 as u32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        entry = { {
}
((((((((*((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_app_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut (*(entry)).app_name)) as *mut u8)) as *const u8), (((((&raw mut (req).app_name)) as *mut u8)) as *const u8))) != 0)) {
                found_app = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
    if found_app {
        (0 as i32);
        (*(app_id)) = (*(entry)).app_id;
        return (0 as i32);
    }
    memset((((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (0 as i32), (12u64));
    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (req))) as *mut qseecom_check_app_ireq)) as *const core::ffi::c_void), (68u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call to check if app is already loaded failed\n\0".as_ptr()) as *const u8), ((b"__qseecom_check_app_exists\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((4294967295 as u32))) {
        return (0 as i32);
    }
    match ((core::ptr::read_unaligned(((&raw mut (resp).resp_type)) as *const u32)) as i128) {
        60930 => '__kf_sw_2: {
            { {
}
_printk(((b"\x013QSEECOM: %s: resp type is of listener type instead of app\n\0".as_ptr()) as *const u8), ((b"__qseecom_check_app_exists\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        },
        60929 => '__kf_sw_2: {
            (*(app_id)) = core::ptr::read_unaligned(((&raw mut (resp).data)) as *const u32);
            return (0 as i32);
        },
        _ => '__kf_sw_2: {
            { {
}
_printk(((b"\x013QSEECOM: %s: invalid resp type (%d) from qsee\n\0".as_ptr()) as *const u8), ((b"__qseecom_check_app_exists\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).resp_type)) as *const u32)) };
            return ((19 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2907
unsafe extern "C" fn qseecom_load_app(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut entry: *mut qseecom_registered_app_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
    let mut flags: u64 = 0 as u64;
    let mut app_id: u32 = 0 as u32;
    let mut load_img_req: qseecom_load_img_req = core::mem::zeroed::<qseecom_load_img_req>();
    let mut ret: i32 = 0 as i32;
    let mut pa: u64 = 0 as u64;
    let mut vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut sgt: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut len: u64 = 0 as u64;
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut req: qseecom_check_app_ireq = core::mem::zeroed::<qseecom_check_app_ireq>();
    let mut load_req: qseecom_load_app_ireq = core::mem::zeroed::<qseecom_load_app_ireq>();
    let mut load_req_64bit: qseecom_load_app_64bit_ireq = core::mem::zeroed::<qseecom_load_app_64bit_ireq>();
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    let mut first_time: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_enable_clk_err: {
        '__lbl_checkapp_err: {
            '__lbl_loadapp_err: {
                entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
                flags = (0 as u64);
                app_id = (0 as u32);
                ret = (0 as i32);
                pa = (0 as u64);
                vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                first_time = ((0 as i32)) != 0;
                {
                    ret = ((copy_from_user((((((&raw mut (load_img_req))) as *mut qseecom_load_img_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (84u64))) as i32);
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8)) };
                    return ((14 as i32)).wrapping_neg();
                }
                if (((qseecom).qsee_version) > ((((4194304 as i32)) as u32))) {
                    if (((!(((((((qseecom).commonlib_loaded) as i32)) != 0) || (((((qseecom).commonlib_loaded_by_hostvm) as i32)) != 0))))) && ((((load_img_req).app_arch) == ((((1 as i32)) as u32))))) {
                        ret = qseecom_load_commonlib_image(data, ((b"cmnlib\0".as_ptr()) as *mut u8));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013QSEECOM: %s: failed to load cmnlib\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8)) };
                            return ((5 as i32)).wrapping_neg();
                        }
                        (qseecom).commonlib_loaded = ((1 as i32)) != 0;
                        (0 as i32);
                    }
                    if (((!(((((((qseecom).commonlib64_loaded) as i32)) != 0) || (((((qseecom).commonlib_loaded_by_hostvm) as i32)) != 0))))) && ((((load_img_req).app_arch) == ((((2 as i32)) as u32))))) {
                        ret = qseecom_load_commonlib_image(data, ((b"cmnlib64\0".as_ptr()) as *mut u8));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013QSEECOM: %s: failed to load cmnlib64\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8)) };
                            return ((5 as i32)).wrapping_neg();
                        }
                        (qseecom).commonlib64_loaded = ((1 as i32)) != 0;
                        (0 as i32);
                    }
                }
                if (qseecom).support_bus_scaling {
                    mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                    ret = __qseecom_register_bus_bandwidth_needs(data, (((2 as i32)) as u32));
                    mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                    if (ret) != 0 {
                        return ret;
                    }
                }
                ret = __qseecom_enable_clk_scale_up(data);
                if (ret) != 0 {
                    break '__lbl_enable_clk_err;
                }
                core::ptr::write_unaligned(((&raw mut (req).qsee_cmd_id)) as *mut u32, (3 as u32));
                (*((((&raw mut (load_img_req).img_name)) as *mut u8)).wrapping_offset(((63 as i32)) as isize)) = (0 as u8);
                sized_strscpy((((&raw mut (req).app_name)) as *mut u8), (((((&raw mut (load_img_req).img_name)) as *mut u8)) as *const u8), (((64 as i32)) as u64));
                ret = __qseecom_check_app_exists(req, (((&raw mut (app_id))) as *mut u32));
                if ((ret) < ((0 as i32))) {
                    break '__lbl_checkapp_err;
                }
                if (app_id) != 0 {
                    { {
}
_printk(((b"\x016QSEECOM: %s: App id %d (%s) already exists\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), app_id, (((&raw mut (req).app_name)) as *mut u8)) };
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    {
                        entry = { {
}
((((((((*((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_app_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) }; entry = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                            if (((*(entry)).app_id) == (app_id)) {
                                if (((*(entry)).ref_cnt) == ((!((0 as u32))))) {
                                    { {
}
_printk(((b"\x013QSEECOM: %s: App %d (%s) ref_cnt overflow\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), app_id, (((&raw mut (req).app_name)) as *mut u8)) };
                                    ret = ((22 as i32)).wrapping_neg();
                                    break '__lbl_loadapp_err;
                                }
                                { let __lp = ((&raw mut (*(entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                break '__kf_loop_1;
                            }
                        }
                    }
                    spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
                    ret = (0 as i32);
                } else {
                    first_time = ((1 as i32)) != 0;
                    { {
}
_printk(((b"\x016QSEECOM: %s: App (%s) does'nt exist, loading apps for first time\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), (((&raw mut (load_img_req).img_name)) as *mut u8)) };
                    ret = qseecom_vaddr_map((load_img_req).ifd_data_fd, (((&raw mut (pa))) as *mut u64), (((&raw mut (vaddr))) as *mut *mut core::ffi::c_void), (((&raw mut (sgt))) as *mut *mut sg_table), (((&raw mut (attach))) as *mut *mut dma_buf_attachment), (((&raw mut (len))) as *mut u64), (((&raw mut (dmabuf))) as *mut *mut dma_buf));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Ion client could not retrieve the handle\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8)) };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_loadapp_err;
                    }
                    if (((((((load_img_req).mdt_len) as u64)) > (len))) || ((((((load_img_req).img_len) as u64)) > (len)))) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: ion len %zu is smaller than mdt_len %u or img_len %u\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), len, (load_img_req).mdt_len, (load_img_req).img_len) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_loadapp_err;
                    }
                    if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                        core::ptr::write_unaligned(((&raw mut (load_req).qsee_cmd_id)) as *mut u32, (1 as u32));
                        core::ptr::write_unaligned(((&raw mut (load_req).mdt_len)) as *mut u32, (load_img_req).mdt_len);
                        core::ptr::write_unaligned(((&raw mut (load_req).img_len)) as *mut u32, (load_img_req).img_len);
                        sized_strscpy((((&raw mut (load_req).app_name)) as *mut u8), (((((&raw mut (load_img_req).img_name)) as *mut u8)) as *const u8), (((64 as i32)) as u64));
                        core::ptr::write_unaligned(((&raw mut (load_req).phy_addr)) as *mut u32, ((pa) as u32));
                        cmd_buf = (((((&raw mut (load_req))) as *mut qseecom_load_app_ireq)) as *mut core::ffi::c_void);
                        cmd_len = (80u64);
                    } else {
                        core::ptr::write_unaligned(((&raw mut (load_req_64bit).qsee_cmd_id)) as *mut u32, (1 as u32));
                        core::ptr::write_unaligned(((&raw mut (load_req_64bit).mdt_len)) as *mut u32, (load_img_req).mdt_len);
                        core::ptr::write_unaligned(((&raw mut (load_req_64bit).img_len)) as *mut u32, (load_img_req).img_len);
                        sized_strscpy((((&raw mut (load_req_64bit).app_name)) as *mut u8), (((((&raw mut (load_img_req).img_name)) as *mut u8)) as *const u8), (((64 as i32)) as u64));
                        core::ptr::write_unaligned(((&raw mut (load_req_64bit).phy_addr)) as *mut u64, pa);
                        cmd_buf = (((((&raw mut (load_req_64bit))) as *mut qseecom_load_app_64bit_ireq)) as *mut core::ffi::c_void);
                        cmd_len = (84u64);
                    }
                    ret = qseecom_dmabuf_cache_operations(dmabuf, (0 as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), ret) };
                        break '__lbl_loadapp_err;
                    }
                    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call to load app failed\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8)) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_loadapp_err;
                    }
                    ret = qseecom_dmabuf_cache_operations(dmabuf, (((1 as i32)) as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), ret) };
                        break '__lbl_loadapp_err;
                    }
                    '__kf_loop_2: loop {
                        '__kf_dw_2: {
                            if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((4294967295 as u32))) {
                                { {
}
_printk(((b"\x013QSEECOM: %s: scm_call rsp.result is QSEOS_RESULT_FAILURE\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8)) };
                                ret = ((14 as i32)).wrapping_neg();
                                break '__lbl_loadapp_err;
                            }
                            if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((1 as u32))) {
                                ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                                if (ret) != 0 {
                                    { {
}
_printk(((b"\x013QSEECOM: %s: incomp_cmd err %d, %d, unload %d %s\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32), core::ptr::read_unaligned(((&raw mut (resp).data)) as *const u32), (((&raw mut (load_img_req).img_name)) as *mut u8)) };
                                    __qseecom_unload_app(data, core::ptr::read_unaligned(((&raw mut (resp).data)) as *const u32));
                                    ret = ((14 as i32)).wrapping_neg();
                                    break '__lbl_loadapp_err;
                                }
                            }
                            if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((2 as u32))) {
                                { {
}
_printk(((b"\x013QSEECOM: %s: load app blocked on listener\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8)) };
                                core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32));
                                core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).from_loadapp)) as *mut bool, ((1 as i32)) != 0);
                                ret = __qseecom_process_reentrancy_blocked_on_listener((((&raw mut (resp))) as *mut qseecom_command_scm_resp), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list), data);
                                if (ret) != 0 {
                                    { {
}
_printk(((b"\x013QSEECOM: %s: load app fail proc block on listener,ret :%d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), ret) };
                                    ret = ((14 as i32)).wrapping_neg();
                                    break '__lbl_loadapp_err;
                                }
                            }
                        }
                        if !(((((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((2 as u32)))) || (((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((1 as u32)))))) { break '__kf_loop_2; }
                    }
                    if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) != ((0 as u32))) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call failed resp.result unknown, %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_loadapp_err;
                    }
                    app_id = core::ptr::read_unaligned(((&raw mut (resp).data)) as *const u32);
                    entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qseecom_registered_app_list);
                    if (!(!(entry).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_loadapp_err;
                    }
                    (*(entry)).app_id = app_id;
                    (*(entry)).ref_cnt = (((1 as i32)) as u32);
                    (*(entry)).app_arch = (load_img_req).app_arch;
                    if (!((strcmp((((((&raw mut (load_img_req).img_name)) as *mut u8)) as *const u8), ((b"keymaste\0".as_ptr()) as *const u8))) != 0)) {
                        sized_strscpy((((&raw mut (*(entry)).app_name)) as *mut u8), ((b"keymaster\0".as_ptr()) as *const u8), (((64 as i32)) as u64));
                    } else {
                        sized_strscpy((((&raw mut (*(entry)).app_name)) as *mut u8), (((((&raw mut (load_img_req).img_name)) as *mut u8)) as *const u8), (((64 as i32)) as u64));
                    }
                    (*(entry)).app_blocked = ((0 as i32)) != 0;
                    (*(entry)).blocked_on_listener_id = (0 as u32);
                    (*(entry)).check_block = (0 as u32);
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    list_add_tail((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (qseecom).registered_app_list_head)) as *mut list_head));
                    spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
                    { {
}
_printk(((b"\x016QSEECOM: %s: App with id %u (%s) now loaded\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8), app_id, (((&raw mut (load_img_req).img_name)) as *mut u8)) };
                }
                core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *mut u32, app_id);
                core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *mut u32, (load_img_req).app_arch);
                if (!((strcmp((((((&raw mut (load_img_req).img_name)) as *mut u8)) as *const u8), ((b"keymaste\0".as_ptr()) as *const u8))) != 0)) {
                    sized_strscpy((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), ((b"keymaster\0".as_ptr()) as *const u8), (((64 as i32)) as u64));
                } else {
                    sized_strscpy((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), (((((&raw mut (load_img_req).img_name)) as *mut u8)) as *const u8), (((64 as i32)) as u64));
                }
                (load_img_req).app_id = app_id;
                {
                    ret = ((copy_to_user(argp, (((((&raw mut (load_img_req))) as *mut qseecom_load_img_req)) as *const core::ffi::c_void), (84u64))) as i32);
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: copy_to_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_load_app\0".as_ptr()) as *const u8)) };
                    ret = ((14 as i32)).wrapping_neg();
                    if first_time {
                        {
                            {
                                (1 as i32);
                                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
                            }
                            {
                            }
                            {
                            }
                        }
                        list_del((((&raw mut (*(entry)).list)) as *mut list_head));
                        spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
                        kfree_sensitive(((entry) as *const core::ffi::c_void));
                    }
                }
            } // label: loadapp_err
            if !(dmabuf).is_null() {
                qseecom_vaddr_unmap(vaddr, sgt, attach, dmabuf);
                {
                    sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                    attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                    dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                }
            }
        } // label: checkapp_err
        __qseecom_disable_clk_scale_down(data);
    } // label: enable_clk_err
    if (qseecom).support_bus_scaling {
        mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
        qseecom_unregister_bus_bandwidth_needs(data);
        mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
    }
    return ret;
    0 as i32
}

// source line 3184
unsafe extern "C" fn __qseecom_cleanup_app(mut data: *mut qseecom_dev_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                __wake_up((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if ((qseecom).qsee_reentrancy_support) != 0 {
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                }
                '__kf_loop_1: while ((atomic_read((((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t)) as *const atomic_t))) > ((1 as i32))) {
                    if ({ let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(((atomic_read((((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t)) as *const atomic_t))) <= ((1 as i32))))) {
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
        __int = prepare_to_wait_event((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ((atomic_read((((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t)) as *const atomic_t))) <= ((1 as i32))) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if ((atomic_read((((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t)) as *const atomic_t))) <= ((1 as i32))) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret }) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Interrupted from abort\n\0".as_ptr()) as *const u8), ((b"__qseecom_cleanup_app\0".as_ptr()) as *const u8)) };
                        ret = ((512 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                }
                if ((qseecom).qsee_reentrancy_support) != 0 {
                    mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3204
unsafe extern "C" fn __qseecom_unload_app(mut data: *mut qseecom_dev_handle, mut app_id: u32) -> i32 {
    let mut req: qseecom_unload_app_ireq = core::mem::zeroed::<qseecom_unload_app_ireq>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut ret: i32 = (0 as i32);
    core::ptr::write_unaligned(((&raw mut (req).qsee_cmd_id)) as *mut u32, (2 as u32));
    core::ptr::write_unaligned(((&raw mut (req).app_id)) as *mut u32, app_id);
    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (req))) as *mut qseecom_unload_app_ireq)) as *const core::ffi::c_void), (8u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call to unload app (id = %d) failed ret: %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_unload_app\0".as_ptr()) as *const u8), app_id, ret) };
        return ret;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            match ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i128) {
                0 => '__kf_sw_2: {
                    { {
}
_printk(((b"\x016QSEECOM: %s: App (%d) is unloaded\n\0".as_ptr()) as *const u8), ((b"__qseecom_unload_app\0".as_ptr()) as *const u8), app_id) };
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: unload app %d fail proc incom cmd: %d,%d,%d\n\0".as_ptr()) as *const u8), ((b"__qseecom_unload_app\0".as_ptr()) as *const u8), app_id, ret, core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32), core::ptr::read_unaligned(((&raw mut (resp).data)) as *const u32)) };
                    } else {
                        { {
}
_printk(((b"\x016QSEECOM: %s: App (%d) is unloaded\n\0".as_ptr()) as *const u8), ((b"__qseecom_unload_app\0".as_ptr()) as *const u8), app_id) };
                    }
                    break '__kf_sw_2;
                },
                4294967295 => '__kf_sw_2: {
                    { {
}
_printk(((b"\x013QSEECOM: %s: app (%d) unload_failed!!\n\0".as_ptr()) as *const u8), ((b"__qseecom_unload_app\0".as_ptr()) as *const u8), app_id) };
                    ret = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    { {
}
_printk(((b"\x013QSEECOM: %s: unload app (%d) blocked on listener\n\0".as_ptr()) as *const u8), ((b"__qseecom_unload_app\0".as_ptr()) as *const u8), app_id) };
                    ret = __qseecom_process_reentrancy_blocked_on_listener((((&raw mut (resp))) as *mut qseecom_command_scm_resp), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list), data);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: unload app fail proc block on listener cmd,ret :%d\n\0".as_ptr()) as *const u8), ((b"__qseecom_unload_app\0".as_ptr()) as *const u8), ret) };
                        ret = ((14 as i32)).wrapping_neg();
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { {
}
_printk(((b"\x013QSEECOM: %s: unload app %d get unknown resp.result %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_unload_app\0".as_ptr()) as *const u8), app_id, core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                    ret = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_2;
                },
            }
        }
        if !(((((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((1 as u32)))) || (((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((2 as u32)))))) { break '__kf_loop_1; }
    }
    return ret;
}

// source line 3260
unsafe extern "C" fn qseecom_unload_app(mut data: *mut qseecom_dev_handle, mut app_crash: bool) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut ptr_app: *mut qseecom_registered_app_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
    let mut found_app: bool = false;
    '__lbl_unload_exit: {
        ret = (0 as i32);
        ptr_app = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
        found_app = ((0 as i32)) != 0;
        if (!(!(data).is_null())) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Invalid/uninitialized device handle\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_app\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        (0 as i32);
        if (!((memcmp((((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *const core::ffi::c_void), ((b"keymaste\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"keymaste\0".as_ptr()) as *const u8)))) != 0)) {
            (0 as i32);
            break '__lbl_unload_exit;
        }
        ret = __qseecom_cleanup_app(data);
        if (((ret) != 0) && ((!(app_crash)))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: cleanup app failed, pending ioctl:%d\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_app\0".as_ptr()) as *const u8), ((*(data)).ioctl_count).counter) };
            return ret;
        }
        __qseecom_reentrancy_check_if_no_app_blocked((((838861058 as i32)) as u32));
        if (!((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) != 0)) {
            break '__lbl_unload_exit;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            ptr_app = { {
}
((((((((*((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_app_list = { {
}
(((((((((*(ptr_app)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) }; ptr_app = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(ptr_app)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((*(ptr_app)).app_id) == (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)))) && ((!((strcmp((((((&raw mut (*(ptr_app)).app_name)) as *mut u8)) as *const u8), (((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *const u8))) != 0)))) {
                    (0 as i32);
                    { let __lp = ((&raw mut (*(ptr_app)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    found_app = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
        if (!(found_app)) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Cannot find app with id = %d (%s)\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_app\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_unload_exit;
        }
        if (!(((*(ptr_app)).ref_cnt) != 0)) {
            ret = __qseecom_unload_app(data, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32));
            if ((ret) == (((16 as i32)).wrapping_neg())) {
                { {
}
_printk(((b"\x014QSEECOM: %s: unload ta %d(%s) EBUSY\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_app\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) };
                { let __lp = ((&raw mut (*(ptr_app)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return ret;
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            list_del((((&raw mut (*(ptr_app)).list)) as *mut list_head));
            spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
            kfree_sensitive(((ptr_app) as *const core::ffi::c_void));
        }
    } // label: unload_exit
    if !(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf)).is_null() {
        qseecom_vaddr_unmap(((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)) as *mut core::ffi::c_void), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sgt)) as *const *mut sg_table), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).attach)) as *const *mut dma_buf_attachment), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf));
        {
            core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sgt)) as *mut *mut sg_table, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table));
            core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).attach)) as *mut *mut dma_buf_attachment, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment));
            core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *mut *mut dma_buf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf));
        }
    }
    (*(data)).released = ((1 as i32)) != 0;
    return ret;
    0 as i32
}

// source line 3345
unsafe extern "C" fn qseecom_prepare_unload_app(mut data: *mut qseecom_dev_handle) -> i32 {
    let mut entry: *mut qseecom_unload_app_pending_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_unload_app_pending_list);
    (0 as i32);
    if (!((memcmp((((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *const core::ffi::c_void), ((b"keymaste\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"keymaste\0".as_ptr()) as *const u8)))) != 0)) {
        (0 as i32);
        if !(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf)).is_null() {
            qseecom_vaddr_unmap(((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)) as *mut core::ffi::c_void), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sgt)) as *const *mut sg_table), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).attach)) as *const *mut dma_buf_attachment), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf));
            {
                core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sgt)) as *mut *mut sg_table, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table));
                core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).attach)) as *mut *mut dma_buf_attachment, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment));
                core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *mut *mut dma_buf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf));
            }
        }
        (*(data)).released = ((1 as i32)) != 0;
        __qseecom_free_tzbuf((((&raw mut (*(data)).sglistinfo_shm)) as *mut qtee_shm));
        return (0 as i32);
    }
    if core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).unload_pending)) as *const bool) {
        return (0 as i32);
    }
    entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qseecom_unload_app_pending_list);
    if (!(!(entry).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(entry)).data = data;
    list_add_tail((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (qseecom).unload_app_pending_list_head)) as *mut list_head));
    core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).unload_pending)) as *mut bool, ((1 as i32)) != 0);
    (0 as i32);
    return (0 as i32);
}

// source line 3380
unsafe extern "C" fn __wakeup_unload_app_kthread() {
    atomic_set((((&raw mut (qseecom).unload_app_kthread_state)) as *mut atomic_t), (1 as i32));
    __wake_up((((&raw mut (qseecom).unload_app_kthread_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 3387
unsafe extern "C" fn __qseecom_find_pending_unload_app(mut app_id: u32, mut app_name: *mut u8) -> bool {
    let mut entry: *mut qseecom_unload_app_pending_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_unload_app_pending_list);
    let mut found: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (unload_app_pending_list_lock))) as *mut mutex));
    {
        entry = { {
}
((((((((*((((&raw mut (qseecom).unload_app_pending_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_unload_app_pending_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_unload_app_pending_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_unload_app_pending_list) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).unload_app_pending_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client((((*(entry)).data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) == (app_id))) && ((!((strcmp((((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client((((*(entry)).data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *const u8), ((app_name) as *const u8))) != 0)))) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (unload_app_pending_list_lock))) as *mut mutex));
    return found;
}

// source line 3405
unsafe extern "C" fn __qseecom_processing_pending_unload_app() {
    let mut entry: *mut qseecom_unload_app_pending_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_unload_app_pending_list);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (unload_app_pending_list_lock))) as *mut mutex));
    '__kf_loop_1: while (!((list_empty((((((&raw mut (qseecom).unload_app_pending_list_head)) as *mut list_head)) as *const list_head))) != 0)) {
        pos = ((qseecom).unload_app_pending_list_head).next;
        entry = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_unload_app_pending_list) };
        if ((!(entry).is_null()) && (!((*(entry)).data).is_null())) {
            (0 as i32);
            mutex_unlock((((&raw mut (unload_app_pending_list_lock))) as *mut mutex));
            mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
            ret = qseecom_unload_app((*(entry)).data, ((1 as i32)) != 0);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: unload app %d pending failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_processing_pending_unload_app\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client((((*(entry)).data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), ret) };
            }
            mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
            mutex_lock((((&raw mut (unload_app_pending_list_lock))) as *mut mutex));
            __qseecom_free_tzbuf((((&raw mut (*((*(entry)).data)).sglistinfo_shm)) as *mut qtee_shm));
            kfree_sensitive((((*(entry)).data) as *const core::ffi::c_void));
        }
        list_del(pos);
        kfree_sensitive(((entry) as *const core::ffi::c_void));
    }
    mutex_unlock((((&raw mut (unload_app_pending_list_lock))) as *mut mutex));
}

// source line 3437
unsafe extern "C" fn __qseecom_unload_app_kthread_func(mut data: *mut core::ffi::c_void) -> i32 {
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                '__kf_loop_1: while (!(kthread_should_stop())) {
                    { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(((atomic_read((((((&raw mut (qseecom).unload_app_kthread_state)) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))))) {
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
        __int = prepare_to_wait_event((((&raw mut (qseecom).unload_app_kthread_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ((atomic_read((((((&raw mut (qseecom).unload_app_kthread_state)) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if ((atomic_read((((((&raw mut (qseecom).unload_app_kthread_state)) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (qseecom).unload_app_kthread_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                    (0 as i32);
                    __qseecom_processing_pending_unload_app();
                    atomic_set((((&raw mut (qseecom).unload_app_kthread_state)) as *mut atomic_t), (0 as i32));
                }
                { {
}
_printk(((b"\x014QSEECOM: %s: kthread to unload app stopped\n\0".as_ptr()) as *const u8), ((b"__qseecom_unload_app_kthread_func\0".as_ptr()) as *const u8)) };
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3454
unsafe extern "C" fn __qseecom_uvirt_to_kphys(mut data: *mut qseecom_dev_handle, mut virt: u64) -> u64 {
    return ((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_phys)) as *const u64)).wrapping_add(((virt).wrapping_sub(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)))));
}

// source line 3460
unsafe extern "C" fn __qseecom_uvirt_to_kvirt(mut data: *mut qseecom_dev_handle, mut virt: u64) -> u64 {
    return ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)) as u64)).wrapping_add(((virt).wrapping_sub(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)))));
}

// source line 3467
unsafe extern "C" fn __qseecom_process_rpmb_svc_cmd(mut data_ptr: *mut qseecom_dev_handle, mut req_ptr: *mut qseecom_send_svc_cmd_req, mut send_svc_ireq_ptr: *mut qseecom_client_send_service_ireq) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut req_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((((req_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_svc_cmd_req)))) || (((send_svc_ireq_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_client_send_service_ireq))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Error with pointer: req_ptr = %pK, send_svc_ptr = %pK\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_rpmb_svc_cmd\0".as_ptr()) as *const u8), req_ptr, send_svc_ireq_ptr) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(req_ptr)).cmd_req_buf) as u64)) != (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data_ptr) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buf not pointing to base offset of shared buffer\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_rpmb_svc_cmd\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data_ptr) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64)) < ((4u64))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: shared buffer is too small to hold key type\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_rpmb_svc_cmd\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    req_buf = ((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data_ptr) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)) as *mut core::ffi::c_void);
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).qsee_cmd_id)) as *mut u32, (*(req_ptr)).cmd_id);
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).key_type)) as *mut u32, (*(((req_buf) as *mut qseecom_rpmb_provision_key))).key_type);
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).req_len)) as *mut u32, (*(req_ptr)).cmd_req_len);
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).rsp_ptr)) as *mut u32, ((__qseecom_uvirt_to_kphys(data_ptr, (((*(req_ptr)).resp_buf) as u64))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).rsp_len)) as *mut u32, (*(req_ptr)).resp_len);
    return ret;
}

// source line 3505
unsafe extern "C" fn __qseecom_process_fsm_key_svc_cmd(mut data_ptr: *mut qseecom_dev_handle, mut req_ptr: *mut qseecom_send_svc_cmd_req, mut send_svc_ireq_ptr: *mut qseecom_client_send_fsm_diag_req) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut reqd_len_sb_in: u32 = (0 as u32);
    if ((((req_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_svc_cmd_req)))) || (((send_svc_ireq_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_client_send_fsm_diag_req))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Error with pointer: req_ptr = %pK, send_svc_ptr = %pK\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_fsm_key_svc_cmd\0".as_ptr()) as *const u8), req_ptr, send_svc_ireq_ptr) };
        return ((22 as i32)).wrapping_neg();
    }
    reqd_len_sb_in = (((*(req_ptr)).cmd_req_len).wrapping_add((*(req_ptr)).resp_len));
    if ((((reqd_len_sb_in) as u64)) > (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data_ptr) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Not enough memory to fit cmd_buf and resp_buf.\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_fsm_key_svc_cmd\0".as_ptr()) as *const u8)) };
        { {
}
_printk(((b"\x013QSEECOM: %s: Required: %u, Available: %zu\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_fsm_key_svc_cmd\0".as_ptr()) as *const u8), reqd_len_sb_in, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data_ptr) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64)) };
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).qsee_cmd_id)) as *mut u32, (*(req_ptr)).cmd_id);
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).req_len)) as *mut u32, (*(req_ptr)).cmd_req_len);
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).rsp_ptr)) as *mut u32, ((__qseecom_uvirt_to_kphys(data_ptr, (((*(req_ptr)).resp_buf) as u64))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).rsp_len)) as *mut u32, (*(req_ptr)).resp_len);
    core::ptr::write_unaligned(((&raw mut (*(send_svc_ireq_ptr)).req_ptr)) as *mut u32, ((__qseecom_uvirt_to_kphys(data_ptr, (((*(req_ptr)).cmd_req_buf) as u64))) as u32));
    return ret;
}

// source line 3539
unsafe extern "C" fn __validate_send_service_cmd_inputs(mut data: *mut qseecom_dev_handle, mut req: *mut qseecom_send_svc_cmd_req) -> i32 {
    if (((((!(!(req).is_null()))) || ((!(!((*(req)).resp_buf).is_null()))))) || ((!(!((*(req)).cmd_req_buf).is_null())))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: req or cmd buffer or response buffer is null\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(data).is_null()))) || ((!(!(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)).is_null())))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Client or client buf is not initialized\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: sb_virt null\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)) == ((0 as u64))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: user_virt_sb_base is null\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64)) == ((0 as u64))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: sb_length is 0\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).cmd_req_buf) as u64)) < (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)))) || ((((((*(req)).cmd_req_buf) as u64)) >= (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buffer address not within shared bufffer\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).resp_buf) as u64)) < (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)))) || ((((((*(req)).resp_buf) as u64)) >= (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: response buffer address not within shared bufffer\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((*(req)).cmd_req_len) == ((0 as u32)))) || ((((*(req)).resp_len) == ((0 as u32)))))) || ((((((*(req)).cmd_req_len) as u64)) > (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64)))))) || ((((((*(req)).resp_len) as u64)) > (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buf length or response buf length not valid\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(req)).cmd_req_len) > ((((!((0 as u32)))).wrapping_sub((*(req)).resp_len)))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow detected in req_len & rsp_len\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).cmd_req_len).wrapping_add((*(req)).resp_len))) as u64)) > (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))) {
        (0 as i32);
        (0 as i32);
        return ((12 as i32)).wrapping_neg();
    }
    if (((((*(req)).cmd_req_buf) as u64)) > ((((!((0 as u64)))).wrapping_sub((((*(req)).cmd_req_len) as u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in req_len & cmd_req_buf\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(req)).resp_buf) as u64)) > ((((!((0 as u64)))).wrapping_sub((((*(req)).resp_len) as u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in resp_len & resp_buf\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)) > ((((!((0 as u64)))).wrapping_sub(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in user_virt_sb_base & sb_length\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((*(req)).cmd_req_buf) as u64)).wrapping_add((((*(req)).cmd_req_len) as u64)))) > (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64)))))) || ((((((((*(req)).resp_buf) as u64)).wrapping_add((((*(req)).resp_len) as u64)))) > (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buf or resp buf is out of shared buffer region\n\0".as_ptr()) as *const u8), ((b"__validate_send_service_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3624
unsafe extern "C" fn qseecom_send_service_cmd(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut send_svc_ireq: qseecom_client_send_service_ireq = core::mem::zeroed::<qseecom_client_send_service_ireq>();
    let mut send_fsm_diag_svc_ireq: qseecom_client_send_fsm_diag_req = core::mem::zeroed::<qseecom_client_send_fsm_diag_req>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut req: qseecom_send_svc_cmd_req = core::mem::zeroed::<qseecom_send_svc_cmd_req>();
    let mut send_req_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut req_buf_size: u64 = 0 as u64;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                {
                    ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_send_svc_cmd_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (40u64))) as i32);
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8)) };
                    return ((14 as i32)).wrapping_neg();
                }
                if (__validate_send_service_cmd_inputs(data, (((&raw mut (req))) as *mut qseecom_send_svc_cmd_req))) != 0 {
                    return ((22 as i32)).wrapping_neg();
                }
                (*(data)).r#type = (((3 as i32)) as u32);
                match (((req).cmd_id) as i128) {
                    15 | 16 | 27 => '__kf_sw_1: {
                        send_req_ptr = (((((&raw mut (send_svc_ireq))) as *mut qseecom_client_send_service_ireq)) as *mut core::ffi::c_void);
                        req_buf_size = (20u64);
                        if (__qseecom_process_rpmb_svc_cmd(data, (((&raw mut (req))) as *mut qseecom_send_svc_cmd_req), ((send_req_ptr) as *mut qseecom_client_send_service_ireq))) != 0 {
                            return ((22 as i32)).wrapping_neg();
                        }
                        break '__kf_sw_1;
                    },
                    265 | 272 | 515 | 516 | 769 | 770 | 1027 | 1028 | 1281 | 1282 => '__kf_sw_1: {
                        send_req_ptr = (((((&raw mut (send_fsm_diag_svc_ireq))) as *mut qseecom_client_send_fsm_diag_req)) as *mut core::ffi::c_void);
                        req_buf_size = (20u64);
                        if (__qseecom_process_fsm_key_svc_cmd(data, (((&raw mut (req))) as *mut qseecom_send_svc_cmd_req), ((send_req_ptr) as *mut qseecom_client_send_fsm_diag_req))) != 0 {
                            return ((22 as i32)).wrapping_neg();
                        }
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Unsupported cmd_id %d\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8), (req).cmd_id) };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
                ret = qseecom_dmabuf_cache_operations(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf), (0 as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8), ret) };
                    return ret;
                }
                if (qseecom).support_bus_scaling {
                    ret = qseecom_scale_bus_bandwidth_timer((((3 as i32)) as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Fail to set bw HIGH\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8)) };
                        return ret;
                    }
                } else {
                    ret = qseecom_perf_enable(data);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Failed to vote for clocks with err %d\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8), ret) };
                        return ret;
                    }
                }
                ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((send_req_ptr) as *const core::ffi::c_void), req_buf_size, (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: qseecom_scm_call failed with err: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8), ret) };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                ret = qseecom_dmabuf_cache_operations(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf), (((1 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8), ret) };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                match ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i128) {
                    0 => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        (0 as i32);
                        ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd fail with result: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                        }
                        if (((req).cmd_id) == ((27 as u32))) {
                            { {
}
_printk(((b"\x014QSEECOM: %s: RPMB key status is 0x%x\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                            if ({ let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = (((req).resp_buf) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32);
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_qseecom_dlkm_qseecom_1(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err }) != 0 {
                                ret = ((22 as i32)).wrapping_neg();
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            ret = (0 as i32);
                        }
                        break '__kf_sw_2;
                    },
                    4294967295 => '__kf_sw_2: {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm call failed with resp.result: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Response result %d not supported\n\0".as_ptr()) as *const u8), ((b"qseecom_send_service_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                if (!((qseecom).support_bus_scaling)) {
                    qsee_disable_clock_vote(data, (0 as i32));
                    qsee_disable_clock_vote(data, (1 as i32));
                } else {
                    __qseecom_add_bw_scale_down_timer((((2000 as i32)) as u32));
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3758
unsafe extern "C" fn __validate_send_cmd_inputs(mut data: *mut qseecom_dev_handle, mut req: *mut qseecom_send_cmd_req) -> i32 {
    if (((!(!(data).is_null()))) || ((!(!(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)).is_null())))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Client or client buf is not initialized\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).resp_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) && ((((*(req)).resp_len) != ((0 as u32)))))) || ((((*(req)).cmd_req_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buffer or response buffer is null\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).cmd_req_buf) as u64)) < (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)))) || ((((((*(req)).cmd_req_buf) as u64)) >= (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buffer address not within shared bufffer\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).resp_buf) as u64)) < (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)))) || ((((((*(req)).resp_buf) as u64)) >= (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: response buffer address not within shared bufffer\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).cmd_req_len) == ((0 as u32)))) || ((((((*(req)).cmd_req_len) as u64)) > (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64)))))) || ((((((*(req)).resp_len) as u64)) > (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buf length or response buf length not valid\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(req)).cmd_req_len) > ((((!((0 as u32)))).wrapping_sub((*(req)).resp_len)))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow detected in req_len & rsp_len\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).cmd_req_len).wrapping_add((*(req)).resp_len))) as u64)) > (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))) {
        (0 as i32);
        (0 as i32);
        return ((12 as i32)).wrapping_neg();
    }
    if (((((*(req)).cmd_req_buf) as u64)) > ((((!((0 as u64)))).wrapping_sub((((*(req)).cmd_req_len) as u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in req_len & cmd_req_buf\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(req)).resp_buf) as u64)) > ((((!((0 as u64)))).wrapping_sub((((*(req)).resp_len) as u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in resp_len & resp_buf\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)) > ((((!((0 as u64)))).wrapping_sub(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in user_virt_sb_base & sb_length\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((*(req)).cmd_req_buf) as u64)).wrapping_add((((*(req)).cmd_req_len) as u64)))) > (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64)))))) || ((((((((*(req)).resp_buf) as u64)).wrapping_add((((*(req)).resp_len) as u64)))) > (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buf or resp buf is out of shared buffer region\n\0".as_ptr()) as *const u8), ((b"__validate_send_cmd_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3828
unsafe extern "C" fn __qseecom_process_reentrancy(mut resp: *mut qseecom_command_scm_resp, mut ptr_app: *mut qseecom_registered_app_list, mut data: *mut qseecom_dev_handle) -> i32 {
    let mut ret: i32 = (0 as i32);
    let __kf_sw_s_1: usize = match ((core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) as i128) {
        2 => 0,
        1 => 1,
        0 => 2,
        _ => 3,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            { {
}
_printk(((b"\x014QSEECOM: %s: App(%d) %s is blocked on listener %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32)) };
            ret = __qseecom_process_reentrancy_blocked_on_listener(resp, ptr_app, data);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: failed to process App(%d) %s is blocked on listener %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(resp)).data)) as *const u32)) };
                return ret;
            }
        }
        if __kf_sw_s_1 <= 1 {
            { let __lp = ((&raw mut (qseecom).app_block_ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(ptr_app)).app_blocked = ((1 as i32)) != 0;
            ret = __qseecom_reentrancy_process_incomplete_cmd(data, resp);
            (*(ptr_app)).app_blocked = ((0 as i32)) != 0;
            { let __lp = ((&raw mut (qseecom).app_block_ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            __wake_up((((&raw mut (qseecom).app_block_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd failed err: %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy\0".as_ptr()) as *const u8), ret) };
            }
            return ret;
        }
        if __kf_sw_s_1 <= 2 {
            return ret;
        }
        if __kf_sw_s_1 <= 3 {
            { {
}
_printk(((b"\x013QSEECOM: %s: Response result %d not supported\n\0".as_ptr()) as *const u8), ((b"__qseecom_process_reentrancy\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(resp)).result)) as *const u32)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return ret;
}

// source line 3869
unsafe extern "C" fn __qseecom_send_cmd(mut data: *mut qseecom_dev_handle, mut req: *mut qseecom_send_cmd_req, mut is_phys_adr: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut reqd_len_sb_in: u32 = 0 as u32;
    let mut send_data_req: qseecom_client_send_data_ireq = core::mem::zeroed::<qseecom_client_send_data_ireq>();
    let mut send_data_req_64bit: qseecom_client_send_data_64bit_ireq = core::mem::zeroed::<qseecom_client_send_data_64bit_ireq>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut flags: u64 = 0 as u64;
    let mut ptr_app: *mut qseecom_registered_app_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
    let mut found_app: bool = false;
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    '__lbl_exit: {
        ret = (0 as i32);
        reqd_len_sb_in = (0 as u32);
        send_data_req = { let mut __init: qseecom_client_send_data_ireq = core::mem::zeroed();
__init.qsee_cmd_id = (0 as u32);
__init };
        send_data_req_64bit = { let mut __init: qseecom_client_send_data_64bit_ireq = core::mem::zeroed();
__init.qsee_cmd_id = (0 as u32);
__init };
        found_app = ((0 as i32)) != 0;
        cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        reqd_len_sb_in = (((*(req)).cmd_req_len).wrapping_add((*(req)).resp_len));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            ptr_app = { {
}
((((((((*((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_app_list = { {
}
(((((((((*(ptr_app)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) }; ptr_app = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(ptr_app)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((*(ptr_app)).app_id) == (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)))) && ((!((strcmp((((((&raw mut (*(ptr_app)).app_name)) as *mut u8)) as *const u8), (((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *const u8))) != 0)))) {
                    found_app = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
        if (!(found_app)) {
            { {
}
_printk(((b"\x013QSEECOM: %s: app_id %d (%s) is not found\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) };
            return ((2 as i32)).wrapping_neg();
        }
        if __qseecom_find_pending_unload_app(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) {
            { {
}
_printk(((b"\x013QSEECOM: %s: app %d (%s) unload is pending\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) };
            return ((2 as i32)).wrapping_neg();
        }
        if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
            core::ptr::write_unaligned(((&raw mut (send_data_req).app_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32));
            if (!(is_phys_adr)) {
                core::ptr::write_unaligned(((&raw mut (send_data_req).req_ptr)) as *mut u32, ((__qseecom_uvirt_to_kphys(data, (((*(req)).cmd_req_buf) as u64))) as u32));
                core::ptr::write_unaligned(((&raw mut (send_data_req).rsp_ptr)) as *mut u32, ((__qseecom_uvirt_to_kphys(data, (((*(req)).resp_buf) as u64))) as u32));
            } else {
                core::ptr::write_unaligned(((&raw mut (send_data_req).req_ptr)) as *mut u32, (((((*(req)).cmd_req_buf) as u64)) as u32));
                core::ptr::write_unaligned(((&raw mut (send_data_req).rsp_ptr)) as *mut u32, (((((*(req)).resp_buf) as u64)) as u32));
            }
            core::ptr::write_unaligned(((&raw mut (send_data_req).req_len)) as *mut u32, (*(req)).cmd_req_len);
            core::ptr::write_unaligned(((&raw mut (send_data_req).rsp_len)) as *mut u32, (*(req)).resp_len);
            core::ptr::write_unaligned(((&raw mut (send_data_req).sglistinfo_ptr)) as *mut u32, ((((*(data)).sglistinfo_shm).paddr) as u32));
            core::ptr::write_unaligned(((&raw mut (send_data_req).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
            qtee_shmbridge_flush_shm_buf((((&raw mut (*(data)).sglistinfo_shm)) as *mut qtee_shm));
            cmd_buf = (((((&raw mut (send_data_req))) as *mut qseecom_client_send_data_ireq)) as *mut core::ffi::c_void);
            cmd_len = (32u64);
        } else {
            core::ptr::write_unaligned(((&raw mut (send_data_req_64bit).app_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32));
            if (!(is_phys_adr)) {
                core::ptr::write_unaligned(((&raw mut (send_data_req_64bit).req_ptr)) as *mut u64, __qseecom_uvirt_to_kphys(data, (((*(req)).cmd_req_buf) as u64)));
                core::ptr::write_unaligned(((&raw mut (send_data_req_64bit).rsp_ptr)) as *mut u64, __qseecom_uvirt_to_kphys(data, (((*(req)).resp_buf) as u64)));
            } else {
                core::ptr::write_unaligned(((&raw mut (send_data_req_64bit).req_ptr)) as *mut u64, (((*(req)).cmd_req_buf) as u64));
                core::ptr::write_unaligned(((&raw mut (send_data_req_64bit).rsp_ptr)) as *mut u64, (((*(req)).resp_buf) as u64));
            }
            core::ptr::write_unaligned(((&raw mut (send_data_req_64bit).req_len)) as *mut u32, (*(req)).cmd_req_len);
            core::ptr::write_unaligned(((&raw mut (send_data_req_64bit).rsp_len)) as *mut u32, (*(req)).resp_len);
            if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *const u32)) == ((((1 as i32)) as u32)))) && (((((core::ptr::read_unaligned(((&raw mut (send_data_req_64bit).req_ptr)) as *const u64)) >= ((((4294967296 as u64)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (send_data_req_64bit).req_len)) as *const u32)) as u64)))))) || (((core::ptr::read_unaligned(((&raw mut (send_data_req_64bit).rsp_ptr)) as *const u64)) >= ((((4294967296 as u64)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (send_data_req_64bit).rsp_len)) as *const u32)) as u64))))))))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: 32bit app %s PA exceeds 4G: req_ptr=%llx, req_len=%x, rsp_ptr=%llx, rsp_len=%x\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_cmd\0".as_ptr()) as *const u8), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (send_data_req_64bit).req_ptr)) as *const u64), core::ptr::read_unaligned(((&raw mut (send_data_req_64bit).req_len)) as *const u32), core::ptr::read_unaligned(((&raw mut (send_data_req_64bit).rsp_ptr)) as *const u64), core::ptr::read_unaligned(((&raw mut (send_data_req_64bit).rsp_len)) as *const u32)) };
                return ((14 as i32)).wrapping_neg();
            }
            core::ptr::write_unaligned(((&raw mut (send_data_req_64bit).sglistinfo_ptr)) as *mut u64, ((*(data)).sglistinfo_shm).paddr);
            core::ptr::write_unaligned(((&raw mut (send_data_req_64bit).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
            qtee_shmbridge_flush_shm_buf((((&raw mut (*(data)).sglistinfo_shm)) as *mut qtee_shm));
            cmd_buf = (((((&raw mut (send_data_req_64bit))) as *mut qseecom_client_send_data_64bit_ireq)) as *mut core::ffi::c_void);
            cmd_len = (44u64);
        }
        if (((!((qseecom).whitelist_support))) || (((((*(data)).use_legacy_cmd) as i32)) != 0)) {
            (*(((cmd_buf) as *mut u32))) = (6 as u32);
        } else {
            (*(((cmd_buf) as *mut u32))) = (28 as u32);
        }
        if !(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf)).is_null() {
            ret = qseecom_dmabuf_cache_operations(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf), (0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_cmd\0".as_ptr()) as *const u8), ret) };
                return ret;
            }
        }
        __qseecom_reentrancy_check_if_this_app_blocked(ptr_app);
        ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: scm_call() failed with err: %d (app_id = %d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_cmd\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
            break '__lbl_exit;
        }
        if ((qseecom).qsee_reentrancy_support) != 0 {
            ret = __qseecom_process_reentrancy((((&raw mut (resp))) as *mut qseecom_command_scm_resp), ptr_app, data);
            if (ret) != 0 {
                break '__lbl_exit;
            }
        } else {
            if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((1 as u32))) {
                ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd failed err: %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_cmd\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit;
                }
            } else {
                if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) != ((0 as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Response result %d not supported\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
            }
        }
        if !(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf)).is_null() {
            ret = qseecom_dmabuf_cache_operations(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf), (((1 as i32)) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_cmd\0".as_ptr()) as *const u8), ret) };
                break '__lbl_exit;
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 4032
unsafe extern "C" fn qseecom_send_cmd(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut req: qseecom_send_cmd_req = core::mem::zeroed::<qseecom_send_cmd_req>();
    {
        ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_send_cmd_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (32u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_send_cmd\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if (__validate_send_cmd_inputs(data, (((&raw mut (req))) as *mut qseecom_send_cmd_req))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ret = __qseecom_send_cmd(data, (((&raw mut (req))) as *mut qseecom_send_cmd_req), ((0 as i32)) != 0);
    return ret;
}

// source line 4051
unsafe extern "C" fn __boundary_checks_offset(mut req: *mut qseecom_send_modfd_cmd_req, mut lstnr_resp: *mut qseecom_send_modfd_listener_resp, mut data: *mut qseecom_dev_handle, mut i: i32, mut size: u64) -> i32 {
    let mut curr_field: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut temp_field: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut j: i32 = (0 as i32);
    if (((((*(data)).r#type) != ((((2 as i32)) as u32)))) && (((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd) > ((0 as i32))))) {
        if (((((((*(req)).cmd_req_len) as u64)) < (size))) || (((((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as u64)) > ((((((*(req)).cmd_req_len) as u64)).wrapping_sub(size)))))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Invalid offset (req len) 0x%x\n\0".as_ptr()) as *const u8), ((b"__boundary_checks_offset\0".as_ptr()) as *const u8), ((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) };
            return ((22 as i32)).wrapping_neg();
        }
        curr_field = ((((((*(req)).cmd_req_buf) as *mut u8).wrapping_offset((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as isize) as *mut core::ffi::c_void)) as *mut u8);
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((4 as i32)))) { break '__kf_loop_1; }
                if ((((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((j) as isize))).fd) > ((0 as i32)))) && (((i) != (j)))) {
                    temp_field = ((((((*(req)).cmd_req_buf) as *mut u8).wrapping_offset((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((j) as isize))).cmd_buf_offset) as isize) as *mut core::ffi::c_void)) as *mut u8);
                    if ((((temp_field) >= (curr_field))) && (((temp_field) < ((curr_field).wrapping_offset((size) as isize))))) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Invalid field offset 0x%x\n\0".as_ptr()) as *const u8), ((b"__boundary_checks_offset\0".as_ptr()) as *const u8), ((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
    } else {
        if (((((*(data)).r#type) == ((((2 as i32)) as u32)))) && (((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd) > ((0 as i32))))) {
            if (((((((*(lstnr_resp)).resp_len) as u64)) < (size))) || (((((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as u64)) > ((((((*(lstnr_resp)).resp_len) as u64)).wrapping_sub(size)))))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: Invalid offset (lstnr resp len) 0x%x\n\0".as_ptr()) as *const u8), ((b"__boundary_checks_offset\0".as_ptr()) as *const u8), ((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) };
                return ((22 as i32)).wrapping_neg();
            }
            curr_field = ((((((*(lstnr_resp)).resp_buf_ptr) as *mut u8).wrapping_offset((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as isize) as *mut core::ffi::c_void)) as *mut u8);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                    if ((((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((j) as isize))).fd) > ((0 as i32)))) && (((i) != (j)))) {
                        temp_field = ((((*(lstnr_resp)).resp_buf_ptr) as *mut u8)).wrapping_offset((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((j) as isize))).cmd_buf_offset) as isize);
                        if ((((temp_field) >= (curr_field))) && (((temp_field) < ((curr_field).wrapping_offset((size) as isize))))) {
                            { {
}
_printk(((b"\x013QSEECOM: %s: Invalid lstnr field offset 0x%x\n\0".as_ptr()) as *const u8), ((b"__boundary_checks_offset\0".as_ptr()) as *const u8), ((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) };
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 4111
unsafe extern "C" fn __qseecom_update_cmd_buf(mut msg: *mut core::ffi::c_void, mut cleanup: bool, mut data: *mut qseecom_dev_handle) -> i32 {
    let mut field: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut len: u32 = 0 as u32;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut req: *mut qseecom_send_modfd_cmd_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_modfd_cmd_req);
    let mut lstnr_resp: *mut qseecom_send_modfd_listener_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_modfd_listener_resp);
    let mut this_lstnr: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut offset: u32 = 0 as u32;
    let mut sg_ptr: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut ion_fd: i32 = 0 as i32;
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut update: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut update__1: *mut qseecom_sg_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_sg_entry);
    let mut j: i32 = 0 as i32;
    '__lbl_err: {
        ret = (0 as i32);
        i = (0 as i32);
        len = (0 as u32);
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_modfd_cmd_req);
        lstnr_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_modfd_listener_resp);
        this_lstnr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
        sg_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
        ion_fd = ((1 as i32)).wrapping_neg();
        dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
        attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
        if (((((*(data)).r#type) != ((((2 as i32)) as u32)))) && ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
            return ((14 as i32)).wrapping_neg();
        }
        if ((msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Invalid address\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(data)).r#type) == ((((2 as i32)) as u32))) {
            lstnr_resp = ((msg) as *mut qseecom_send_modfd_listener_resp);
            this_lstnr = __qseecom_find_svc(((((*(data)).listener).id) as i32));
            if IS_ERR_OR_NULL(((this_lstnr) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013QSEECOM: %s: Invalid listener ID\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8)) };
                return ((12 as i32)).wrapping_neg();
            }
        } else {
            req = ((msg) as *mut qseecom_send_modfd_cmd_req);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if (((((*(data)).r#type) != ((((2 as i32)) as u32)))) && (((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd) > ((0 as i32))))) {
                    ion_fd = ((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd;
                    field = ((((*(req)).cmd_req_buf) as *mut u8)).wrapping_offset((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as isize);
                } else {
                    if (((((*(data)).r#type) == ((((2 as i32)) as u32)))) && (((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd) > ((0 as i32))))) {
                        ion_fd = ((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd;
                        field = ((((((*(lstnr_resp)).resp_buf_ptr) as *mut u8).wrapping_offset((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as isize) as *mut core::ffi::c_void)) as *mut u8);
                    } else {
                        continue '__kf_loop_1;
                    }
                }
                ret = qseecom_dmabuf_map(ion_fd, (((&raw mut (sg_ptr))) as *mut *mut sg_table), (((&raw mut (attach))) as *mut *mut dma_buf_attachment), (((&raw mut (dmabuf))) as *mut *mut dma_buf));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: IOn client could not retrieve sg table\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8)) };
                    break '__lbl_err;
                }
                if (((*(sg_ptr)).nents) == ((0 as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Num of scattered entries is 0\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8)) };
                    break '__lbl_err;
                }
                if (((*(sg_ptr)).nents) > ((((4096 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Num of scattered entries\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8)) };
                    { {
}
_printk(((b"\x013QSEECOM: %s:  (%d) is greater than max supported %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8), (*(sg_ptr)).nents, (4096 as i32)) };
                    break '__lbl_err;
                }
                sg = (*(sg_ptr)).sgl;
                if (((*(sg_ptr)).nents) == ((((1 as i32)) as u32))) {
                    if (__boundary_checks_offset(req, lstnr_resp, data, i, (4u64))) != 0 {
                        break '__lbl_err;
                    }
                    if (((((((*(data)).r#type) == ((((1 as i32)) as u32)))) && (((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *const u32)) == ((((1 as i32)) as u32)))) || (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *const u32)) == ((((2 as i32)) as u32)))))))) || ((((*(data)).r#type) == ((((2 as i32)) as u32))))) {
                        if (((((((qseecom).qsee_version) >= ((((16777216 as i32)) as u32)))) && ((!(cleanup))))) && ((((*((*(sg_ptr)).sgl)).dma_address) >= ((((4294967296 as u64)).wrapping_sub((((*(sg)).length) as u64))))))) {
                            { {
}
_printk(((b"\x013QSEECOM: %s: App %s sgl PA exceeds 4G: phy_addr=%pKad, len=%x\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), (((&raw mut (*((*(sg_ptr)).sgl)).dma_address)) as *mut u64), (*(sg)).length) };
                            break '__lbl_err;
                        }
                        update = ((field) as *mut u32);
                        (*(update)) = (if (((cleanup) as i32)) != 0 { (0 as u32) } else { (((*((*(sg_ptr)).sgl)).dma_address) as u32) });
                    } else {
                        { {
}
_printk(((b"\x013QSEECOM: %s: QSEE app arch %u is not supported\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *const u32)) };
                        break '__lbl_err;
                    }
                    { let __old = len; let __nv = __old.wrapping_add((*(sg)).length); len = __nv; __nv };
                } else {
                    j = (0 as i32);
                    if (__boundary_checks_offset(req, lstnr_resp, data, i, (((8u64)).wrapping_mul((((*(sg_ptr)).nents) as u64))))) != 0 {
                        break '__lbl_err;
                    }
                    if (((((((*(data)).r#type) == ((((1 as i32)) as u32)))) && (((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *const u32)) == ((((1 as i32)) as u32)))) || (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *const u32)) == ((((2 as i32)) as u32)))))))) || ((((*(data)).r#type) == ((((2 as i32)) as u32))))) {
                        update__1 = ((field) as *mut qseecom_sg_entry);
                        {
                            j = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < ((*(sg_ptr)).nents))) { break '__kf_loop_2; }
                                if (((((((qseecom).qsee_version) >= ((((16777216 as i32)) as u32)))) && ((!(cleanup))))) && ((((*(sg)).dma_address) >= ((((4294967296 as u64)).wrapping_sub((((*(sg)).length) as u64))))))) {
                                    { {
}
_printk(((b"\x013QSEECOM: %s: App %s sgl PA exceeds 4G: phy_addr=%pKad, len=%x\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), (((&raw mut (*(sg)).dma_address)) as *mut u64), (*(sg)).length) };
                                    break '__lbl_err;
                                }
                                (*(update__1)).phys_addr = (if (((cleanup) as i32)) != 0 { (0 as u32) } else { (((*(sg)).dma_address) as u32) });
                                (*(update__1)).len = (if (((cleanup) as i32)) != 0 { (0 as u32) } else { (*(sg)).length });
                                { let __old = update__1; let __nv = (__old).wrapping_offset(1); update__1 = __nv; __old };
                                { let __old = len; let __nv = __old.wrapping_add((*(sg)).length); len = __nv; __nv };
                                sg = sg_next(sg);
                            }
                        }
                    } else {
                        { {
}
_printk(((b"\x013QSEECOM: %s: QSEE app arch %u is not supported\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *const u32)) };
                        break '__lbl_err;
                    }
                }
                if cleanup {
                    ret = qseecom_dmabuf_cache_operations(dmabuf, (((1 as i32)) as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8), ret) };
                        break '__lbl_err;
                    }
                } else {
                    ret = qseecom_dmabuf_cache_operations(dmabuf, (0 as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf\0".as_ptr()) as *const u8), ret) };
                        break '__lbl_err;
                    }
                    if (((*(data)).r#type) == ((((1 as i32)) as u32))) {
                        offset = ((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset;
                        ((*((*(data)).sglistinfo_ptr).wrapping_offset((i) as isize))).indexAndFlags = (((((((((((((*(sg_ptr)).nents) == ((((1 as i32)) as u32)))) as i32)) & ((1 as i32)))) << (((31 as i32)) as u32))) as u32)) | (((offset) & ((((1073741823 as i32)) as u32)))));
                        ((*((*(data)).sglistinfo_ptr).wrapping_offset((i) as isize))).sizeOrCount = (if (((*(sg_ptr)).nents) == ((((1 as i32)) as u32))) { (*(sg)).length } else { (*(sg_ptr)).nents });
                        (*(data)).sglist_cnt = ((((i).wrapping_add((1 as i32)))) as u32);
                    } else {
                        offset = ((((((((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as u64)).wrapping_add((((*(lstnr_resp)).resp_buf_ptr) as u64)))).wrapping_sub((((*(this_lstnr)).sb_virt) as u64)))) as u32);
                        ((*((*(this_lstnr)).sglistinfo_ptr).wrapping_offset((i) as isize))).indexAndFlags = (((((((((((((*(sg_ptr)).nents) == ((((1 as i32)) as u32)))) as i32)) & ((1 as i32)))) << (((31 as i32)) as u32))) as u32)) | (((offset) & ((((1073741823 as i32)) as u32)))));
                        ((*((*(this_lstnr)).sglistinfo_ptr).wrapping_offset((i) as isize))).sizeOrCount = (if (((*(sg_ptr)).nents) == ((((1 as i32)) as u32))) { (*(sg)).length } else { (*(sg_ptr)).nents });
                        (*(this_lstnr)).sglist_cnt = ((((i).wrapping_add((1 as i32)))) as u32);
                    }
                }
                qseecom_dmabuf_unmap(sg_ptr, attach, dmabuf);
                sg_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
            }
        }
        return ret;
    } // label: err
    if (!(IS_ERR_OR_NULL(((sg_ptr) as *const core::ffi::c_void)))) {
        qseecom_dmabuf_unmap(sg_ptr, attach, dmabuf);
        {
            sg_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
            attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
            dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
        }
    }
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 4303
unsafe extern "C" fn __qseecom_allocate_sg_list_buffer(mut data: *mut qseecom_dev_handle, mut field: *mut u8, mut fd_idx: u32, mut sg_ptr: *mut sg_table) -> i32 {
    let mut sg: *mut scatterlist = (*(sg_ptr)).sgl;
    let mut sg_entry: *mut qseecom_sg_entry_64bit = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_sg_entry_64bit);
    let mut buf_hdr: *mut qseecom_sg_list_buf_hdr_64bit = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_sg_list_buf_hdr_64bit);
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: u32 = 0 as u32;
    let mut size: u64 = 0 as u64;
    let mut coh_pmem: u64 = 0 as u64;
    if ((fd_idx) >= ((((4 as i32)) as u32))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: fd_idx [%d] is invalid\n\0".as_ptr()) as *const u8), ((b"__qseecom_allocate_sg_list_buffer\0".as_ptr()) as *const u8), fd_idx) };
        return ((12 as i32)).wrapping_neg();
    }
    buf_hdr = ((field) as *mut qseecom_sg_list_buf_hdr_64bit);
    memset(((buf_hdr) as *mut core::ffi::c_void), (0 as i32), (28u64));
    size = (((((*(sg_ptr)).nents) as u64)).wrapping_mul((12u64)));
    size = ((((size).wrapping_add((4096 as u64)))) & ((!((4095 as u64)))));
    buf = dma_alloc_coherent((qseecom).dev, size, (((&raw mut (coh_pmem))) as *mut u64), (3264 as u32));
    if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (*(buf_hdr)).version)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(buf_hdr)).new_buf_phys_addr)) as *mut u64, coh_pmem);
    core::ptr::write_unaligned(((&raw mut (*(buf_hdr)).nents_total)) as *mut u32, (*(sg_ptr)).nents);
    sg_entry = ((buf) as *mut qseecom_sg_entry_64bit);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sg_ptr)).nents))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut (*(sg_entry)).phys_addr)) as *mut u64, (*(sg)).dma_address);
            core::ptr::write_unaligned(((&raw mut (*(sg_entry)).len)) as *mut u32, (*(sg)).length);
            { let __old = sg_entry; let __nv = (__old).wrapping_offset(1); sg_entry = __nv; __old };
            sg = sg_next(sg);
        }
    }
    ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((fd_idx) as isize))).is_sec_buf_fd = ((1 as i32)) != 0;
    ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((fd_idx) as isize))).vbase = buf;
    ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((fd_idx) as isize))).pbase = coh_pmem;
    ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((fd_idx) as isize))).size = size;
    return (0 as i32);
}

// source line 4349
unsafe extern "C" fn __qseecom_update_cmd_buf_64(mut msg: *mut core::ffi::c_void, mut cleanup: bool, mut data: *mut qseecom_dev_handle) -> i32 {
    let mut field: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut len: u32 = 0 as u32;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut req: *mut qseecom_send_modfd_cmd_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_modfd_cmd_req);
    let mut lstnr_resp: *mut qseecom_send_modfd_listener_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_modfd_listener_resp);
    let mut this_lstnr: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut offset: u32 = 0 as u32;
    let mut sg_ptr: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut ion_fd: i32 = 0 as i32;
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut update_64bit: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut update_64bit__1: *mut qseecom_sg_entry_64bit = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_sg_entry_64bit);
    let mut j: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                i = (0 as i32);
                len = (0 as u32);
                req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_modfd_cmd_req);
                lstnr_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_send_modfd_listener_resp);
                this_lstnr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
                ion_fd = ((1 as i32)).wrapping_neg();
                dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                if (((((*(data)).r#type) != ((((2 as i32)) as u32)))) && ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    return ((14 as i32)).wrapping_neg();
                }
                if ((msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Invalid address\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf_64\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((*(data)).r#type) == ((((2 as i32)) as u32))) {
                    lstnr_resp = ((msg) as *mut qseecom_send_modfd_listener_resp);
                    this_lstnr = __qseecom_find_svc(((((*(data)).listener).id) as i32));
                    if IS_ERR_OR_NULL(((this_lstnr) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Invalid listener ID\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf_64\0".as_ptr()) as *const u8)) };
                        return ((12 as i32)).wrapping_neg();
                    }
                } else {
                    req = ((msg) as *mut qseecom_send_modfd_cmd_req);
                }
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < ((4 as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (((((*(data)).r#type) != ((((2 as i32)) as u32)))) && (((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd) > ((0 as i32))))) {
                    ion_fd = ((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd;
                    field = ((((*(req)).cmd_req_buf) as *mut u8)).wrapping_offset((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as isize);
                } else {
                    if (((((*(data)).r#type) == ((((2 as i32)) as u32)))) && (((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd) > ((0 as i32))))) {
                        ion_fd = ((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd;
                        field = ((((((*(lstnr_resp)).resp_buf_ptr) as *mut u8).wrapping_offset((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as isize) as *mut core::ffi::c_void)) as *mut u8);
                    } else {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                ret = qseecom_dmabuf_map(ion_fd, (((&raw mut (sg_ptr))) as *mut *mut sg_table), (((&raw mut (attach))) as *mut *mut dma_buf_attachment), (((&raw mut (dmabuf))) as *mut *mut dma_buf));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: IOn client could not retrieve sg table\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf_64\0".as_ptr()) as *const u8)) };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((*(sg_ptr)).nents) == ((0 as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Num of scattered entries is 0\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf_64\0".as_ptr()) as *const u8)) };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((*(sg_ptr)).nents) > ((((4096 as i32)) as u32))) {
                    { {
}
_printk(((b"\x014QSEECOM: %s: Num of scattered entries\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf_64\0".as_ptr()) as *const u8)) };
                    { {
}
_printk(((b"\x014QSEECOM: %s:  (%d) is greater than %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf_64\0".as_ptr()) as *const u8), (*(sg_ptr)).nents, (4096 as i32)) };
                    if cleanup {
                        if (((((((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).is_sec_buf_fd) as i32)) != 0) && (!(((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).vbase).is_null())) {
                            dma_free_coherent((qseecom).dev, ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).size, ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).vbase, ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).pbase);
                        }
                        memset((((((((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))) as *mut qseecom_sec_buf_fd_info)) as *mut core::ffi::c_void), (0 as i32), (56u64));
                    } else {
                        ret = __qseecom_allocate_sg_list_buffer(data, field, ((i) as u32), sg_ptr);
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013QSEECOM: %s: Failed to allocate sg list buffer\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf_64\0".as_ptr()) as *const u8)) };
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                    }
                    len = (((28u64)) as u32);
                    sg = (*(sg_ptr)).sgl;
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                sg = (*(sg_ptr)).sgl;
                if (((*(sg_ptr)).nents) == ((((1 as i32)) as u32))) {
                    if (__boundary_checks_offset(req, lstnr_resp, data, i, (8u64))) != 0 {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    update_64bit = ((field) as *mut u64);
                    (*(update_64bit)) = (if (((cleanup) as i32)) != 0 { (0 as u64) } else { (*((*(sg_ptr)).sgl)).dma_address });
                    { let __old = len; let __nv = __old.wrapping_add((*(sg)).length); len = __nv; __nv };
                } else {
                    j = (0 as i32);
                    if (__boundary_checks_offset(req, lstnr_resp, data, i, (((12u64)).wrapping_mul((((*(sg_ptr)).nents) as u64))))) != 0 {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    update_64bit__1 = ((field) as *mut qseecom_sg_entry_64bit);
                    {
                        j = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*(sg_ptr)).nents))) { break '__kf_loop_1; }
                            core::ptr::write_unaligned(((&raw mut (*(update_64bit__1)).phys_addr)) as *mut u64, (if (((cleanup) as i32)) != 0 { (0 as u64) } else { (*(sg)).dma_address }));
                            core::ptr::write_unaligned(((&raw mut (*(update_64bit__1)).len)) as *mut u32, (if (((cleanup) as i32)) != 0 { (0 as u32) } else { (*(sg)).length }));
                            { let __old = update_64bit__1; let __nv = (__old).wrapping_offset(1); update_64bit__1 = __nv; __old };
                            { let __old = len; let __nv = __old.wrapping_add((*(sg)).length); len = __nv; __nv };
                            sg = sg_next(sg);
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: out
            2 => {
                if cleanup {
                    ret = qseecom_dmabuf_cache_operations(dmabuf, (((1 as i32)) as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf_64\0".as_ptr()) as *const u8), ret) };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                } else {
                    ret = qseecom_dmabuf_cache_operations(dmabuf, (0 as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_cmd_buf_64\0".as_ptr()) as *const u8), ret) };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    if (((*(data)).r#type) == ((((1 as i32)) as u32))) {
                        offset = ((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset;
                        ((*((*(data)).sglistinfo_ptr).wrapping_offset((i) as isize))).indexAndFlags = (((((((((((((((*(sg_ptr)).nents) == ((((1 as i32)) as u32)))) as i32)) & ((1 as i32)))) << (((31 as i32)) as u32))) | ((1073741824 as i32)))) as u32)) | (((offset) & ((((1073741823 as i32)) as u32)))));
                        ((*((*(data)).sglistinfo_ptr).wrapping_offset((i) as isize))).sizeOrCount = (if (((*(sg_ptr)).nents) == ((((1 as i32)) as u32))) { (*(sg)).length } else { (*(sg_ptr)).nents });
                        (*(data)).sglist_cnt = ((((i).wrapping_add((1 as i32)))) as u32);
                    } else {
                        offset = ((((((((((*((((&raw mut (*(lstnr_resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as u64)).wrapping_add((((*(lstnr_resp)).resp_buf_ptr) as u64)))).wrapping_sub((((*(this_lstnr)).sb_virt) as u64)))) as u32);
                        ((*((*(this_lstnr)).sglistinfo_ptr).wrapping_offset((i) as isize))).indexAndFlags = (((((((((((((((*(sg_ptr)).nents) == ((((1 as i32)) as u32)))) as i32)) & ((1 as i32)))) << (((31 as i32)) as u32))) | ((1073741824 as i32)))) as u32)) | (((offset) & ((((1073741823 as i32)) as u32)))));
                        ((*((*(this_lstnr)).sglistinfo_ptr).wrapping_offset((i) as isize))).sizeOrCount = (if (((*(sg_ptr)).nents) == ((((1 as i32)) as u32))) { (*(sg)).length } else { (*(sg_ptr)).nents });
                        (*(this_lstnr)).sglist_cnt = ((((i).wrapping_add((1 as i32)))) as u32);
                    }
                }
                qseecom_dmabuf_unmap(sg_ptr, attach, dmabuf);
                sg_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                return ret;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: err
            5 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                        if (((((((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).is_sec_buf_fd) as i32)) != 0) && (!(((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).vbase).is_null())) {
                            dma_free_coherent((qseecom).dev, ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).size, ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).vbase, ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).pbase);
                        }
                        memset((((((((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))) as *mut qseecom_sec_buf_fd_info)) as *mut core::ffi::c_void), (0 as i32), (56u64));
                    }
                }
                if (!(IS_ERR_OR_NULL(((sg_ptr) as *const core::ffi::c_void)))) {
                    qseecom_dmabuf_unmap(sg_ptr, attach, dmabuf);
                    {
                        sg_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                        attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                        dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                    }
                }
                return ((12 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4527
unsafe extern "C" fn __qseecom_send_modfd_cmd(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void, mut is_64bit_addr: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut req: qseecom_send_modfd_cmd_req = core::mem::zeroed::<qseecom_send_modfd_cmd_req>();
    let mut send_cmd_req: qseecom_send_cmd_req = core::mem::zeroed::<qseecom_send_cmd_req>();
    let mut origin_req_buf_kvirt: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut origin_rsp_buf_kvirt: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pa: u64 = 0 as u64;
    let mut va: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_out: {
        ret = (0 as i32);
        va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        {
            ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_send_modfd_cmd_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (64u64))) as i32);
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_modfd_cmd\0".as_ptr()) as *const u8)) };
            return ret;
        }
        (send_cmd_req).cmd_req_buf = (req).cmd_req_buf;
        (send_cmd_req).cmd_req_len = (req).cmd_req_len;
        (send_cmd_req).resp_buf = (req).resp_buf;
        (send_cmd_req).resp_len = (req).resp_len;
        if (__validate_send_cmd_inputs(data, (((&raw mut (send_cmd_req))) as *mut qseecom_send_cmd_req))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (req).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) >= ((req).cmd_req_len)) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Invalid offset %d = 0x%x\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_modfd_cmd\0".as_ptr()) as *const u8), i, ((*((((&raw mut (req).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
        origin_req_buf_kvirt = ((__qseecom_uvirt_to_kvirt(data, (((req).cmd_req_buf) as u64))) as *mut core::ffi::c_void);
        origin_rsp_buf_kvirt = ((__qseecom_uvirt_to_kvirt(data, (((req).resp_buf) as u64))) as *mut core::ffi::c_void);
        ret = __qseecom_alloc_coherent_buf((((req).cmd_req_len).wrapping_add((req).resp_len)), (((&raw mut (va))) as *mut *mut u8), (((&raw mut (pa))) as *mut u64));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: Failed to allocate coherent buf, ret %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_modfd_cmd\0".as_ptr()) as *const u8), ret) };
            return ret;
        }
        (req).cmd_req_buf = ((va) as *mut core::ffi::c_void);
        (send_cmd_req).cmd_req_buf = ((pa) as *mut core::ffi::c_void);
        (req).resp_buf = (((va).wrapping_offset(((req).cmd_req_len) as isize)) as *mut core::ffi::c_void);
        (send_cmd_req).resp_buf = (((((pa) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((req).cmd_req_len) as isize) as *mut core::ffi::c_void);
        memcpy((req).cmd_req_buf, ((origin_req_buf_kvirt) as *const core::ffi::c_void), (((req).cmd_req_len) as u64));
        memcpy((req).resp_buf, ((origin_rsp_buf_kvirt) as *const core::ffi::c_void), (((req).resp_len) as u64));
        if (!(is_64bit_addr)) {
            ret = __qseecom_update_cmd_buf((((((&raw mut (req))) as *mut qseecom_send_modfd_cmd_req)) as *mut core::ffi::c_void), ((0 as i32)) != 0, data);
            if (ret) != 0 {
                break '__lbl_out;
            }
            ret = __qseecom_send_cmd(data, (((&raw mut (send_cmd_req))) as *mut qseecom_send_cmd_req), ((1 as i32)) != 0);
            if (ret) != 0 {
                break '__lbl_out;
            }
            ret = __qseecom_update_cmd_buf((((((&raw mut (req))) as *mut qseecom_send_modfd_cmd_req)) as *mut core::ffi::c_void), ((1 as i32)) != 0, data);
            if (ret) != 0 {
                break '__lbl_out;
            }
        } else {
            ret = __qseecom_update_cmd_buf_64((((((&raw mut (req))) as *mut qseecom_send_modfd_cmd_req)) as *mut core::ffi::c_void), ((0 as i32)) != 0, data);
            if (ret) != 0 {
                break '__lbl_out;
            }
            ret = __qseecom_send_cmd(data, (((&raw mut (send_cmd_req))) as *mut qseecom_send_cmd_req), ((1 as i32)) != 0);
            if (ret) != 0 {
                break '__lbl_out;
            }
            ret = __qseecom_update_cmd_buf_64((((((&raw mut (req))) as *mut qseecom_send_modfd_cmd_req)) as *mut core::ffi::c_void), ((1 as i32)) != 0, data);
            if (ret) != 0 {
                break '__lbl_out;
            }
        }
        memcpy(origin_rsp_buf_kvirt, (((req).resp_buf) as *const core::ffi::c_void), (((req).resp_len) as u64));
        memcpy(origin_req_buf_kvirt, (((req).cmd_req_buf) as *const core::ffi::c_void), (((req).cmd_req_len) as u64));
    } // label: out
    if !((req).cmd_req_buf).is_null() {
        __qseecom_free_coherent_buf((((req).cmd_req_len).wrapping_add((req).resp_len)), (((req).cmd_req_buf) as *mut u8), (((send_cmd_req).cmd_req_buf) as u64));
    }
    return ret;
    0 as i32
}

// source line 4620
unsafe extern "C" fn qseecom_send_modfd_cmd(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    return __qseecom_send_modfd_cmd(data, argp, ((0 as i32)) != 0);
}

// source line 4626
unsafe extern "C" fn qseecom_send_modfd_cmd_64(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    return __qseecom_send_modfd_cmd(data, argp, ((1 as i32)) != 0);
}

// source line 4634
unsafe extern "C" fn __qseecom_listener_has_rcvd_req(mut data: *mut qseecom_dev_handle, mut svc: *mut qseecom_registered_listener_list) -> i32 {
    let mut ret: i32 = (((((*(svc)).rcv_req_flag) == ((1 as i32)))) as i32);
    return (((((ret) != 0) || (((*(data)).abort) != 0))) as i32);
}

// source line 4643
unsafe extern "C" fn qseecom_receive_req(mut data: *mut qseecom_dev_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut this_lstnr: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                this_lstnr = __qseecom_find_svc(((((*(data)).listener).id) as i32));
                if (!(!(this_lstnr).is_null())) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Invalid listener ID\n\0".as_ptr()) as *const u8), ((b"qseecom_receive_req\0".as_ptr()) as *const u8)) };
                    mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                    return ((61 as i32)).wrapping_neg();
                }
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                '__kf_loop_1: while ((1 as i32)) != 0 {
                    if ({ let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((__qseecom_listener_has_rcvd_req(data, this_lstnr)) != 0)) {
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
        __int = prepare_to_wait_event((((&raw mut (*(this_lstnr)).rcv_req_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (__qseecom_listener_has_rcvd_req(data, this_lstnr)) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (__qseecom_listener_has_rcvd_req(data, this_lstnr)) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(this_lstnr)).rcv_req_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret }) != 0 {
                        (0 as i32);
                        return ((512 as i32)).wrapping_neg();
                    }
                    if ((*(data)).abort) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Aborting Listener Service = %d\n\0".as_ptr()) as *const u8), ((b"qseecom_receive_req\0".as_ptr()) as *const u8), ((*(data)).listener).id) };
                        return ((19 as i32)).wrapping_neg();
                    }
                    mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                    (*(this_lstnr)).rcv_req_flag = (0 as i32);
                    mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                    break '__kf_loop_1;
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4680
unsafe extern "C" fn __qseecom_is_fw_image_valid(mut fw_entry: *const firmware) -> bool {
    let mut app_arch: u8 = (0 as u8);
    let mut ehdr: *mut elf32_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_hdr);
    let mut ehdr64: *mut elf64_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf64_hdr);
    app_arch = (*(((((*(fw_entry)).data).wrapping_offset(((4 as i32)) as isize)) as *mut u8)));
    match ((((app_arch) as i32)) as i128) {
        1 => '__kf_sw_1: {
            {
                ehdr = (((*(fw_entry)).data) as *mut elf32_hdr);
                if (((*(fw_entry)).size) < ((52u64))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: %s: Not big enough to be an elf32 header\n\0".as_ptr()) as *const u8), ((b"__qseecom_is_fw_image_valid\0".as_ptr()) as *const u8), (*((qseecom).pdev)).init_name) };
                    return ((0 as i32)) != 0;
                }
                if (memcmp((((((&raw mut (*(ehdr)).e_ident)) as *mut u8)) as *const core::ffi::c_void), ((b"\x7fELF\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: %s: Not an elf32 header\n\0".as_ptr()) as *const u8), ((b"__qseecom_is_fw_image_valid\0".as_ptr()) as *const u8), (*((qseecom).pdev)).init_name) };
                    return ((0 as i32)) != 0;
                }
                if (((((*(ehdr)).e_phnum) as i32)) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: %s: No loadable segments\n\0".as_ptr()) as *const u8), ((b"__qseecom_is_fw_image_valid\0".as_ptr()) as *const u8), (*((qseecom).pdev)).init_name) };
                    return ((0 as i32)) != 0;
                }
                if (((((((32u64)).wrapping_mul((((*(ehdr)).e_phnum) as u64)))).wrapping_add((52u64)))) > ((*(fw_entry)).size)) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: %s: Program headers not within mdt\n\0".as_ptr()) as *const u8), ((b"__qseecom_is_fw_image_valid\0".as_ptr()) as *const u8), (*((qseecom).pdev)).init_name) };
                    return ((0 as i32)) != 0;
                }
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                ehdr64 = (((*(fw_entry)).data) as *mut elf64_hdr);
                if (((*(fw_entry)).size) < ((64u64))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: %s: Not big enough to be an elf64 header\n\0".as_ptr()) as *const u8), ((b"__qseecom_is_fw_image_valid\0".as_ptr()) as *const u8), (*((qseecom).pdev)).init_name) };
                    return ((0 as i32)) != 0;
                }
                if (memcmp((((((&raw mut (*(ehdr64)).e_ident)) as *mut u8)) as *const core::ffi::c_void), ((b"\x7fELF\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: %s: Not an elf64 header\n\0".as_ptr()) as *const u8), ((b"__qseecom_is_fw_image_valid\0".as_ptr()) as *const u8), (*((qseecom).pdev)).init_name) };
                    return ((0 as i32)) != 0;
                }
                if (((((*(ehdr64)).e_phnum) as i32)) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: %s: No loadable segments\n\0".as_ptr()) as *const u8), ((b"__qseecom_is_fw_image_valid\0".as_ptr()) as *const u8), (*((qseecom).pdev)).init_name) };
                    return ((0 as i32)) != 0;
                }
                if (((((((56u64)).wrapping_mul((((*(ehdr64)).e_phnum) as u64)))).wrapping_add((64u64)))) > ((*(fw_entry)).size)) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: %s: Program headers not within mdt\n\0".as_ptr()) as *const u8), ((b"__qseecom_is_fw_image_valid\0".as_ptr()) as *const u8), (*((qseecom).pdev)).init_name) };
                    return ((0 as i32)) != 0;
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013QSEECOM: %s: QSEE app arch %u is not supported\n\0".as_ptr()) as *const u8), ((b"__qseecom_is_fw_image_valid\0".as_ptr()) as *const u8), ((app_arch) as i32)) };
                return ((0 as i32)) != 0;
            }
        },
    }
    return ((1 as i32)) != 0;
}

// source line 4747
unsafe extern "C" fn __qseecom_get_fw_size(mut appname: *const u8, mut fw_size: *mut u32, mut app_arch: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut fw_name: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut ehdr: *mut elf32_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_hdr);
    let mut ehdr64: *mut elf64_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf64_hdr);
    let mut num_images: i32 = 0 as i32;
    '__lbl_err: {
        ret = ((1 as i32)).wrapping_neg();
        i = (0 as i32);
        rc = (0 as i32);
        fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        num_images = (0 as i32);
        snprintf((((&raw mut (fw_name))) as *mut u8), (64u64), ((b"%s.mdt\0".as_ptr()) as *const u8), appname);
        rc = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (fw_name))) as *mut u8)) as *const u8), (qseecom).pdev);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: error with firmware_request_nowarn, rc = %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_fw_size\0".as_ptr()) as *const u8), rc) };
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if (!(__qseecom_is_fw_image_valid(fw_entry))) {
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(app_arch)) = (((*(((((*(fw_entry)).data).wrapping_offset(((4 as i32)) as isize)) as *mut u8)))) as u32);
        (*(fw_size)) = (((*(fw_entry)).size) as u32);
        if (((*(app_arch))) == ((((1 as i32)) as u32))) {
            ehdr = (((*(fw_entry)).data) as *mut elf32_hdr);
            num_images = (((*(ehdr)).e_phnum) as i32);
        } else {
            if (((*(app_arch))) == ((((2 as i32)) as u32))) {
                ehdr64 = (((*(fw_entry)).data) as *mut elf64_hdr);
                num_images = (((*(ehdr64)).e_phnum) as i32);
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: QSEE %s app, arch %u is not supported\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_fw_size\0".as_ptr()) as *const u8), appname, (*(app_arch))) };
                ret = ((5 as i32)).wrapping_neg();
                break '__lbl_err;
            }
        }
        (0 as i32);
        release_firmware(fw_entry);
        fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_images))) { break '__kf_loop_1; }
                memset((((((&raw mut (fw_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (64u64));
                snprintf((((&raw mut (fw_name))) as *mut u8), (64 as u64), ((b"%s.b%02d\0".as_ptr()) as *const u8), appname, i);
                ret = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (fw_name))) as *mut u8)) as *const u8), (qseecom).pdev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                if (((((*(fw_size))) as u64)) > ((((((!((0 as u32)))) as u64)).wrapping_sub((*(fw_entry)).size)))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: QSEE %s app file size overflow\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_fw_size\0".as_ptr()) as *const u8), appname) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                { let __lp = (fw_size) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(fw_entry)).size) as u32)); *__lp = __nv; __nv };
                release_firmware(fw_entry);
                fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            }
        }
        return ret;
    } // label: err
    if !(fw_entry).is_null() {
        release_firmware(fw_entry);
    }
    (*(fw_size)) = (0 as u32);
    return ret;
    0 as i32
}

// source line 4810
unsafe extern "C" fn __qseecom_get_fw_data(mut appname: *const u8, mut img_data: *mut u8, mut fw_size: u32, mut load_req: *mut qseecom_load_app_ireq) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut fw_name: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut img_data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ehdr: *mut elf32_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_hdr);
    let mut ehdr64: *mut elf64_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf64_hdr);
    let mut num_images: i32 = 0 as i32;
    let mut app_arch: u8 = 0 as u8;
    '__lbl_err: {
        ret = ((1 as i32)).wrapping_neg();
        i = (0 as i32);
        rc = (0 as i32);
        fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        img_data_ptr = img_data;
        num_images = (0 as i32);
        app_arch = (0 as u8);
        snprintf((((&raw mut (fw_name))) as *mut u8), (64u64), ((b"%s.mdt\0".as_ptr()) as *const u8), appname);
        rc = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (fw_name))) as *mut u8)) as *const u8), (qseecom).pdev);
        if (rc) != 0 {
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        core::ptr::write_unaligned(((&raw mut (*(load_req)).img_len)) as *mut u32, (((*(fw_entry)).size) as u32));
        if ((core::ptr::read_unaligned(((&raw mut (*(load_req)).img_len)) as *const u32)) > (fw_size)) {
            { {
}
_printk(((b"\x013QSEECOM: %s: app %s size %zu is larger than buf size %u\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_fw_data\0".as_ptr()) as *const u8), appname, (*(fw_entry)).size, fw_size) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        memcpy(((img_data_ptr) as *mut core::ffi::c_void), (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
        img_data_ptr = (img_data_ptr).wrapping_offset(((*(fw_entry)).size) as isize);
        core::ptr::write_unaligned(((&raw mut (*(load_req)).mdt_len)) as *mut u32, (((*(fw_entry)).size) as u32));
        app_arch = (*(((((*(fw_entry)).data).wrapping_offset(((4 as i32)) as isize)) as *mut u8)));
        if ((((app_arch) as i32)) == ((1 as i32))) {
            ehdr = (((*(fw_entry)).data) as *mut elf32_hdr);
            num_images = (((*(ehdr)).e_phnum) as i32);
        } else {
            if ((((app_arch) as i32)) == ((2 as i32))) {
                ehdr64 = (((*(fw_entry)).data) as *mut elf64_hdr);
                num_images = (((*(ehdr64)).e_phnum) as i32);
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: QSEE %s app, arch %u is not supported\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_fw_data\0".as_ptr()) as *const u8), appname, ((app_arch) as i32)) };
                ret = ((5 as i32)).wrapping_neg();
                break '__lbl_err;
            }
        }
        release_firmware(fw_entry);
        fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_images))) { break '__kf_loop_1; }
                snprintf((((&raw mut (fw_name))) as *mut u8), (64 as u64), ((b"%s.b%02d\0".as_ptr()) as *const u8), appname, i);
                ret = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (fw_name))) as *mut u8)) as *const u8), (qseecom).pdev);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Failed to locate blob %s\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_fw_data\0".as_ptr()) as *const u8), (((&raw mut (fw_name))) as *mut u8)) };
                    break '__lbl_err;
                }
                if (((((*(fw_entry)).size) > ((((((!((0 as u32)))).wrapping_sub(core::ptr::read_unaligned(((&raw mut (*(load_req)).img_len)) as *const u32)))) as u64)))) || ((((((*(fw_entry)).size).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(load_req)).img_len)) as *const u32)) as u64)))) > (((fw_size) as u64))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Invalid file size for %s\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_fw_data\0".as_ptr()) as *const u8), (((&raw mut (fw_name))) as *mut u8)) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                memcpy(((img_data_ptr) as *mut core::ffi::c_void), (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
                img_data_ptr = (img_data_ptr).wrapping_offset(((*(fw_entry)).size) as isize);
                { let __up = ((&raw mut (*(load_req)).img_len)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add((((*(fw_entry)).size) as u32)); core::ptr::write_unaligned(__up, __nv); __nv };
                release_firmware(fw_entry);
                fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            }
        }
        return ret;
    } // label: err
    release_firmware(fw_entry);
    return ret;
    0 as i32
}

// source line 4882
unsafe extern "C" fn __qseecom_alloc_coherent_buf(mut size: u32, mut vaddr: *mut *mut u8, mut paddr: *mut u64) -> i32 {
    let mut coh_pmem: u64 = 0 as u64;
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    size = ((((((((size) as u64)).wrapping_add((4096 as u64)))) & ((!((4095 as u64)))))) as u32);
    buf = dma_alloc_coherent((qseecom).dev, ((size) as u64), (((&raw mut (coh_pmem))) as *mut u64), (3264 as u32));
    if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(vaddr)) = ((buf) as *mut u8);
    (*(paddr)) = coh_pmem;
    return (0 as i32);
}

// source line 4900
unsafe extern "C" fn __qseecom_free_coherent_buf(mut size: u32, mut vaddr: *mut u8, mut paddr: u64) {
    if (!(!(vaddr).is_null())) {
        return;
    }
    size = ((((((((size) as u64)).wrapping_add((4096 as u64)))) & ((!((4095 as u64)))))) as u32);
    dma_free_coherent((qseecom).dev, ((size) as u64), ((vaddr) as *mut core::ffi::c_void), paddr);
}

// source line 5056
unsafe extern "C" fn qseecom_load_commonlib_image(mut data: *mut qseecom_dev_handle, mut cmnlib_name: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut fw_size: u32 = 0 as u32;
    let mut load_req: qseecom_load_app_ireq = core::mem::zeroed::<qseecom_load_app_ireq>();
    let mut load_req_64bit: qseecom_load_app_64bit_ireq = core::mem::zeroed::<qseecom_load_app_64bit_ireq>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut img_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pa: u64 = 0 as u64;
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    let mut app_arch: u32 = 0 as u32;
    '__lbl_exit_free_img_data: {
        '__lbl_exit_unregister_bus_bw_need: {
            '__lbl_exit_disable_clk_vote: {
                ret = (0 as i32);
                fw_size = (0 as u32);
                load_req = { let mut __init: qseecom_load_app_ireq = core::mem::zeroed();
__init.qsee_cmd_id = (0 as u32);
__init.mdt_len = (0 as u32);
__init.img_len = (0 as u32);
__init.phy_addr = (0 as u32);
__init };
                load_req_64bit = { let mut __init: qseecom_load_app_64bit_ireq = core::mem::zeroed();
__init.qsee_cmd_id = (0 as u32);
__init.mdt_len = (0 as u32);
__init.img_len = (0 as u32);
__init.phy_addr = (0 as u64);
__init };
                img_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                pa = (0 as u64);
                cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                app_arch = (0 as u32);
                if (!(!(cmnlib_name).is_null())) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: cmnlib_name is NULL\n\0".as_ptr()) as *const u8), ((b"qseecom_load_commonlib_image\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((strlen(((cmnlib_name) as *const u8))) >= ((((64 as i32)) as u64))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: The cmnlib_name (%s) with length %zu is not valid\n\0".as_ptr()) as *const u8), ((b"qseecom_load_commonlib_image\0".as_ptr()) as *const u8), cmnlib_name, strlen(((cmnlib_name) as *const u8))) };
                    return ((22 as i32)).wrapping_neg();
                }
                if (__qseecom_get_fw_size(((cmnlib_name) as *const u8), (((&raw mut (fw_size))) as *mut u32), (((&raw mut (app_arch))) as *mut u32))) != 0 {
                    return ((5 as i32)).wrapping_neg();
                }
                ret = __qseecom_alloc_coherent_buf(fw_size, (((&raw mut (img_data))) as *mut *mut u8), (((&raw mut (pa))) as *mut u64));
                if (ret) != 0 {
                    return ((5 as i32)).wrapping_neg();
                }
                ret = __qseecom_get_fw_data(((cmnlib_name) as *const u8), img_data, fw_size, (((&raw mut (load_req))) as *mut qseecom_load_app_ireq));
                if (ret) != 0 {
                    ret = ((5 as i32)).wrapping_neg();
                    break '__lbl_exit_free_img_data;
                }
                if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (load_req).phy_addr)) as *mut u32, ((pa) as u32));
                    core::ptr::write_unaligned(((&raw mut (load_req).qsee_cmd_id)) as *mut u32, (11 as u32));
                    cmd_buf = (((((&raw mut (load_req))) as *mut qseecom_load_app_ireq)) as *mut core::ffi::c_void);
                    cmd_len = (16u64);
                } else {
                    core::ptr::write_unaligned(((&raw mut (load_req_64bit).phy_addr)) as *mut u64, pa);
                    core::ptr::write_unaligned(((&raw mut (load_req_64bit).qsee_cmd_id)) as *mut u32, (11 as u32));
                    core::ptr::write_unaligned(((&raw mut (load_req_64bit).img_len)) as *mut u32, core::ptr::read_unaligned(((&raw mut (load_req).img_len)) as *const u32));
                    core::ptr::write_unaligned(((&raw mut (load_req_64bit).mdt_len)) as *mut u32, core::ptr::read_unaligned(((&raw mut (load_req).mdt_len)) as *const u32));
                    cmd_buf = (((((&raw mut (load_req_64bit))) as *mut qseecom_load_app_64bit_ireq)) as *mut core::ffi::c_void);
                    cmd_len = (20u64);
                }
                if (qseecom).support_bus_scaling {
                    mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                    ret = __qseecom_register_bus_bandwidth_needs(data, (((2 as i32)) as u32));
                    mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                    if (ret) != 0 {
                        ret = ((5 as i32)).wrapping_neg();
                        break '__lbl_exit_free_img_data;
                    }
                }
                ret = __qseecom_enable_clk_scale_up(data);
                if (ret) != 0 {
                    ret = ((5 as i32)).wrapping_neg();
                    break '__lbl_exit_unregister_bus_bw_need;
                }
                ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: scm_call to load failed : ret %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_commonlib_image\0".as_ptr()) as *const u8), ret) };
                    ret = ((5 as i32)).wrapping_neg();
                    break '__lbl_exit_disable_clk_vote;
                }
                match ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i128) {
                    0 => '__kf_sw_1: {
                        break '__kf_sw_1;
                    },
                    4294967295 => '__kf_sw_1: {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm call failed w/response result%d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_commonlib_image\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_disable_clk_vote;
                    },
                    1 => '__kf_sw_1: {
                        ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd failed err: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_commonlib_image\0".as_ptr()) as *const u8), ret) };
                            break '__lbl_exit_disable_clk_vote;
                        }
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm call return unknown response %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_commonlib_image\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_disable_clk_vote;
                    },
                }
            } // label: exit_disable_clk_vote
            __qseecom_disable_clk_scale_down(data);
        } // label: exit_unregister_bus_bw_need
        if (qseecom).support_bus_scaling {
            mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            qseecom_unregister_bus_bandwidth_needs(data);
            mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
        }
    } // label: exit_free_img_data
    if !(img_data).is_null() {
        __qseecom_free_coherent_buf(fw_size, img_data, pa);
    }
    return ret;
    0 as i32
}

// source line 5168
unsafe extern "C" fn qseecom_unload_commonlib_image() -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut unload_req: qseecom_unload_lib_image_ireq = { let mut __init: qseecom_unload_lib_image_ireq = core::mem::zeroed();
__init.qsee_cmd_id = (0 as u32);
__init };
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    core::ptr::write_unaligned(((&raw mut (unload_req).qsee_cmd_id)) as *mut u32, (12 as u32));
    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (unload_req))) as *mut qseecom_unload_lib_image_ireq)) as *const core::ffi::c_void), (4u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call to unload lib failed : ret %d\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_commonlib_image\0".as_ptr()) as *const u8), ret) };
        ret = ((5 as i32)).wrapping_neg();
    } else {
        match ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i128) {
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            4294967295 => '__kf_sw_1: {
                { {
}
_printk(((b"\x013QSEECOM: %s: scm fail resp.result QSEOS_RESULT FAILURE\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_commonlib_image\0".as_ptr()) as *const u8)) };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013QSEECOM: %s: scm call return unknown response %d\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_commonlib_image\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    }
    return ret;
}

// source line 5642
unsafe extern "C" fn qseecom_send_resp() -> i32 {
    (qseecom).send_resp_flag = (1 as i32);
    __wake_up((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 5649
unsafe extern "C" fn qseecom_reentrancy_send_resp(mut data: *mut qseecom_dev_handle) -> i32 {
    let mut this_lstnr: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    (0 as i32);
    this_lstnr = __qseecom_find_svc(((((*(data)).listener).id) as i32));
    if ((this_lstnr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list))) {
        return ((22 as i32)).wrapping_neg();
    }
    (qseecom).send_resp_flag = (1 as i32);
    (*(this_lstnr)).send_resp_flag = (1 as i32);
    __wake_up((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 5663
unsafe extern "C" fn __validate_send_modfd_resp_inputs(mut data: *mut qseecom_dev_handle, mut resp: *mut qseecom_send_modfd_listener_resp, mut this_lstnr: *mut qseecom_registered_listener_list) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(data).is_null()))) || ((!(!(resp).is_null()))))) || ((!(!(this_lstnr).is_null())))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: listener handle or resp msg is null\n\0".as_ptr()) as *const u8), ((b"__validate_send_modfd_resp_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(resp)).resp_buf_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: resp buffer is null\n\0".as_ptr()) as *const u8), ((b"__validate_send_modfd_resp_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(resp)).resp_len) == ((0 as u32)))) || ((((((*(resp)).resp_len) as u64)) > ((*(this_lstnr)).sb_length)))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: resp buf length %d not valid\n\0".as_ptr()) as *const u8), ((b"__validate_send_modfd_resp_inputs\0".as_ptr()) as *const u8), (*(resp)).resp_len) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(resp)).resp_buf_ptr) as u64)) > ((((!((0 as u64)))).wrapping_sub((((*(resp)).resp_len) as u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in resp_len & resp_buf\n\0".as_ptr()) as *const u8), ((b"__validate_send_modfd_resp_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(this_lstnr)).user_virt_sb_base) as u64)) > ((((!((0 as u64)))).wrapping_sub((*(this_lstnr)).sb_length)))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in user_virt_sb_base & sb_length\n\0".as_ptr()) as *const u8), ((b"__validate_send_modfd_resp_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((*(resp)).resp_buf_ptr) as u64)) < ((((*(this_lstnr)).user_virt_sb_base) as u64)))) || ((((((*(resp)).resp_buf_ptr) as u64)) >= ((((((*(this_lstnr)).user_virt_sb_base) as u64)).wrapping_add((*(this_lstnr)).sb_length))))))) || ((((((((*(resp)).resp_buf_ptr) as u64)).wrapping_add((((*(resp)).resp_len) as u64)))) > ((((((*(this_lstnr)).user_virt_sb_base) as u64)).wrapping_add((*(this_lstnr)).sb_length)))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: resp buf is out of shared buffer region\n\0".as_ptr()) as *const u8), ((b"__validate_send_modfd_resp_inputs\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) >= ((*(resp)).resp_len)) {
                { {
}
_printk(((b"\x013QSEECOM: %s: Invalid offset %d = 0x%x\n\0".as_ptr()) as *const u8), ((b"__validate_send_modfd_resp_inputs\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(resp)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 5719
unsafe extern "C" fn __qseecom_send_modfd_resp(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void, mut is_64bit_addr: bool) -> i32 {
    let mut resp: qseecom_send_modfd_listener_resp = core::mem::zeroed::<qseecom_send_modfd_listener_resp>();
    let mut this_lstnr: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    let mut ret: i32 = (0 as i32);
    {
        ret = ((copy_from_user((((((&raw mut (resp))) as *mut qseecom_send_modfd_listener_resp)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (48u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_modfd_resp\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    this_lstnr = __qseecom_find_svc(((((*(data)).listener).id) as i32));
    if ((this_lstnr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (__validate_send_modfd_resp_inputs(data, (((&raw mut (resp))) as *mut qseecom_send_modfd_listener_resp), this_lstnr)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    (resp).resp_buf_ptr = ((((*(this_lstnr)).sb_virt).wrapping_offset((((((((((resp).resp_buf_ptr) as usize as isize).wrapping_sub(((*(this_lstnr)).user_virt_sb_base) as usize as isize))) as i64)) as u64)) as isize)) as *mut core::ffi::c_void);
    if (!(is_64bit_addr)) {
        ret = __qseecom_update_cmd_buf((((((&raw mut (resp))) as *mut qseecom_send_modfd_listener_resp)) as *mut core::ffi::c_void), ((0 as i32)) != 0, data);
    } else {
        ret = __qseecom_update_cmd_buf_64((((((&raw mut (resp))) as *mut qseecom_send_modfd_listener_resp)) as *mut core::ffi::c_void), ((0 as i32)) != 0, data);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: Failed to update cmd buf, ret %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_modfd_resp\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    (qseecom).send_resp_flag = (1 as i32);
    (*(this_lstnr)).send_resp_flag = (1 as i32);
    __wake_up((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 5756
unsafe extern "C" fn qseecom_send_modfd_resp(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    return __qseecom_send_modfd_resp(data, argp, ((0 as i32)) != 0);
}

// source line 5762
unsafe extern "C" fn qseecom_send_modfd_resp_64(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    return __qseecom_send_modfd_resp(data, argp, ((1 as i32)) != 0);
}

// source line 5768
unsafe extern "C" fn qseecom_get_qseos_version(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_qseos_version_req = core::mem::zeroed::<qseecom_qseos_version_req>();
    let mut ret: i32 = (0 as i32);
    {
        ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_qseos_version_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (4u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_get_qseos_version\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (req).qseos_version = (qseecom).qseos_version;
    {
        ret = ((copy_to_user(argp, (((((&raw mut (req))) as *mut qseecom_qseos_version_req)) as *const core::ffi::c_void), (4u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_to_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_get_qseos_version\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5788
unsafe extern "C" fn __qseecom_enable_clk(mut ce: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut qclk: *mut qseecom_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_clk);
    '__lbl_err: {
        '__lbl_ce_clk_err: {
            '__lbl_ce_bus_clk_err: {
                rc = (0 as i32);
                qclk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_clk);
                if (qseecom).no_clock_support {
                    return (0 as i32);
                }
                if ((ce) == ((0 as u32))) {
                    qclk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
                }
                if ((ce) == ((((1 as i32)) as u32))) {
                    qclk = (((&raw mut (qseecom).ce_drv)) as *mut qseecom_clk);
                }
                if ((qclk) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_clk))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: CLK type not supported\n\0".as_ptr()) as *const u8), ((b"__qseecom_enable_clk\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (clk_access_lock))) as *mut mutex));
                if (((((*(qclk)).clk_access_cnt) as u64)) == ((!((0 as u64))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: clk_access_cnt beyond limitation\n\0".as_ptr()) as *const u8), ((b"__qseecom_enable_clk\0".as_ptr()) as *const u8)) };
                    break '__lbl_err;
                }
                if (((*(qclk)).clk_access_cnt) > ((0 as u32))) {
                    { let __lp = ((&raw mut (*(qclk)).clk_access_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    mutex_unlock((((&raw mut (clk_access_lock))) as *mut mutex));
                    return rc;
                }
                if (((*(qclk)).ce_core_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                    rc = clk_prepare_enable((*(qclk)).ce_core_clk);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Unable to enable/prepare CE core clk\n\0".as_ptr()) as *const u8), ((b"__qseecom_enable_clk\0".as_ptr()) as *const u8)) };
                        break '__lbl_err;
                    }
                }
                if (((*(qclk)).ce_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                    rc = clk_prepare_enable((*(qclk)).ce_clk);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Unable to enable/prepare CE iface clk\n\0".as_ptr()) as *const u8), ((b"__qseecom_enable_clk\0".as_ptr()) as *const u8)) };
                        break '__lbl_ce_clk_err;
                    }
                }
                if (((*(qclk)).ce_bus_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                    rc = clk_prepare_enable((*(qclk)).ce_bus_clk);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Unable to enable/prepare CE bus clk\n\0".as_ptr()) as *const u8), ((b"__qseecom_enable_clk\0".as_ptr()) as *const u8)) };
                        break '__lbl_ce_bus_clk_err;
                    }
                }
                { let __lp = ((&raw mut (*(qclk)).clk_access_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                mutex_unlock((((&raw mut (clk_access_lock))) as *mut mutex));
                return (0 as i32);
            } // label: ce_bus_clk_err
            if (((*(qclk)).ce_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                clk_disable_unprepare((*(qclk)).ce_clk);
            }
        } // label: ce_clk_err
        if (((*(qclk)).ce_core_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_disable_unprepare((*(qclk)).ce_core_clk);
        }
    } // label: err
    mutex_unlock((((&raw mut (clk_access_lock))) as *mut mutex));
    return ((5 as i32)).wrapping_neg();
    0 as i32
}

// source line 5856
unsafe extern "C" fn __qseecom_disable_clk(mut ce: u32) {
    let mut qclk: *mut qseecom_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_clk);
    if (qseecom).no_clock_support {
        return;
    }
    if ((ce) == ((0 as u32))) {
        qclk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
    } else {
        qclk = (((&raw mut (qseecom).ce_drv)) as *mut qseecom_clk);
    }
    mutex_lock((((&raw mut (clk_access_lock))) as *mut mutex));
    if (((*(qclk)).clk_access_cnt) == ((0 as u32))) {
        mutex_unlock((((&raw mut (clk_access_lock))) as *mut mutex));
        return;
    }
    if (((*(qclk)).clk_access_cnt) == ((((1 as i32)) as u32))) {
        if (((*(qclk)).ce_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_disable_unprepare((*(qclk)).ce_clk);
        }
        if (((*(qclk)).ce_core_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_disable_unprepare((*(qclk)).ce_core_clk);
        }
        if (((*(qclk)).ce_bus_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_disable_unprepare((*(qclk)).ce_bus_clk);
        }
    }
    { let __lp = ((&raw mut (*(qclk)).clk_access_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (clk_access_lock))) as *mut mutex));
}

// source line 5887
unsafe extern "C" fn qsee_vote_for_clock(mut data: *mut qseecom_dev_handle, mut clk_type: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut qclk: *mut qseecom_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_clk);
    if (qseecom).no_clock_support {
        return (0 as i32);
    }
    qclk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
    if (!(((qseecom).qsee_perf_client) != 0)) {
        return ret;
    }
    match ((clk_type) as i128) {
        0 => '__kf_sw_1: {
            mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            if (!(((qseecom).qsee_bw_count) != 0)) {
                if (((qseecom).qsee_sfpb_bw_count) > ((0 as i32))) {
                    ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (3 as i32));
                } else {
                    if (((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                        ret = __qseecom_enable_clk((0 as u32));
                    }
                    if (!((ret) != 0)) {
                        ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (1 as i32));
                        if (((ret) != 0) && ((((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
                            __qseecom_disable_clk((0 as u32));
                        }
                    }
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: DFAB Bandwidth req failed (%d)\n\0".as_ptr()) as *const u8), ((b"qsee_vote_for_clock\0".as_ptr()) as *const u8), ret) };
                } else {
                    { let __lp = ((&raw mut (qseecom).qsee_bw_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    (*(data)).perf_enabled = ((1 as i32)) != 0;
                }
            } else {
                { let __lp = ((&raw mut (qseecom).qsee_bw_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(data)).perf_enabled = ((1 as i32)) != 0;
            }
            mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            if (!(((qseecom).qsee_sfpb_bw_count) != 0)) {
                if (((qseecom).qsee_bw_count) > ((0 as i32))) {
                    ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (3 as i32));
                } else {
                    if (((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                        ret = __qseecom_enable_clk((0 as u32));
                    }
                    if (!((ret) != 0)) {
                        ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (2 as i32));
                        if (((ret) != 0) && ((((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
                            __qseecom_disable_clk((0 as u32));
                        }
                    }
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: SFPB Bandwidth req failed (%d)\n\0".as_ptr()) as *const u8), ((b"qsee_vote_for_clock\0".as_ptr()) as *const u8), ret) };
                } else {
                    { let __lp = ((&raw mut (qseecom).qsee_sfpb_bw_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    (*(data)).fast_load_enabled = ((1 as i32)) != 0;
                }
            } else {
                { let __lp = ((&raw mut (qseecom).qsee_sfpb_bw_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(data)).fast_load_enabled = ((1 as i32)) != 0;
            }
            mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QSEECOM: %s: Clock type not defined\n\0".as_ptr()) as *const u8), ((b"qsee_vote_for_clock\0".as_ptr()) as *const u8)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 5971
unsafe extern "C" fn qsee_disable_clock_vote(mut data: *mut qseecom_dev_handle, mut clk_type: i32) {
    let mut ret: i32 = (0 as i32);
    let mut qclk: *mut qseecom_clk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
    if (qseecom).no_clock_support {
        return;
    }
    if (!(((qseecom).qsee_perf_client) != 0)) {
        return;
    }
    match ((clk_type) as i128) {
        0 => '__kf_sw_1: {
            mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            if (((qseecom).qsee_bw_count) == ((0 as i32))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: Client error.Extra call to disable DFAB clk\n\0".as_ptr()) as *const u8), ((b"qsee_disable_clock_vote\0".as_ptr()) as *const u8)) };
                mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                return;
            }
            if (((qseecom).qsee_bw_count) == ((1 as i32))) {
                if (((qseecom).qsee_sfpb_bw_count) > ((0 as i32))) {
                    ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (2 as i32));
                } else {
                    ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (0 as i32));
                    if (((!((ret) != 0))) && ((((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
                        __qseecom_disable_clk((0 as u32));
                    }
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: SFPB Bandwidth req fail (%d)\n\0".as_ptr()) as *const u8), ((b"qsee_disable_clock_vote\0".as_ptr()) as *const u8), ret) };
                } else {
                    { let __lp = ((&raw mut (qseecom).qsee_bw_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    (*(data)).perf_enabled = ((0 as i32)) != 0;
                }
            } else {
                { let __lp = ((&raw mut (qseecom).qsee_bw_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                (*(data)).perf_enabled = ((0 as i32)) != 0;
            }
            mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            if (((qseecom).qsee_sfpb_bw_count) == ((0 as i32))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: Client error.Extra call to disable SFPB clk\n\0".as_ptr()) as *const u8), ((b"qsee_disable_clock_vote\0".as_ptr()) as *const u8)) };
                mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                return;
            }
            if (((qseecom).qsee_sfpb_bw_count) == ((1 as i32))) {
                if (((qseecom).qsee_bw_count) > ((0 as i32))) {
                    ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (1 as i32));
                } else {
                    ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (0 as i32));
                    if (((!((ret) != 0))) && ((((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
                        __qseecom_disable_clk((0 as u32));
                    }
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: SFPB Bandwidth req fail (%d)\n\0".as_ptr()) as *const u8), ((b"qsee_disable_clock_vote\0".as_ptr()) as *const u8), ret) };
                } else {
                    { let __lp = ((&raw mut (qseecom).qsee_sfpb_bw_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    (*(data)).fast_load_enabled = ((0 as i32)) != 0;
                }
            } else {
                { let __lp = ((&raw mut (qseecom).qsee_sfpb_bw_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                (*(data)).fast_load_enabled = ((0 as i32)) != 0;
            }
            mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QSEECOM: %s: Clock type not defined\n\0".as_ptr()) as *const u8), ((b"qsee_disable_clock_vote\0".as_ptr()) as *const u8)) };
            break '__kf_sw_1;
        },
    }
}

// source line 6053
unsafe extern "C" fn qseecom_load_external_elf(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut load_img_req: qseecom_load_img_req = core::mem::zeroed::<qseecom_load_img_req>();
    let mut uret: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut pa: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut load_req: qseecom_load_app_ireq = core::mem::zeroed::<qseecom_load_app_ireq>();
    let mut load_req_64bit: qseecom_load_app_64bit_ireq = core::mem::zeroed::<qseecom_load_app_64bit_ireq>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    let mut sgt: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit_cpu_restore: {
        '__lbl_exit_register_bus_bandwidth_needs: {
            '__lbl_exit_disable_clock: {
                uret = (0 as i32);
                ret = (0 as i32);
                pa = (0 as u64);
                cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                {
                    ret = ((copy_from_user((((((&raw mut (load_img_req))) as *mut qseecom_load_img_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (84u64))) as i32);
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8)) };
                    return ((14 as i32)).wrapping_neg();
                }
                ret = qseecom_vaddr_map((load_img_req).ifd_data_fd, (((&raw mut (pa))) as *mut u64), (((&raw mut (va))) as *mut *mut core::ffi::c_void), (((&raw mut (sgt))) as *mut *mut sg_table), (((&raw mut (attach))) as *mut *mut dma_buf_attachment), (((&raw mut (len))) as *mut u64), (((&raw mut (dmabuf))) as *mut *mut dma_buf));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Failed to map vaddr for ion_fd %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8), (load_img_req).ifd_data_fd) };
                    return ((12 as i32)).wrapping_neg();
                }
                if (((((((load_img_req).mdt_len) as u64)) > (len))) || ((((((load_img_req).img_len) as u64)) > (len)))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: ion len %zu is smaller than mdt_len %u or img_len %u\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8), len, (load_img_req).mdt_len, (load_img_req).img_len) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit_cpu_restore;
                }
                if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (load_req).qsee_cmd_id)) as *mut u32, (8 as u32));
                    core::ptr::write_unaligned(((&raw mut (load_req).mdt_len)) as *mut u32, (load_img_req).mdt_len);
                    core::ptr::write_unaligned(((&raw mut (load_req).img_len)) as *mut u32, (load_img_req).img_len);
                    core::ptr::write_unaligned(((&raw mut (load_req).phy_addr)) as *mut u32, ((pa) as u32));
                    cmd_buf = (((((&raw mut (load_req))) as *mut qseecom_load_app_ireq)) as *mut core::ffi::c_void);
                    cmd_len = (80u64);
                } else {
                    core::ptr::write_unaligned(((&raw mut (load_req_64bit).qsee_cmd_id)) as *mut u32, (8 as u32));
                    core::ptr::write_unaligned(((&raw mut (load_req_64bit).mdt_len)) as *mut u32, (load_img_req).mdt_len);
                    core::ptr::write_unaligned(((&raw mut (load_req_64bit).img_len)) as *mut u32, (load_img_req).img_len);
                    core::ptr::write_unaligned(((&raw mut (load_req_64bit).phy_addr)) as *mut u64, pa);
                    cmd_buf = (((((&raw mut (load_req_64bit))) as *mut qseecom_load_app_64bit_ireq)) as *mut core::ffi::c_void);
                    cmd_len = (84u64);
                }
                if (qseecom).support_bus_scaling {
                    mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                    ret = __qseecom_register_bus_bandwidth_needs(data, (((2 as i32)) as u32));
                    mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                    if (ret) != 0 {
                        ret = ((5 as i32)).wrapping_neg();
                        break '__lbl_exit_cpu_restore;
                    }
                }
                ret = __qseecom_enable_clk_scale_up(data);
                if (ret) != 0 {
                    ret = ((5 as i32)).wrapping_neg();
                    break '__lbl_exit_register_bus_bandwidth_needs;
                }
                ret = qseecom_dmabuf_cache_operations(dmabuf, (0 as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit_disable_clock;
                }
                ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: scm_call to load failed : ret %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8), ret) };
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit_disable_clock;
                }
                ret = qseecom_dmabuf_cache_operations(dmabuf, (((1 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit_disable_clock;
                }
                match ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i128) {
                    0 => '__kf_sw_1: {
                        break '__kf_sw_1;
                    },
                    1 => '__kf_sw_1: {
                        { {
}
_printk(((b"\x013QSEECOM: %s: %s: qseos result incomplete\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8)) };
                        ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd failed: err: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8), ret) };
                        }
                        break '__kf_sw_1;
                    },
                    4294967295 => '__kf_sw_1: {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call rsp.result is QSEOS_RESULT_FAILURE\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8)) };
                        ret = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call response result %d not supported\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                        ret = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    },
                }
            } // label: exit_disable_clock
            __qseecom_disable_clk_scale_down(data);
        } // label: exit_register_bus_bandwidth_needs
        if (qseecom).support_bus_scaling {
            mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            uret = qseecom_unregister_bus_bandwidth_needs(data);
            mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
            if (uret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: Failed to unregister bus bw needs %d, scm_call ret %d\n\0".as_ptr()) as *const u8), ((b"qseecom_load_external_elf\0".as_ptr()) as *const u8), uret, ret) };
            }
        }
    } // label: exit_cpu_restore
    if !(dmabuf).is_null() {
        qseecom_vaddr_unmap(va, sgt, attach, dmabuf);
        {
            sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
            attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
            dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
        }
    }
    return ret;
    0 as i32
}

// source line 6191
unsafe extern "C" fn qseecom_unload_external_elf(mut data: *mut qseecom_dev_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut req: qseecom_unload_app_ireq = core::mem::zeroed::<qseecom_unload_app_ireq>();
    '__lbl_qseecom_unload_external_elf_scm_err: {
        ret = (0 as i32);
        (*(data)).r#type = (((5 as i32)) as u32);
        core::ptr::write_unaligned(((&raw mut (req).qsee_cmd_id)) as *mut u32, (9 as u32));
        ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (req))) as *mut qseecom_unload_app_ireq)) as *const core::ffi::c_void), (8u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: scm_call to unload failed : ret %d\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_external_elf\0".as_ptr()) as *const u8), ret) };
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_qseecom_unload_external_elf_scm_err;
        }
        if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((1 as u32))) {
            ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd fail err: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_external_elf\0".as_ptr()) as *const u8), ret) };
            }
        } else {
            if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) != ((0 as u32))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: scm_call to unload image failed resp.result =%d\n\0".as_ptr()) as *const u8), ((b"qseecom_unload_external_elf\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                ret = ((14 as i32)).wrapping_neg();
            }
        }
    } // label: qseecom_unload_external_elf_scm_err
    return ret;
    0 as i32
}

// source line 6230
unsafe extern "C" fn qseecom_query_app_loaded(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut query_req: qseecom_qseos_app_load_query = core::mem::zeroed::<qseecom_qseos_app_load_query>();
    let mut req: qseecom_check_app_ireq = core::mem::zeroed::<qseecom_check_app_ireq>();
    let mut entry: *mut qseecom_registered_app_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
    let mut flags: u64 = 0 as u64;
    let mut app_arch: u32 = 0 as u32;
    let mut app_id: u32 = 0 as u32;
    let mut found_app: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_free: {
        ret = (0 as i32);
        query_req = { let mut __init: qseecom_qseos_app_load_query = core::mem::zeroed();
__init.app_name[0] = (0 as u8);
__init };
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
        flags = (0 as u64);
        app_arch = (0 as u32);
        app_id = (0 as u32);
        found_app = ((0 as i32)) != 0;
        {
            ret = ((copy_from_user((((((&raw mut (query_req))) as *mut qseecom_qseos_app_load_query)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (72u64))) as i32);
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_query_app_loaded\0".as_ptr()) as *const u8)) };
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit_free;
        }
        core::ptr::write_unaligned(((&raw mut (req).qsee_cmd_id)) as *mut u32, (3 as u32));
        (*((((&raw mut (query_req).app_name)) as *mut u8)).wrapping_offset(((63 as i32)) as isize)) = (0 as u8);
        sized_strscpy((((&raw mut (req).app_name)) as *mut u8), (((((&raw mut (query_req).app_name)) as *mut u8)) as *const u8), (((64 as i32)) as u64));
        ret = __qseecom_check_app_exists(req, (((&raw mut (app_id))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s:  scm call to check if app is loaded failed\n\0".as_ptr()) as *const u8), ((b"qseecom_query_app_loaded\0".as_ptr()) as *const u8)) };
            break '__lbl_exit_free;
        }
        if (app_id) != 0 {
            (0 as i32);
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            {
                entry = { {
}
((((((((*((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_app_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) }; entry = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(entry)).app_id) == (app_id)) {
                        app_arch = (*(entry)).app_arch;
                        if (((*(entry)).ref_cnt) == ((!((0 as u32))))) {
                            { {
}
_printk(((b"\x013QSEECOM: %s: App %d (%s) ref_cnt overflow\n\0".as_ptr()) as *const u8), ((b"qseecom_query_app_loaded\0".as_ptr()) as *const u8), app_id, (((&raw mut (req).app_name)) as *mut u8)) };
                            ret = ((22 as i32)).wrapping_neg();
                            spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
                            break '__lbl_exit_free;
                        }
                        { let __lp = ((&raw mut (*(entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        found_app = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
            spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
            core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *mut u32, app_id);
            (query_req).app_id = app_id;
            if (app_arch) != 0 {
                core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *mut u32, app_arch);
                (query_req).app_arch = app_arch;
            } else {
                core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *mut u32, (0 as u32));
                (query_req).app_arch = (0 as u32);
            }
            sized_strscpy((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), (((((&raw mut (query_req).app_name)) as *mut u8)) as *const u8), (((64 as i32)) as u64));
            if (!(found_app)) {
                (0 as i32);
                entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qseecom_registered_app_list);
                if (!(!(entry).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit_free;
                }
                (*(entry)).app_id = app_id;
                (*(entry)).ref_cnt = (((1 as i32)) as u32);
                (*(entry)).app_arch = core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *const u32);
                sized_strscpy((((&raw mut (*(entry)).app_name)) as *mut u8), (((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *const u8), (((64 as i32)) as u64));
                (*(entry)).app_blocked = ((0 as i32)) != 0;
                (*(entry)).blocked_on_listener_id = (0 as u32);
                (*(entry)).check_block = (0 as u32);
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                list_add_tail((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (qseecom).registered_app_list_head)) as *mut list_head));
                spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
            }
            {
                ret = ((copy_to_user(argp, (((((&raw mut (query_req))) as *mut qseecom_qseos_app_load_query)) as *const core::ffi::c_void), (72u64))) as i32);
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: copy_to_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_query_app_loaded\0".as_ptr()) as *const u8)) };
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_exit_free;
            }
            ret = ((17 as i32)).wrapping_neg();
            break '__lbl_exit_free;
        }
    } // label: exit_free
    return ret;
    0 as i32
}

// source line 6335
unsafe extern "C" fn __qseecom_get_ce_pipe_info(mut usage: u32, mut pipe: *mut u32, mut ce_hw: *mut *mut u32, mut unit: u32) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut p: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    let mut total: i32 = (0 as i32);
    let mut pcepipe: *mut qseecom_ce_pipe_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry);
    match ((usage) as i128) {
        1 | 3 | 4 => '__kf_sw_1: {
            if (qseecom).support_fde {
                p = ((qseecom).ce_info).fde;
                total = ((((qseecom).ce_info).num_fde) as i32);
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: system does not support fde\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_ce_pipe_info\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (qseecom).support_pfe {
                p = ((qseecom).ce_info).pfe;
                total = ((((qseecom).ce_info).num_pfe) as i32);
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: system does not support pfe\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_ce_pipe_info\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QSEECOM: %s: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_get_ce_pipe_info\0".as_ptr()) as *const u8), usage) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (total))) { break '__kf_loop_2; }
            if (((*(p)).unit_num) == (unit)) {
                pcepipe = (*(p)).ce_pipe_entry;
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(p)).num_ce_pipe_entries))) { break '__kf_loop_3; }
                        (*((*(ce_hw))).wrapping_offset((i) as isize)) = (*(pcepipe)).ce_num;
                        (*(pipe)) = (*(pcepipe)).ce_pipe_pair;
                        { let __old = pcepipe; let __nv = (__old).wrapping_offset(1); pcepipe = __nv; __old };
                    }
                }
                ret = (0 as i32);
                break '__kf_loop_2;
            }
            { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old };
        }
    }
    return ret;
}

// source line 6387
unsafe extern "C" fn __qseecom_generate_and_save_key(mut data: *mut qseecom_dev_handle, mut usage: u32, mut ireq: *mut qseecom_key_generate_ireq) -> i32 {
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut ret: i32 = 0 as i32;
    '__lbl_generate_key_exit: {
        if ((((usage) < ((((1 as i32)) as u32)))) || (((usage) >= ((((5 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Error:: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_generate_and_save_key\0".as_ptr()) as *const u8), usage) };
            return ((14 as i32)).wrapping_neg();
        }
        ret = __qseecom_enable_clk((0 as u32));
        if (ret) != 0 {
            return ret;
        }
        ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((ireq) as *const core::ffi::c_void), (72u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
        if (ret) != 0 {
            if ((((ret) == (((22 as i32)).wrapping_neg()))) && (((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((65 as i32)).wrapping_neg()) as u32))))) {
                (0 as i32);
                ret = (0 as i32);
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: scm call to generate key failed : %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_generate_and_save_key\0".as_ptr()) as *const u8), ret) };
                ret = ((14 as i32)).wrapping_neg();
            }
            break '__lbl_generate_key_exit;
        }
        match ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i128) {
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            4294967231 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                if (ret) != 0 {
                    if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((65 as i32)).wrapping_neg()) as u32))) {
                        (0 as i32);
                        ret = (0 as i32);
                    } else {
                        { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd FAILED, resp.result %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_generate_and_save_key\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013QSEECOM: %s: gen key scm call failed resp.result %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_generate_and_save_key\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: generate_key_exit
    __qseecom_disable_clk((0 as u32));
    return ret;
    0 as i32
}

// source line 6447
unsafe extern "C" fn __qseecom_delete_saved_key(mut data: *mut qseecom_dev_handle, mut usage: u32, mut ireq: *mut qseecom_key_delete_ireq) -> i32 {
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut ret: i32 = 0 as i32;
    '__lbl_del_key_exit: {
        if ((((usage) < ((((1 as i32)) as u32)))) || (((usage) >= ((((5 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Error:: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_delete_saved_key\0".as_ptr()) as *const u8), usage) };
            return ((14 as i32)).wrapping_neg();
        }
        ret = __qseecom_enable_clk((0 as u32));
        if (ret) != 0 {
            return ret;
        }
        ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((ireq) as *const core::ffi::c_void), (72u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
        if (ret) != 0 {
            if ((((ret) == (((22 as i32)).wrapping_neg()))) && (((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((72 as i32)).wrapping_neg()) as u32))))) {
                (0 as i32);
                ret = ((34 as i32)).wrapping_neg();
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: scm call to delete key failed : %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_delete_saved_key\0".as_ptr()) as *const u8), ret) };
                ret = ((14 as i32)).wrapping_neg();
            }
            break '__lbl_del_key_exit;
        }
        match ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i128) {
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd FAILED, resp.result %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_delete_saved_key\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                    if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((72 as i32)).wrapping_neg()) as u32))) {
                        (0 as i32);
                        ret = ((34 as i32)).wrapping_neg();
                    }
                }
                break '__kf_sw_1;
            },
            4294967224 => '__kf_sw_1: {
                (0 as i32);
                ret = ((34 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013QSEECOM: %s: Delete key scm call failed resp.result %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_delete_saved_key\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: del_key_exit
    __qseecom_disable_clk((0 as u32));
    return ret;
    0 as i32
}

// source line 6508
unsafe extern "C" fn __qseecom_set_clear_ce_key(mut data: *mut qseecom_dev_handle, mut usage: u32, mut ireq: *mut qseecom_key_select_ireq) -> i32 {
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut ret: i32 = 0 as i32;
    '__lbl_set_key_exit: {
        if ((((usage) < ((((1 as i32)) as u32)))) || (((usage) >= ((((5 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Error:: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_clear_ce_key\0".as_ptr()) as *const u8), usage) };
            return ((14 as i32)).wrapping_neg();
        }
        ret = __qseecom_enable_clk((0 as u32));
        if (ret) != 0 {
            return ret;
        }
        if ((((qseecom).qsee).instance) != (((qseecom).ce_drv).instance)) {
            ret = __qseecom_enable_clk((((1 as i32)) as u32));
            if (ret) != 0 {
                return ret;
            }
        }
        ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((ireq) as *const core::ffi::c_void), (84u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
        if (ret) != 0 {
            if ((((ret) == (((22 as i32)).wrapping_neg()))) && (((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((72 as i32)).wrapping_neg()) as u32))))) {
                (0 as i32);
                ret = ((34 as i32)).wrapping_neg();
            } else {
                if ((((ret) == (((22 as i32)).wrapping_neg()))) && (((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((73 as i32)).wrapping_neg()) as u32))))) {
                    (0 as i32);
                    ret = ((73 as i32)).wrapping_neg();
                } else {
                    { {
}
_printk(((b"\x013QSEECOM: %s: scm call to set QSEOS_PIPE_ENC key failed : %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_clear_ce_key\0".as_ptr()) as *const u8), ret) };
                    ret = ((14 as i32)).wrapping_neg();
                }
            }
            break '__lbl_set_key_exit;
        }
        match ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i128) {
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd FAILED, resp.result %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_clear_ce_key\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                    if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((73 as i32)).wrapping_neg()) as u32))) {
                        (0 as i32);
                        ret = ((73 as i32)).wrapping_neg();
                    }
                    if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((72 as i32)).wrapping_neg()) as u32))) {
                        (0 as i32);
                        ret = ((34 as i32)).wrapping_neg();
                    }
                }
                break '__kf_sw_1;
            },
            4294967224 => '__kf_sw_1: {
                (0 as i32);
                ret = ((34 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            4294967223 => '__kf_sw_1: {
                (0 as i32);
                ret = ((73 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013QSEECOM: %s: Set key scm call failed resp.result %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_set_clear_ce_key\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: set_key_exit
    __qseecom_disable_clk((0 as u32));
    if ((((qseecom).qsee).instance) != (((qseecom).ce_drv).instance)) {
        __qseecom_disable_clk((((1 as i32)) as u32));
    }
    return ret;
    0 as i32
}

// source line 6590
unsafe extern "C" fn __qseecom_update_current_key_user_info(mut data: *mut qseecom_dev_handle, mut usage: u32, mut ireq: *mut qseecom_key_userinfo_update_ireq) -> i32 {
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut ret: i32 = 0 as i32;
    if ((((usage) < ((((1 as i32)) as u32)))) || (((usage) >= ((((5 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Error:: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_current_key_user_info\0".as_ptr()) as *const u8), usage) };
        return ((14 as i32)).wrapping_neg();
    }
    ret = __qseecom_enable_clk((0 as u32));
    if (ret) != 0 {
        return ret;
    }
    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((ireq) as *const core::ffi::c_void), (104u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
    if (ret) != 0 {
        if ((((ret) == (((22 as i32)).wrapping_neg()))) && (((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((73 as i32)).wrapping_neg()) as u32))))) {
            (0 as i32);
            ret = ((73 as i32)).wrapping_neg();
        } else {
            { {
}
_printk(((b"\x013QSEECOM: %s: scm call to update key userinfo failed: %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_current_key_user_info\0".as_ptr()) as *const u8), ret) };
            __qseecom_disable_clk((0 as u32));
            return ((14 as i32)).wrapping_neg();
        }
    }
    match ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
            if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == (((((73 as i32)).wrapping_neg()) as u32))) {
                (0 as i32);
                ret = ((73 as i32)).wrapping_neg();
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd FAILED, resp.result %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_current_key_user_info\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
            }
            break '__kf_sw_1;
        },
        4294967223 => '__kf_sw_1: {
            (0 as i32);
            ret = ((73 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QSEECOM: %s: Set key scm call failed resp.result %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_current_key_user_info\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    __qseecom_disable_clk((0 as u32));
    return ret;
}

// source line 6653
unsafe extern "C" fn qseecom_enable_ice_setup(mut usage: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((usage) == ((3 as i32))) {
        ret = qcom_ice_setup_ice_hw(((b"ufs\0".as_ptr()) as *const u8), (1 as i32));
    } else {
        if ((usage) == ((4 as i32))) {
            ret = qcom_ice_setup_ice_hw(((b"sdcc\0".as_ptr()) as *const u8), (1 as i32));
        }
    }
    return ret;
}

// source line 6665
unsafe extern "C" fn qseecom_disable_ice_setup(mut usage: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((usage) == ((3 as i32))) {
        ret = qcom_ice_setup_ice_hw(((b"ufs\0".as_ptr()) as *const u8), (0 as i32));
    } else {
        if ((usage) == ((4 as i32))) {
            ret = qcom_ice_setup_ice_hw(((b"sdcc\0".as_ptr()) as *const u8), (0 as i32));
        }
    }
    return ret;
}

// source line 6677
unsafe extern "C" fn qseecom_get_ce_hw_instance(mut unit: u32, mut usage: u32) -> i32 {
    let mut pce_info_use: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    let mut p: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    let mut total: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    match ((usage) as i128) {
        1 | 3 | 4 => '__kf_sw_1: {
            p = ((qseecom).ce_info).fde;
            total = ((((qseecom).ce_info).num_fde) as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            p = ((qseecom).ce_info).pfe;
            total = ((((qseecom).ce_info).num_pfe) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QSEECOM: %s: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"qseecom_get_ce_hw_instance\0".as_ptr()) as *const u8), usage) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    pce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (total))) { break '__kf_loop_2; }
            if (((*(p)).unit_num) == (unit)) {
                pce_info_use = p;
                break '__kf_loop_2;
            }
            { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old };
        }
    }
    if (!(!(pce_info_use).is_null())) {
        { {
}
_printk(((b"\x013QSEECOM: %s: can not find %d\n\0".as_ptr()) as *const u8), ((b"qseecom_get_ce_hw_instance\0".as_ptr()) as *const u8), unit) };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(pce_info_use)).num_ce_pipe_entries) as i32);
}

// source line 6715
unsafe extern "C" fn qseecom_create_key(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ce_hw: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut pipe: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut flags: u32 = 0 as u32;
    let mut create_key_req: qseecom_create_key_req = core::mem::zeroed::<qseecom_create_key_req>();
    let mut generate_key_ireq: qseecom_key_generate_ireq = core::mem::zeroed::<qseecom_key_generate_ireq>();
    let mut set_key_ireq: qseecom_key_select_ireq = core::mem::zeroed::<qseecom_key_select_ireq>();
    let mut entries: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_buf: {
        ce_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        pipe = (0 as u32);
        ret = (0 as i32);
        flags = (0 as u32);
        entries = (0 as i32);
        {
            ret = ((copy_from_user((((((&raw mut (create_key_req))) as *mut qseecom_create_key_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (36u64))) as i32);
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_create_key\0".as_ptr()) as *const u8)) };
            return ret;
        }
        if (((((create_key_req).usage) < ((((1 as i32)) as u32)))) || ((((create_key_req).usage) >= ((((5 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"qseecom_create_key\0".as_ptr()) as *const u8), (create_key_req).usage) };
            ret = ((14 as i32)).wrapping_neg();
            return ret;
        }
        entries = qseecom_get_ce_hw_instance((0 as u32), (create_key_req).usage);
        if ((entries) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: no ce instance for usage %d instance %d\n\0".as_ptr()) as *const u8), ((b"qseecom_create_key\0".as_ptr()) as *const u8), (0 as i32), (create_key_req).usage) };
            ret = ((22 as i32)).wrapping_neg();
            return ret;
        }
        ce_hw = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((entries) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((entries) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(ce_hw).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            return ret;
        }
        ret = __qseecom_get_ce_pipe_info((create_key_req).usage, (((&raw mut (pipe))) as *mut u32), (((&raw mut (ce_hw))) as *mut *mut u32), (0 as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: Failed to retrieve pipe/ce_hw info: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_create_key\0".as_ptr()) as *const u8), ret) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_free_buf;
        }
        if (qseecom).fde_key_size {
            { let __old = flags; let __nv = (__old | ((((4 as i32)) as u32))); flags = __nv; __nv };
        } else {
            { let __old = flags; let __nv = (__old | ((0 as u32))); flags = __nv; __nv };
        }
        if (qseecom).enable_key_wrap_in_ks {
            { let __old = flags; let __nv = (__old | ((((16 as i32)) as u32))); flags = __nv; __nv };
        }
        core::ptr::write_unaligned(((&raw mut (generate_key_ireq).flags)) as *mut u32, flags);
        core::ptr::write_unaligned(((&raw mut (generate_key_ireq).qsee_command_id)) as *mut u32, (17 as u32));
        memset((((((&raw mut (generate_key_ireq).key_id)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
        memset((((((&raw mut (generate_key_ireq).hash32)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
        memcpy((((((&raw mut (generate_key_ireq).key_id)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut ((*((((&raw mut (key_id_array))) as *mut qseecom_key_id_usage_desc)).wrapping_offset(((create_key_req).usage) as isize))).desc)) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
        memcpy((((((&raw mut (generate_key_ireq).hash32)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (create_key_req).hash32)) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
        ret = __qseecom_generate_and_save_key(data, (create_key_req).usage, (((&raw mut (generate_key_ireq))) as *mut qseecom_key_generate_ireq));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: Failed to generate key on storage: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_create_key\0".as_ptr()) as *const u8), ret) };
            break '__lbl_free_buf;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (entries))) { break '__kf_loop_1; }
                core::ptr::write_unaligned(((&raw mut (set_key_ireq).qsee_command_id)) as *mut u32, (20 as u32));
                if (((create_key_req).usage) == ((((3 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (set_key_ireq).ce)) as *mut u32, (((10 as i32)) as u32));
                    core::ptr::write_unaligned(((&raw mut (set_key_ireq).pipe)) as *mut u32, (0 as u32));
                } else {
                    if (((create_key_req).usage) == ((((4 as i32)) as u32))) {
                        core::ptr::write_unaligned(((&raw mut (set_key_ireq).ce)) as *mut u32, (((20 as i32)) as u32));
                        core::ptr::write_unaligned(((&raw mut (set_key_ireq).pipe)) as *mut u32, (0 as u32));
                    } else {
                        core::ptr::write_unaligned(((&raw mut (set_key_ireq).ce)) as *mut u32, (*(ce_hw).wrapping_offset((i) as isize)));
                        core::ptr::write_unaligned(((&raw mut (set_key_ireq).pipe)) as *mut u32, pipe);
                    }
                }
                core::ptr::write_unaligned(((&raw mut (set_key_ireq).flags)) as *mut u32, flags);
                core::ptr::write_unaligned(((&raw mut (set_key_ireq).pipe_type)) as *mut u32, (((3 as i32)) as u32));
                memset((((((&raw mut (set_key_ireq).key_id)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
                memset((((((&raw mut (set_key_ireq).hash32)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
                memcpy((((((&raw mut (set_key_ireq).key_id)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut ((*((((&raw mut (key_id_array))) as *mut qseecom_key_id_usage_desc)).wrapping_offset(((create_key_req).usage) as isize))).desc)) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
                memcpy((((((&raw mut (set_key_ireq).hash32)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (create_key_req).hash32)) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
                ret = qseecom_enable_ice_setup((((create_key_req).usage) as i32));
                if (ret) != 0 {
                    break '__lbl_free_buf;
                }
                '__kf_loop_2: loop {
                    '__kf_dw_2: {
                        ret = __qseecom_set_clear_ce_key(data, (create_key_req).usage, (((&raw mut (set_key_ireq))) as *mut qseecom_key_select_ireq));
                        if ((ret) == (((73 as i32)).wrapping_neg())) {
                            msleep((((50 as i32)) as u32));
                        }
                    }
                    if !(((ret) == (((73 as i32)).wrapping_neg()))) { break '__kf_loop_2; }
                }
                qseecom_disable_ice_setup((((create_key_req).usage) as i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Failed to create key: pipe %d, ce %d: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_create_key\0".as_ptr()) as *const u8), pipe, (*(ce_hw).wrapping_offset((i) as isize)), ret) };
                    break '__lbl_free_buf;
                } else {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Set the key successfully\n\0".as_ptr()) as *const u8), ((b"qseecom_create_key\0".as_ptr()) as *const u8)) };
                    if (((((create_key_req).usage) == ((((3 as i32)) as u32)))) || ((((create_key_req).usage) == ((((4 as i32)) as u32))))) {
                        break '__lbl_free_buf;
                    }
                }
            }
        }
    } // label: free_buf
    kfree_sensitive(((ce_hw) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 6859
unsafe extern "C" fn qseecom_wipe_key(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut ce_hw: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut pipe: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut flags: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut wipe_key_req: qseecom_wipe_key_req = core::mem::zeroed::<qseecom_wipe_key_req>();
    let mut delete_key_ireq: qseecom_key_delete_ireq = core::mem::zeroed::<qseecom_key_delete_ireq>();
    let mut clear_key_ireq: qseecom_key_select_ireq = core::mem::zeroed::<qseecom_key_select_ireq>();
    let mut entries: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_buf: {
        ce_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        pipe = (0 as u32);
        ret = (0 as i32);
        flags = (0 as u32);
        entries = (0 as i32);
        {
            ret = ((copy_from_user((((((&raw mut (wipe_key_req))) as *mut qseecom_wipe_key_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (8u64))) as i32);
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_wipe_key\0".as_ptr()) as *const u8)) };
            return ret;
        }
        if (((((wipe_key_req).usage) < ((((1 as i32)) as u32)))) || ((((wipe_key_req).usage) >= ((((5 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"qseecom_wipe_key\0".as_ptr()) as *const u8), (wipe_key_req).usage) };
            ret = ((14 as i32)).wrapping_neg();
            return ret;
        }
        entries = qseecom_get_ce_hw_instance((0 as u32), (wipe_key_req).usage);
        if ((entries) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013QSEECOM: %s: no ce instance for usage %d instance %d\n\0".as_ptr()) as *const u8), ((b"qseecom_wipe_key\0".as_ptr()) as *const u8), (0 as i32), (wipe_key_req).usage) };
            ret = ((22 as i32)).wrapping_neg();
            return ret;
        }
        ce_hw = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((entries) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((entries) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(ce_hw).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            return ret;
        }
        ret = __qseecom_get_ce_pipe_info((wipe_key_req).usage, (((&raw mut (pipe))) as *mut u32), (((&raw mut (ce_hw))) as *mut *mut u32), (0 as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: Failed to retrieve pipe/ce_hw info: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_wipe_key\0".as_ptr()) as *const u8), ret) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_free_buf;
        }
        if ((wipe_key_req).wipe_key_flag) != 0 {
            core::ptr::write_unaligned(((&raw mut (delete_key_ireq).flags)) as *mut u32, flags);
            core::ptr::write_unaligned(((&raw mut (delete_key_ireq).qsee_command_id)) as *mut u32, (18 as u32));
            memset((((((&raw mut (delete_key_ireq).key_id)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
            memcpy((((((&raw mut (delete_key_ireq).key_id)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut ((*((((&raw mut (key_id_array))) as *mut qseecom_key_id_usage_desc)).wrapping_offset(((wipe_key_req).usage) as isize))).desc)) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
            memset((((((&raw mut (delete_key_ireq).hash32)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
            ret = __qseecom_delete_saved_key(data, (wipe_key_req).usage, (((&raw mut (delete_key_ireq))) as *mut qseecom_key_delete_ireq));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: Failed to delete key from ssd storage: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_wipe_key\0".as_ptr()) as *const u8), ret) };
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_free_buf;
            }
        }
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < (entries))) { break '__kf_loop_1; }
                core::ptr::write_unaligned(((&raw mut (clear_key_ireq).qsee_command_id)) as *mut u32, (20 as u32));
                if (((wipe_key_req).usage) == ((((3 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (clear_key_ireq).ce)) as *mut u32, (((10 as i32)) as u32));
                    core::ptr::write_unaligned(((&raw mut (clear_key_ireq).pipe)) as *mut u32, (0 as u32));
                } else {
                    if (((wipe_key_req).usage) == ((((4 as i32)) as u32))) {
                        core::ptr::write_unaligned(((&raw mut (clear_key_ireq).ce)) as *mut u32, (((20 as i32)) as u32));
                        core::ptr::write_unaligned(((&raw mut (clear_key_ireq).pipe)) as *mut u32, (0 as u32));
                    } else {
                        core::ptr::write_unaligned(((&raw mut (clear_key_ireq).ce)) as *mut u32, (*(ce_hw).wrapping_offset((j) as isize)));
                        core::ptr::write_unaligned(((&raw mut (clear_key_ireq).pipe)) as *mut u32, pipe);
                    }
                }
                core::ptr::write_unaligned(((&raw mut (clear_key_ireq).flags)) as *mut u32, flags);
                core::ptr::write_unaligned(((&raw mut (clear_key_ireq).pipe_type)) as *mut u32, (((3 as i32)) as u32));
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                        (*((((&raw mut (clear_key_ireq).key_id)) as *mut u8)).wrapping_offset((i) as isize)) = (((255 as i32)) as u8);
                    }
                }
                memset((((((&raw mut (clear_key_ireq).hash32)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
                ret = qseecom_enable_ice_setup((((wipe_key_req).usage) as i32));
                if (ret) != 0 {
                    break '__lbl_free_buf;
                }
                ret = __qseecom_set_clear_ce_key(data, (wipe_key_req).usage, (((&raw mut (clear_key_ireq))) as *mut qseecom_key_select_ireq));
                qseecom_disable_ice_setup((((wipe_key_req).usage) as i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Failed to wipe key: pipe %d, ce %d: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_wipe_key\0".as_ptr()) as *const u8), pipe, (*(ce_hw).wrapping_offset((j) as isize)), ret) };
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_free_buf;
                }
            }
        }
    } // label: free_buf
    kfree_sensitive(((ce_hw) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 6973
unsafe extern "C" fn qseecom_update_key_user_info(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut flags: u32 = (0 as u32);
    let mut update_key_req: qseecom_update_key_userinfo_req = core::mem::zeroed::<qseecom_update_key_userinfo_req>();
    let mut ireq: qseecom_key_userinfo_update_ireq = core::mem::zeroed::<qseecom_key_userinfo_update_ireq>();
    {
        ret = ((copy_from_user((((((&raw mut (update_key_req))) as *mut qseecom_update_key_userinfo_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (68u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_update_key_user_info\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if (((((update_key_req).usage) < ((((1 as i32)) as u32)))) || ((((update_key_req).usage) >= ((((5 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Error:: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"qseecom_update_key_user_info\0".as_ptr()) as *const u8), (update_key_req).usage) };
        return ((14 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (ireq).qsee_command_id)) as *mut u32, (21 as u32));
    if (qseecom).fde_key_size {
        { let __old = flags; let __nv = (__old | ((((4 as i32)) as u32))); flags = __nv; __nv };
    } else {
        { let __old = flags; let __nv = (__old | ((0 as u32))); flags = __nv; __nv };
    }
    core::ptr::write_unaligned(((&raw mut (ireq).flags)) as *mut u32, flags);
    memset((((((&raw mut (ireq).key_id)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
    memset((((((&raw mut (ireq).current_hash32)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
    memset((((((&raw mut (ireq).new_hash32)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
    memcpy((((((&raw mut (ireq).key_id)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut ((*((((&raw mut (key_id_array))) as *mut qseecom_key_id_usage_desc)).wrapping_offset(((update_key_req).usage) as isize))).desc)) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    memcpy((((((&raw mut (ireq).current_hash32)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (update_key_req).current_hash32)) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    memcpy((((((&raw mut (ireq).new_hash32)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (update_key_req).new_hash32)) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            ret = __qseecom_update_current_key_user_info(data, (update_key_req).usage, (((&raw mut (ireq))) as *mut qseecom_key_userinfo_update_ireq));
            if ((ret) == (((73 as i32)).wrapping_neg())) {
                msleep((((50 as i32)) as u32));
            }
        }
        if !(((ret) == (((73 as i32)).wrapping_neg()))) { break '__kf_loop_1; }
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: Failed to update key info: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_update_key_user_info\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    return ret;
}

// source line 7031
unsafe extern "C" fn qseecom_is_es_activated(mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_is_es_activated_req = { let mut __init: qseecom_is_es_activated_req = core::mem::zeroed();
__init.is_activated = (0 as i32);
__init };
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut ret: i32 = 0 as i32;
    if (((qseecom).qsee_version) < ((((4210688 as i32)) as u32))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: invalid qsee version\n\0".as_ptr()) as *const u8), ((b"qseecom_is_es_activated\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    if ((argp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: arg is null\n\0".as_ptr()) as *const u8), ((b"qseecom_is_es_activated\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = qseecom_scm_call((((16 as i32)) as u32), (((2 as i32)) as u32), (((((&raw mut (req))) as *mut qseecom_is_es_activated_req)) as *const core::ffi::c_void), (4u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call failed\n\0".as_ptr()) as *const u8), ((b"qseecom_is_es_activated\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (req).is_activated = ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) as i32);
    {
        ret = ((copy_to_user(argp, (((((&raw mut (req))) as *mut qseecom_is_es_activated_req)) as *const core::ffi::c_void), (4u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_to_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_is_es_activated\0".as_ptr()) as *const u8)) };
        return ret;
    }
    return (0 as i32);
}

// source line 7064
unsafe extern "C" fn qseecom_save_partition_hash(mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_save_partition_hash_req = core::mem::zeroed::<qseecom_save_partition_hash_req>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut ret: i32 = 0 as i32;
    memset((((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (0 as i32), (12u64));
    if (((qseecom).qsee_version) < ((((4210688 as i32)) as u32))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: invalid qsee version\n\0".as_ptr()) as *const u8), ((b"qseecom_save_partition_hash\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    if ((argp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: arg is null\n\0".as_ptr()) as *const u8), ((b"qseecom_save_partition_hash\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_save_partition_hash_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (36u64))) as i32);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_save_partition_hash\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = qseecom_scm_call((((16 as i32)) as u32), (((1 as i32)) as u32), (((((((&raw mut (req))) as *mut qseecom_save_partition_hash_req)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (36u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: qseecom_scm_call failed\n\0".as_ptr()) as *const u8), ((b"qseecom_save_partition_hash\0".as_ptr()) as *const u8)) };
        return ret;
    }
    return (0 as i32);
}

// source line 7098
unsafe extern "C" fn qseecom_mdtp_cipher_dip(mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_mdtp_cipher_dip_req = core::mem::zeroed::<qseecom_mdtp_cipher_dip_req>();
    let mut tzbuflenin: u32 = 0 as u32;
    let mut tzbuflenout: u32 = 0 as u32;
    let mut tzbufin: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tzbufout: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut desc: qseecom_scm_desc = { let mut __init: qseecom_scm_desc = core::mem::zeroed();
__init.arginfo = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    let mut pain: u64 = 0 as u64;
    let mut paout: u64 = 0 as u64;
    let mut shmin: qtee_shm = { let mut __init: qtee_shm = core::mem::zeroed();
__init.paddr = (0 as u64);
__init };
    let mut shmout: qtee_shm = { let mut __init: qtee_shm = core::mem::zeroed();
__init.paddr = (0 as u64);
__init };
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((argp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: arg is null\n\0".as_ptr()) as *const u8), ((b"qseecom_mdtp_cipher_dip\0".as_ptr()) as *const u8)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            {
                ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_mdtp_cipher_dip_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (32u64))) as i32);
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed, ret= %d\n\0".as_ptr()) as *const u8), ((b"qseecom_mdtp_cipher_dip\0".as_ptr()) as *const u8), ret) };
                break '__kf_loop_1;
            }
            if (((((((((((((((req).in_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) || ((((req).out_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))))) || ((((req).in_buf_size) == ((0 as u32)))))) || ((((req).in_buf_size) > ((((131072 as i32)) as u32)))))) || ((((req).out_buf_size) == ((0 as u32)))))) || ((((req).out_buf_size) > ((((131072 as i32)) as u32)))))) || ((((req).direction) > ((((1 as i32)) as u32))))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: invalid parameters\n\0".as_ptr()) as *const u8), ((b"qseecom_mdtp_cipher_dip\0".as_ptr()) as *const u8)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            tzbuflenin = (((((req).in_buf_size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
            tzbufin = __qseecom_alloc_tzbuf(tzbuflenin, (((&raw mut (pain))) as *mut u64), (((&raw mut (shmin))) as *mut qtee_shm));
            if (!(!(tzbufin).is_null())) {
                { {
}
_printk(((b"\x013QSEECOM: %s: error allocating in buffer\n\0".as_ptr()) as *const u8), ((b"qseecom_mdtp_cipher_dip\0".as_ptr()) as *const u8)) };
                ret = ((12 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            {
                ret = ((copy_from_user(((tzbufin) as *mut core::ffi::c_void), (((((req).in_buf) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((req).in_buf_size) as u64))) as i32);
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed, ret= %d\n\0".as_ptr()) as *const u8), ((b"qseecom_mdtp_cipher_dip\0".as_ptr()) as *const u8), ret) };
                break '__kf_loop_1;
            }
            qtee_shmbridge_flush_shm_buf((((&raw mut (shmin))) as *mut qtee_shm));
            tzbuflenout = (((((req).out_buf_size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
            tzbufout = __qseecom_alloc_tzbuf(tzbuflenout, (((&raw mut (paout))) as *mut u64), (((&raw mut (shmout))) as *mut qtee_shm));
            if (!(!(tzbufout).is_null())) {
                { {
}
_printk(((b"\x013QSEECOM: %s: error allocating out buffer\n\0".as_ptr()) as *const u8), ((b"qseecom_mdtp_cipher_dip\0".as_ptr()) as *const u8)) };
                ret = ((12 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            qtee_shmbridge_flush_shm_buf((((&raw mut (shmout))) as *mut qtee_shm));
            (desc).arginfo = (533 as u32);
            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = pain;
            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (((req).in_buf_size) as u64);
            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = paout;
            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = (((req).out_buf_size) as u64);
            (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = (((req).direction) as u64);
            ret = __qseecom_enable_clk((0 as u32));
            if (ret) != 0 {
                break '__kf_loop_1;
            }
            ret = __qseecom_scm_call2_locked((((33559041 as i32)) as u32), (((&raw mut (desc))) as *mut qseecom_scm_desc));
            __qseecom_disable_clk((0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: failed for SCM_SVC_MDTP, ret=%d\n\0".as_ptr()) as *const u8), ((b"qseecom_mdtp_cipher_dip\0".as_ptr()) as *const u8), ret) };
                break '__kf_loop_1;
            }
            qtee_shmbridge_flush_shm_buf((((&raw mut (shmout))) as *mut qtee_shm));
            {
                ret = ((copy_to_user((((req).out_buf) as *mut core::ffi::c_void), ((tzbufout) as *const core::ffi::c_void), (((req).out_buf_size) as u64))) as i32);
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: copy_to_user failed, ret=%d\n\0".as_ptr()) as *const u8), ((b"qseecom_mdtp_cipher_dip\0".as_ptr()) as *const u8), ret) };
                break '__kf_loop_1;
            }
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    __qseecom_free_tzbuf((((&raw mut (shmin))) as *mut qtee_shm));
    __qseecom_free_tzbuf((((&raw mut (shmout))) as *mut qtee_shm));
    return ret;
}

// source line 7196
unsafe extern "C" fn __qseecom_qteec_validate_msg(mut data: *mut qseecom_dev_handle, mut req: *mut qseecom_qteec_req) -> i32 {
    if (((!(!(data).is_null()))) || ((!(!(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)).is_null())))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Client or client buf is not initialized\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(data)).r#type) != ((((1 as i32)) as u32))) {
        return ((14 as i32)).wrapping_neg();
    }
    if (((*(req)).req_len) > ((((!((0 as u32)))).wrapping_sub((*(req)).resp_len)))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow detected in req_len & rsp_len\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).req_len).wrapping_add((*(req)).resp_len))) as u64)) > (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))) {
        (0 as i32);
        (0 as i32);
        return ((12 as i32)).wrapping_neg();
    }
    if (((((*(req)).req_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) || ((((*(req)).resp_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buffer or response buffer is null\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).req_ptr) as u64)) < (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)))) || ((((((*(req)).req_ptr) as u64)) >= (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buffer address not within shared bufffer\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(req)).resp_ptr) as u64)) < (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)))) || ((((((*(req)).resp_ptr) as u64)) >= (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: response buffer address not within shared bufffer\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(req)).req_len) == ((0 as u32)))) || ((((*(req)).resp_len) == ((0 as u32))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buf lengtgh/response buf length not valid\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(req)).req_ptr) as u64)) > ((((!((0 as u64)))).wrapping_sub((((*(req)).req_len) as u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in req_len & req_ptr\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(req)).resp_ptr) as u64)) > ((((!((0 as u64)))).wrapping_sub((((*(req)).resp_len) as u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in resp_len & resp_ptr\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)) > ((((!((0 as u64)))).wrapping_sub(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Integer overflow in user_virt_sb_base & sb_length\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((*(req)).req_ptr) as u64)).wrapping_add((((*(req)).req_len) as u64)))) > (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64)))))) || ((((((((*(req)).resp_ptr) as u64)).wrapping_add((((*(req)).resp_len) as u64)))) > (((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).user_virt_sb_base)) as *const u64)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_length)) as *const u64))))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: cmd buf or resp buf is out of shared buffer region\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_validate_msg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 7271
unsafe extern "C" fn __qseecom_qteec_handle_pre_alc_fd(mut data: *mut qseecom_dev_handle, mut fd_idx: u32, mut sg_ptr: *mut sg_table) -> i32 {
    let mut sg: *mut scatterlist = (*(sg_ptr)).sgl;
    let mut sg_entry: *mut qseecom_sg_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_sg_entry);
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: u32 = 0 as u32;
    let mut size: u64 = 0 as u64;
    let mut coh_pmem: u64 = 0 as u64;
    if ((fd_idx) >= ((((4 as i32)) as u32))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: fd_idx [%d] is invalid\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_handle_pre_alc_fd\0".as_ptr()) as *const u8), fd_idx) };
        return ((12 as i32)).wrapping_neg();
    }
    size = (((4u64)).wrapping_add((((8u64)).wrapping_mul((((*(sg_ptr)).nents) as u64)))));
    size = ((((size).wrapping_add((4096 as u64)))) & ((!((4095 as u64)))));
    buf = dma_alloc_coherent((qseecom).dev, size, (((&raw mut (coh_pmem))) as *mut u64), (3264 as u32));
    if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(((buf) as *mut u32))) = (*(sg_ptr)).nents;
    sg_entry = (((((buf) as *mut u8).wrapping_offset(((4u64)) as isize) as *mut core::ffi::c_void)) as *mut qseecom_sg_entry);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sg_ptr)).nents))) { break '__kf_loop_1; }
            (*(sg_entry)).phys_addr = (((*(sg)).dma_address) as u32);
            (*(sg_entry)).len = (*(sg)).length;
            { let __old = sg_entry; let __nv = (__old).wrapping_offset(1); sg_entry = __nv; __old };
            sg = sg_next(sg);
        }
    }
    ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((fd_idx) as isize))).is_sec_buf_fd = ((1 as i32)) != 0;
    ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((fd_idx) as isize))).vbase = buf;
    ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((fd_idx) as isize))).pbase = coh_pmem;
    ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((fd_idx) as isize))).size = size;
    return (0 as i32);
}

// source line 7313
unsafe extern "C" fn __qseecom_update_qteec_req_buf(mut req: *mut qseecom_qteec_modfd_req, mut data: *mut qseecom_dev_handle, mut cleanup: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut update: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut sg_ptr: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut memref: *mut qseecom_param_memref = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_param_memref);
    let mut ion_fd: i32 = 0 as i32;
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                i = (0 as i32);
                sg_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                ion_fd = ((1 as i32)).wrapping_neg();
                dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                if ((req) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_qteec_modfd_req))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Invalid address\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < ((4 as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd) > ((0 as i32))) {
                    ion_fd = ((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd;
                    if (((((((*(req)).req_len) as u64)) < ((8u64)))) || (((((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as u64)) > ((((((*(req)).req_len) as u64)).wrapping_sub((8u64))))))) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Invalid offset/req len 0x%x/0x%x\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8), (*(req)).req_len, ((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) };
                        return ((22 as i32)).wrapping_neg();
                    }
                    update = ((((((*(req)).req_ptr) as *mut u8)).wrapping_offset((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) as isize)) as *mut u32);
                    if (!(!(update).is_null())) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: update pointer is NULL\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8)) };
                        return ((22 as i32)).wrapping_neg();
                    }
                } else {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                ret = qseecom_dmabuf_map(ion_fd, (((&raw mut (sg_ptr))) as *mut *mut sg_table), (((&raw mut (attach))) as *mut *mut dma_buf_attachment), (((&raw mut (dmabuf))) as *mut *mut dma_buf));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: IOn client could not retrieve sg table\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8)) };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                sg = (*(sg_ptr)).sgl;
                if ((sg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: sg is NULL\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8)) };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((((*(sg_ptr)).nents) == ((0 as u32)))) || ((((*(sg)).length) == ((0 as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Num of scat entr (%d)or length(%d) invalid\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8), (*(sg_ptr)).nents, (*(sg)).length) };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((((((cleanup) as i32)) != 0) && ((((((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).is_sec_buf_fd) as i32)) != 0))) && (((*(update))) != 0)) {
                    if !(((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).vbase).is_null() {
                        dma_free_coherent((qseecom).dev, ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).size, ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).vbase, ((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).pbase);
                    }
                    memset(((update) as *mut core::ffi::c_void), (0 as i32), (8u64));
                    memset((((((((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))) as *mut qseecom_sec_buf_fd_info)) as *mut core::ffi::c_void), (0 as i32), (56u64));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((*(update))) == ((0 as u32))) {
                    ret = __qseecom_qteec_handle_pre_alc_fd(data, ((i) as u32), sg_ptr);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Failed to handle buf for fd[%d]\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8), i) };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    memref = ((update) as *mut qseecom_param_memref);
                    (*(memref)).buffer = ((((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).pbase) as u32);
                    (*(memref)).size = ((((*((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sec_buf_fd)) as *mut qseecom_sec_buf_fd_info)).wrapping_offset((i) as isize))).size) as u32);
                } else {
                    if (((*(sg_ptr)).nents) != ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Num of scat entr (%d) invalid\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8), (*(sg_ptr)).nents) };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    if cleanup {
                        (*(update)) = (0 as u32);
                    } else {
                        (*(update)) = (((*((*(sg_ptr)).sgl)).dma_address) as u32);
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: clean
            2 => {
                if cleanup {
                    ret = qseecom_dmabuf_cache_operations(dmabuf, (((1 as i32)) as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8), ret) };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                } else {
                    ret = qseecom_dmabuf_cache_operations(dmabuf, (0 as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_update_qteec_req_buf\0".as_ptr()) as *const u8), ret) };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    ((*((*(data)).sglistinfo_ptr).wrapping_offset((i) as isize))).indexAndFlags = (((((((((((((*(sg_ptr)).nents) == ((((1 as i32)) as u32)))) as i32)) & ((1 as i32)))) << (((31 as i32)) as u32))) as u32)) | (((((*((((&raw mut (*(req)).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) & ((((1073741823 as i32)) as u32)))));
                    ((*((*(data)).sglistinfo_ptr).wrapping_offset((i) as isize))).sizeOrCount = (if (((*(sg_ptr)).nents) == ((((1 as i32)) as u32))) { (*(sg)).length } else { (*(sg_ptr)).nents });
                    (*(data)).sglist_cnt = ((((i).wrapping_add((1 as i32)))) as u32);
                }
                qseecom_dmabuf_unmap(sg_ptr, attach, dmabuf);
                sg_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                return ret;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: err
            5 => {
                if (!(IS_ERR_OR_NULL(((sg_ptr) as *const core::ffi::c_void)))) {
                    qseecom_dmabuf_unmap(sg_ptr, attach, dmabuf);
                    {
                        sg_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                        attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                        dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                    }
                }
                return ((12 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 7447
unsafe extern "C" fn __qseecom_qteec_issue_cmd(mut data: *mut qseecom_dev_handle, mut req: *mut qseecom_qteec_req, mut cmd_id: u32) -> i32 {
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut ireq: qseecom_qteec_ireq = core::mem::zeroed::<qseecom_qteec_ireq>();
    let mut ireq_64bit: qseecom_qteec_64bit_ireq = core::mem::zeroed::<qseecom_qteec_64bit_ireq>();
    let mut ptr_app: *mut qseecom_registered_app_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
    let mut found_app: bool = false;
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut ret2: i32 = 0 as i32;
    let mut reqd_len_sb_in: u32 = 0 as u32;
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    let mut table: *mut sglist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sglist_info);
    let mut req_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut resp_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        found_app = ((0 as i32)) != 0;
        ret = (0 as i32);
        ret2 = (0 as i32);
        reqd_len_sb_in = (0 as u32);
        cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        table = (*(data)).sglistinfo_ptr;
        req_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        resp_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ret = __qseecom_qteec_validate_msg(data, req);
        if (ret) != 0 {
            return ret;
        }
        req_ptr = (*(req)).req_ptr;
        resp_ptr = (*(req)).resp_ptr;
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            ptr_app = { {
}
((((((((*((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_app_list = { {
}
(((((((((*(ptr_app)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) }; ptr_app = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(ptr_app)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((*(ptr_app)).app_id) == (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)))) && ((!((strcmp((((((&raw mut (*(ptr_app)).app_name)) as *mut u8)) as *const u8), (((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *const u8))) != 0)))) {
                    found_app = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
        if (!(found_app)) {
            { {
}
_printk(((b"\x013QSEECOM: %s: app_id %d (%s) is not found\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_issue_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) };
            return ((2 as i32)).wrapping_neg();
        }
        if __qseecom_find_pending_unload_app(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) {
            { {
}
_printk(((b"\x013QSEECOM: %s: app %d (%s) unload is pending\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_issue_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) };
            return ((2 as i32)).wrapping_neg();
        }
        (*(req)).req_ptr = ((__qseecom_uvirt_to_kvirt(data, (((*(req)).req_ptr) as u64))) as *mut core::ffi::c_void);
        (*(req)).resp_ptr = ((__qseecom_uvirt_to_kvirt(data, (((*(req)).resp_ptr) as u64))) as *mut core::ffi::c_void);
        if ((((cmd_id) == ((22 as u32)))) || (((cmd_id) == ((25 as u32))))) {
            ret = __qseecom_update_qteec_req_buf(((req) as *mut qseecom_qteec_modfd_req), data, ((0 as i32)) != 0);
            if (ret) != 0 {
                return ret;
            }
        }
        if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
            core::ptr::write_unaligned(((&raw mut (ireq).app_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (ireq).req_ptr)) as *mut u32, ((__qseecom_uvirt_to_kphys(data, ((req_ptr) as u64))) as u32));
            core::ptr::write_unaligned(((&raw mut (ireq).req_len)) as *mut u32, (*(req)).req_len);
            core::ptr::write_unaligned(((&raw mut (ireq).resp_ptr)) as *mut u32, ((__qseecom_uvirt_to_kphys(data, ((resp_ptr) as u64))) as u32));
            core::ptr::write_unaligned(((&raw mut (ireq).resp_len)) as *mut u32, (*(req)).resp_len);
            core::ptr::write_unaligned(((&raw mut (ireq).sglistinfo_ptr)) as *mut u32, ((virt_to_phys(((table) as *const core::ffi::c_void))) as u32));
            core::ptr::write_unaligned(((&raw mut (ireq).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
            qtee_shmbridge_flush_shm_buf((((&raw mut (*(data)).sglistinfo_shm)) as *mut qtee_shm));
            cmd_buf = (((((&raw mut (ireq))) as *mut qseecom_qteec_ireq)) as *mut core::ffi::c_void);
            cmd_len = (32u64);
        } else {
            core::ptr::write_unaligned(((&raw mut (ireq_64bit).app_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (ireq_64bit).req_ptr)) as *mut u64, __qseecom_uvirt_to_kphys(data, ((req_ptr) as u64)));
            core::ptr::write_unaligned(((&raw mut (ireq_64bit).req_len)) as *mut u32, (*(req)).req_len);
            core::ptr::write_unaligned(((&raw mut (ireq_64bit).resp_ptr)) as *mut u64, __qseecom_uvirt_to_kphys(data, ((resp_ptr) as u64)));
            core::ptr::write_unaligned(((&raw mut (ireq_64bit).resp_len)) as *mut u32, (*(req)).resp_len);
            if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_arch)) as *const u32)) == ((((1 as i32)) as u32)))) && (((((core::ptr::read_unaligned(((&raw mut (ireq_64bit).req_ptr)) as *const u64)) >= ((((4294967296 as u64)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (ireq_64bit).req_len)) as *const u32)) as u64)))))) || (((core::ptr::read_unaligned(((&raw mut (ireq_64bit).resp_ptr)) as *const u64)) >= ((((4294967296 as u64)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (ireq_64bit).resp_len)) as *const u32)) as u64))))))))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: 32bit app %s (id: %d): phy_addr exceeds 4G\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_issue_cmd\0".as_ptr()) as *const u8), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                { {
}
_printk(((b"\x013QSEECOM: %s: req_ptr:%llx,req_len:%x,rsp_ptr:%llx,rsp_len:%x\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_issue_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (ireq_64bit).req_ptr)) as *const u64), core::ptr::read_unaligned(((&raw mut (ireq_64bit).req_len)) as *const u32), core::ptr::read_unaligned(((&raw mut (ireq_64bit).resp_ptr)) as *const u64), core::ptr::read_unaligned(((&raw mut (ireq_64bit).resp_len)) as *const u32)) };
                return ((14 as i32)).wrapping_neg();
            }
            core::ptr::write_unaligned(((&raw mut (ireq_64bit).sglistinfo_ptr)) as *mut u64, virt_to_phys(((table) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut (ireq_64bit).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
            qtee_shmbridge_flush_shm_buf((((&raw mut (*(data)).sglistinfo_shm)) as *mut qtee_shm));
            cmd_buf = (((((&raw mut (ireq_64bit))) as *mut qseecom_qteec_64bit_ireq)) as *mut core::ffi::c_void);
            cmd_len = (44u64);
        }
        if ((((((qseecom).whitelist_support) as i32)) != 0) && (((cmd_id) == ((22 as u32))))) {
            (*(((cmd_buf) as *mut u32))) = (29 as u32);
        } else {
            (*(((cmd_buf) as *mut u32))) = cmd_id;
        }
        reqd_len_sb_in = (((*(req)).req_len).wrapping_add((*(req)).resp_len));
        ret = qseecom_dmabuf_cache_operations(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf), (0 as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_issue_cmd\0".as_ptr()) as *const u8), ret) };
            return ret;
        }
        __qseecom_reentrancy_check_if_this_app_blocked(ptr_app);
        ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: scm_call() failed with err: %d (app_id = %d)\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_issue_cmd\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
            break '__lbl_exit;
        }
        ret = qseecom_dmabuf_cache_operations(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf), (((1 as i32)) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_issue_cmd\0".as_ptr()) as *const u8), ret) };
            return ret;
        }
        if ((qseecom).qsee_reentrancy_support) != 0 {
            ret = __qseecom_process_reentrancy((((&raw mut (resp))) as *mut qseecom_command_scm_resp), ptr_app, data);
            if (ret) != 0 {
                break '__lbl_exit;
            }
        } else {
            if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((1 as u32))) {
                ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd failed err: %d\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_issue_cmd\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit;
                }
            } else {
                if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) != ((0 as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Response result %d not supported\n\0".as_ptr()) as *const u8), ((b"__qseecom_qteec_issue_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
            }
        }
    } // label: exit
    if ((((cmd_id) == ((22 as u32)))) || (((cmd_id) == ((25 as u32))))) {
        ret2 = __qseecom_update_qteec_req_buf(((req) as *mut qseecom_qteec_modfd_req), data, ((1 as i32)) != 0);
        if (ret2) != 0 {
            return ret2;
        }
    }
    return ret;
    0 as i32
}

// source line 7610
unsafe extern "C" fn qseecom_qteec_open_session(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_qteec_modfd_req = core::mem::zeroed::<qseecom_qteec_modfd_req>();
    let mut ret: i32 = (0 as i32);
    {
        ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_qteec_modfd_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (64u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_open_session\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = __qseecom_qteec_issue_cmd(data, (((((&raw mut (req))) as *mut qseecom_qteec_modfd_req)) as *mut qseecom_qteec_req), (22 as u32));
    return ret;
}

// source line 7627
unsafe extern "C" fn qseecom_qteec_close_session(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_qteec_req = core::mem::zeroed::<qseecom_qteec_req>();
    let mut ret: i32 = (0 as i32);
    {
        ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_qteec_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (32u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_close_session\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = __qseecom_qteec_issue_cmd(data, (((&raw mut (req))) as *mut qseecom_qteec_req), (24 as u32));
    return ret;
}

// source line 7642
unsafe extern "C" fn qseecom_qteec_invoke_modfd_cmd(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_qteec_modfd_req = core::mem::zeroed::<qseecom_qteec_modfd_req>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut ireq: qseecom_qteec_ireq = core::mem::zeroed::<qseecom_qteec_ireq>();
    let mut ireq_64bit: qseecom_qteec_64bit_ireq = core::mem::zeroed::<qseecom_qteec_64bit_ireq>();
    let mut ptr_app: *mut qseecom_registered_app_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_app_list);
    let mut found_app: bool = ((0 as i32)) != 0;
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut reqd_len_sb_in: u32 = (0 as u32);
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    let mut table: *mut sglist_info = (*(data)).sglistinfo_ptr;
    let mut req_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut resp_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_qteec_modfd_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (64u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_invoke_modfd_cmd\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = __qseecom_qteec_validate_msg(data, (((((&raw mut (req))) as *mut qseecom_qteec_modfd_req)) as *mut qseecom_qteec_req));
    if (ret) != 0 {
        return ret;
    }
    req_ptr = (req).req_ptr;
    resp_ptr = (req).resp_ptr;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        ptr_app = { {
}
((((((((*((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_app_list = { {
}
(((((((((*(ptr_app)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_app_list) }; ptr_app = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ptr_app)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(ptr_app)).app_id) == (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)))) && ((!((strcmp((((((&raw mut (*(ptr_app)).app_name)) as *mut u8)) as *const u8), (((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *const u8))) != 0)))) {
                found_app = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock), flags);
    if (!(found_app)) {
        { {
}
_printk(((b"\x013QSEECOM: %s: app_id %d (%s) is not found\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_invoke_modfd_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) };
        return ((2 as i32)).wrapping_neg();
    }
    if __qseecom_find_pending_unload_app(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) {
        { {
}
_printk(((b"\x013QSEECOM: %s: app %d (%s) unload is pending\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_invoke_modfd_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32), (((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) };
        return ((2 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            if (((*((((&raw mut (req).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).fd) != 0 {
                if ((((*((((&raw mut (req).ifd_data)) as *mut qseecom_ion_fd_info)).wrapping_offset((i) as isize))).cmd_buf_offset) >= ((req).req_len)) {
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    (req).req_ptr = ((__qseecom_uvirt_to_kvirt(data, (((req).req_ptr) as u64))) as *mut core::ffi::c_void);
    (req).resp_ptr = ((__qseecom_uvirt_to_kvirt(data, (((req).resp_ptr) as u64))) as *mut core::ffi::c_void);
    ret = __qseecom_update_qteec_req_buf((((&raw mut (req))) as *mut qseecom_qteec_modfd_req), data, ((0 as i32)) != 0);
    if (ret) != 0 {
        return ret;
    }
    if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
        core::ptr::write_unaligned(((&raw mut (ireq).app_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32));
        core::ptr::write_unaligned(((&raw mut (ireq).req_ptr)) as *mut u32, ((__qseecom_uvirt_to_kphys(data, ((req_ptr) as u64))) as u32));
        core::ptr::write_unaligned(((&raw mut (ireq).req_len)) as *mut u32, (req).req_len);
        core::ptr::write_unaligned(((&raw mut (ireq).resp_ptr)) as *mut u32, ((__qseecom_uvirt_to_kphys(data, ((resp_ptr) as u64))) as u32));
        core::ptr::write_unaligned(((&raw mut (ireq).resp_len)) as *mut u32, (req).resp_len);
        cmd_buf = (((((&raw mut (ireq))) as *mut qseecom_qteec_ireq)) as *mut core::ffi::c_void);
        cmd_len = (32u64);
        core::ptr::write_unaligned(((&raw mut (ireq).sglistinfo_ptr)) as *mut u32, ((virt_to_phys(((table) as *const core::ffi::c_void))) as u32));
        core::ptr::write_unaligned(((&raw mut (ireq).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
        qtee_shmbridge_flush_shm_buf((((&raw mut (*(data)).sglistinfo_shm)) as *mut qtee_shm));
    } else {
        core::ptr::write_unaligned(((&raw mut (ireq_64bit).app_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32));
        core::ptr::write_unaligned(((&raw mut (ireq_64bit).req_ptr)) as *mut u64, __qseecom_uvirt_to_kphys(data, ((req_ptr) as u64)));
        core::ptr::write_unaligned(((&raw mut (ireq_64bit).req_len)) as *mut u32, (req).req_len);
        core::ptr::write_unaligned(((&raw mut (ireq_64bit).resp_ptr)) as *mut u64, __qseecom_uvirt_to_kphys(data, ((resp_ptr) as u64)));
        core::ptr::write_unaligned(((&raw mut (ireq_64bit).resp_len)) as *mut u32, (req).resp_len);
        cmd_buf = (((((&raw mut (ireq_64bit))) as *mut qseecom_qteec_64bit_ireq)) as *mut core::ffi::c_void);
        cmd_len = (44u64);
        core::ptr::write_unaligned(((&raw mut (ireq_64bit).sglistinfo_ptr)) as *mut u64, virt_to_phys(((table) as *const core::ffi::c_void)));
        core::ptr::write_unaligned(((&raw mut (ireq_64bit).sglistinfo_len)) as *mut u32, (((32 as u64)) as u32));
        qtee_shmbridge_flush_shm_buf((((&raw mut (*(data)).sglistinfo_shm)) as *mut qtee_shm));
    }
    reqd_len_sb_in = (((req).req_len).wrapping_add((req).resp_len));
    if (qseecom).whitelist_support {
        (*(((cmd_buf) as *mut u32))) = (30 as u32);
    } else {
        (*(((cmd_buf) as *mut u32))) = (23 as u32);
    }
    ret = qseecom_dmabuf_cache_operations(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf), (0 as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_invoke_modfd_cmd\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    __qseecom_reentrancy_check_if_this_app_blocked(ptr_app);
    ret = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: scm_call() failed with err: %d (app_id = %d)\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_invoke_modfd_cmd\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
        return ret;
    }
    ret = qseecom_dmabuf_cache_operations(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf), (((1 as i32)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: cache operation failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_invoke_modfd_cmd\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    if ((qseecom).qsee_reentrancy_support) != 0 {
        ret = __qseecom_process_reentrancy((((&raw mut (resp))) as *mut qseecom_command_scm_resp), ptr_app, data);
    } else {
        if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) == ((1 as u32))) {
            ret = __qseecom_process_incomplete_cmd(data, (((&raw mut (resp))) as *mut qseecom_command_scm_resp));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: process_incomplete_cmd failed err: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_invoke_modfd_cmd\0".as_ptr()) as *const u8), ret) };
                return ret;
            }
        } else {
            if ((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) != ((0 as u32))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: Response result %d not supported\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_invoke_modfd_cmd\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
                ret = ((22 as i32)).wrapping_neg();
            }
        }
    }
    ret = __qseecom_update_qteec_req_buf((((&raw mut (req))) as *mut qseecom_qteec_modfd_req), data, ((1 as i32)) != 0);
    if (ret) != 0 {
        return ret;
    }
    return (0 as i32);
}

// source line 7793
unsafe extern "C" fn qseecom_qteec_request_cancellation(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_qteec_modfd_req = core::mem::zeroed::<qseecom_qteec_modfd_req>();
    let mut ret: i32 = (0 as i32);
    {
        ret = ((copy_from_user((((((&raw mut (req))) as *mut qseecom_qteec_modfd_req)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (64u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_qteec_request_cancellation\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = __qseecom_qteec_issue_cmd(data, (((((&raw mut (req))) as *mut qseecom_qteec_modfd_req)) as *mut qseecom_qteec_req), (25 as u32));
    return ret;
}

// source line 7810
unsafe extern "C" fn __qseecom_clean_data_sglistinfo(mut data: *mut qseecom_dev_handle) {
    if ((*(data)).sglist_cnt) != 0 {
        memset((((*(data)).sglistinfo_ptr) as *mut core::ffi::c_void), (0 as i32), (32 as u64));
        (*(data)).sglist_cnt = (0 as u32);
    }
}

// source line 7819
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qseecom_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut data: *mut qseecom_dev_handle = (((*(file)).private_data) as *mut qseecom_dev_handle);
    let mut argp: *mut core::ffi::c_void = ((arg) as *mut core::ffi::c_void);
    let mut perf_enabled: bool = ((0 as i32)) != 0;
    if ((atomic_read((((((&raw mut (qseecom).qseecom_state)) as *mut atomic_t)) as *const atomic_t))) != ((2 as i32))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Not allowed to be called in %d state\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (qseecom).qseecom_state)) as *mut atomic_t)) as *const atomic_t))) };
        return ((((6 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(data).is_null())) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Invalid/uninitialized device handle\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((*(data)).abort) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: Aborting qseecom driver\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8)) };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((atomic_read((((((&raw mut (qseecom).qseecom_state)) as *mut atomic_t)) as *const atomic_t))) != ((2 as i32))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Not allowed to be called in %d state\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (qseecom).qseecom_state)) as *mut atomic_t)) as *const atomic_t))) };
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    if ((((((((cmd) != ((38661 as u32)))) && (((cmd) != ((38662 as u32)))))) && (((((cmd) as u64)) != ((3224409877 as u64)))))) && (((((cmd) as u64)) != ((3224409892 as u64))))) {
        __wakeup_unregister_listener_kthread();
    }
    __wakeup_unload_app_kthread();
    match ((cmd) as i128) {
        3222836993 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: reg lstnr req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (0 as i32);
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                (*(data)).r#type = (((2 as i32)) as u32);
                ret = qseecom_register_listener(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed qseecom_register_listener: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        38658 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                if ((((((*(data)).listener).id) == ((0 as u32)))) || ((((*(data)).r#type) != ((((2 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: unreg lstnr req: invalid handle (%d) lid(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, ((*(data)).listener).id) };
                    mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (0 as i32);
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_unregister_listener(data);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed qseecom_unregister_listener: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        3223361283 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) == ((0 as u32)))) || ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: send cmd req: invalid handle (%d) app_id(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (qseecom).support_bus_scaling {
                    if (!(((*(data)).mode) != 0)) {
                        mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                        __qseecom_register_bus_bandwidth_needs(data, (((3 as i32)) as u32));
                        mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                    }
                    ret = qseecom_scale_bus_bandwidth_timer((0 as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Failed to set bw.\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8)) };
                        ret = ((22 as i32)).wrapping_neg();
                        mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                        break '__kf_sw_1;
                    }
                }
                if (((((!((qseecom).no_clock_support))) && ((!((((qseecom).qsee).clk_access_cnt) != 0))))) && ((!((*(data)).perf_enabled)))) {
                    (0 as i32);
                    ret = qseecom_perf_enable(data);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Failed to vote for clock with err %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                        mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    }
                    perf_enabled = ((1 as i32)) != 0;
                }
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_send_cmd(data, argp);
                if (qseecom).support_bus_scaling {
                    __qseecom_add_bw_scale_down_timer((((2000 as i32)) as u32));
                }
                if perf_enabled {
                    qsee_disable_clock_vote(data, (0 as i32));
                    qsee_disable_clock_vote(data, (1 as i32));
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed qseecom_send_cmd: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        3225458436 | 3225458467 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) == ((0 as u32)))) || ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: send mdfd cmd: invalid handle (%d) appid(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (qseecom).support_bus_scaling {
                    if (!(((*(data)).mode) != 0)) {
                        mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                        __qseecom_register_bus_bandwidth_needs(data, (((3 as i32)) as u32));
                        mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                    }
                    ret = qseecom_scale_bus_bandwidth_timer((0 as u32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Failed to set bw.\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8)) };
                        mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    }
                }
                if (((((!((qseecom).no_clock_support))) && ((!((((qseecom).qsee).clk_access_cnt) != 0))))) && ((!((*(data)).perf_enabled)))) {
                    (0 as i32);
                    ret = qseecom_perf_enable(data);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013QSEECOM: %s: Failed to vote for clock with err %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                        mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    }
                    perf_enabled = ((1 as i32)) != 0;
                }
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                if ((((cmd) as u64)) == ((3225458436 as u64))) {
                    ret = qseecom_send_modfd_cmd(data, argp);
                } else {
                    ret = qseecom_send_modfd_cmd_64(data, argp);
                }
                if (qseecom).support_bus_scaling {
                    __qseecom_add_bw_scale_down_timer((((2000 as i32)) as u32));
                }
                if perf_enabled {
                    qsee_disable_clock_vote(data, (0 as i32));
                    qsee_disable_clock_vote(data, (1 as i32));
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed qseecom_send_cmd: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                __qseecom_clean_data_sglistinfo(data);
                break '__kf_sw_1;
            }
        },
        38661 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                if ((((((*(data)).listener).id) == ((0 as u32)))) || ((((*(data)).r#type) != ((((2 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: receive req: invalid handle (%d), lid(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, ((*(data)).listener).id) };
                    mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_receive_req(data);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((ret) != 0) && (((ret) != (((512 as i32)).wrapping_neg())))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed qseecom_receive_req: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        38662 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                if ((((((*(data)).listener).id) == ((0 as u32)))) || ((((*(data)).r#type) != ((((2 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: send resp req: invalid handle (%d), lid(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, ((*(data)).listener).id) };
                    mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                if (!(((qseecom).qsee_reentrancy_support) != 0)) {
                    ret = qseecom_send_resp();
                } else {
                    ret = qseecom_reentrancy_send_resp(data);
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed qseecom_send_resp: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        3222837000 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((((((*(data)).r#type) != ((((1 as i32)) as u32)))) && ((((*(data)).r#type) != ((((4 as i32)) as u32)))))) && ((((*(data)).r#type) != ((((3 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: set mem param req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (0 as i32);
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_set_client_mem_param(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed Qqseecom_set_mem_param request: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        3226769159 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((((*(data)).r#type) != ((((4 as i32)) as u32)))) && ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: load app req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(data)).r#type = (((1 as i32)) as u32);
                (0 as i32);
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_load_app(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed load_app request: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                __wakeup_unload_app_kthread();
                break '__kf_sw_1;
            }
        },
        38665 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) == ((0 as u32)))) || ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: unload app req:invalid handle(%d) app_id(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (0 as i32);
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_unload_app(data, ((0 as i32)) != 0);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed unload_app request: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                __wakeup_unload_app_kthread();
                break '__kf_sw_1;
            }
        },
        3221526282 => '__kf_sw_1: {
            {
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_get_qseos_version(data, argp);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: qseecom_get_qseos_version: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                break '__kf_sw_1;
            }
        },
        3226769165 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: load ext elf req: invalid client handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(data)).r#type = (((5 as i32)) as u32);
                (*(data)).released = ((1 as i32)) != 0;
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_load_external_elf(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed load_external_elf request: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        38670 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((5 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: unload ext elf req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(data)).released = ((1 as i32)) != 0;
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_unload_external_elf(data);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed unload_app request: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        3225982735 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((((*(data)).r#type) != ((((4 as i32)) as u32)))) && ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: app loaded query req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(data)).r#type = (((1 as i32)) as u32);
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                (0 as i32);
                ret = qseecom_query_app_loaded(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        3223885584 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: send cmd svc req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(data)).r#type = (((3 as i32)) as u32);
                if (((qseecom).qsee_version) < ((((4206592 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: SEND_CMD_SERVICE_REQ: Invalid qsee ver %u\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (qseecom).qsee_version) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_send_service_cmd(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        3223623441 => '__kf_sw_1: {
            {
                if (!(((((((qseecom).support_pfe) as i32)) != 0) || (((((qseecom).support_fde) as i32)) != 0)))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Features requiring key init not supported\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8)) };
                }
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: create key req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((qseecom).qsee_version) < ((((4214784 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Create Key feature unsupported: qsee ver %u\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (qseecom).qsee_version) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                (*(data)).released = ((1 as i32)) != 0;
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_create_key(data, argp);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed to create encryption key: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        3221788434 => '__kf_sw_1: {
            {
                if (!(((((((qseecom).support_pfe) as i32)) != 0) || (((((qseecom).support_fde) as i32)) != 0)))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Features requiring key init not supported\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8)) };
                }
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: wipe key req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((qseecom).qsee_version) < ((((4214784 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Wipe Key feature unsupported in qsee ver %u\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (qseecom).qsee_version) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                (*(data)).released = ((1 as i32)) != 0;
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_wipe_key(data, argp);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed to wipe encryption key: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        3225720600 => '__kf_sw_1: {
            {
                if (!(((((((qseecom).support_pfe) as i32)) != 0) || (((((qseecom).support_fde) as i32)) != 0)))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Features requiring key init not supported\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8)) };
                }
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: update key req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((qseecom).qsee_version) < ((((4214784 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Update Key feature unsupported in qsee ver %u\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (qseecom).qsee_version) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                (*(data)).released = ((1 as i32)) != 0;
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_update_key_user_info(data, argp);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed to update key user info: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        3223623443 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: save part hash req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(data)).released = ((1 as i32)) != 0;
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_save_partition_hash(argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        3221526292 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: ES activated req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(data)).released = ((1 as i32)) != 0;
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_is_es_activated(argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        3223361314 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if (((*(data)).r#type) != ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: MDTP cipher DIP req: invalid handle (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(data)).released = ((1 as i32)) != 0;
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_mdtp_cipher_dip(argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        3224409877 | 3224409892 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                if ((((((*(data)).listener).id) == ((0 as u32)))) || ((((*(data)).r#type) != ((((2 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: receive req: invalid handle (%d), lid(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, ((*(data)).listener).id) };
                    mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                if ((((cmd) as u64)) == ((3224409877 as u64))) {
                    ret = qseecom_send_modfd_resp(data, argp);
                } else {
                    ret = qseecom_send_modfd_resp_64(data, argp);
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed qseecom_send_mod_resp: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                __qseecom_clean_data_sglistinfo(data);
                break '__kf_sw_1;
            }
        },
        3225458462 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) == ((0 as u32)))) || ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Open session: invalid handle (%d) appid(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: GP feature unsupported: qsee ver %u\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (qseecom).qsee_version) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_qteec_open_session(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed open_session_cmd: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                __qseecom_clean_data_sglistinfo(data);
                break '__kf_sw_1;
            }
        },
        3223361311 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) == ((0 as u32)))) || ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Close session: invalid handle (%d) appid(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: GP feature unsupported: qsee ver %u\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (qseecom).qsee_version) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_qteec_close_session(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed close_session_cmd: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        3225458464 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) == ((0 as u32)))) || ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Invoke cmd: invalid handle (%d) appid(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: GP feature unsupported: qsee ver %u\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (qseecom).qsee_version) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_qteec_invoke_modfd_cmd(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed Invoke cmd: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                __qseecom_clean_data_sglistinfo(data);
                break '__kf_sw_1;
            }
        },
        3225458465 => '__kf_sw_1: {
            {
                mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
                if ((((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) == ((0 as u32)))) || ((((*(data)).r#type) != ((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Cancel req: invalid handle (%d) appid(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (*(data)).r#type, core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((qseecom).qsee_version) < ((((16777216 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QSEECOM: %s: GP feature unsupported: qsee ver %u\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), (qseecom).qsee_version) };
                    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_qteec_request_cancellation(data, argp);
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                __wake_up((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed request_cancellation: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                break '__kf_sw_1;
            }
        },
        3226507048 => '__kf_sw_1: {
            {
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_get_ce_info(data, argp);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed get fde ce pipe info: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                break '__kf_sw_1;
            }
        },
        3226507049 => '__kf_sw_1: {
            {
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_free_ce_info(data, argp);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed get fde ce pipe info: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                break '__kf_sw_1;
            }
        },
        3226507050 => '__kf_sw_1: {
            {
                atomic_inc((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                ret = qseecom_query_ce_info(data, argp);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed get fde ce pipe info: %d\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), ret) };
                }
                atomic_dec((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t));
                break '__kf_sw_1;
            }
        },
        3221526315 => '__kf_sw_1: {
            {
                let mut ice_data: qseecom_ice_data_t = core::mem::zeroed::<qseecom_ice_data_t>();
                ret = ((copy_from_user((((((&raw mut (ice_data))) as *mut qseecom_ice_data_t)) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (4u64))) as i32);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8)) };
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                qcom_ice_set_fde_flag((ice_data).flag);
                break '__kf_sw_1;
            }
        },
        3225982764 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013QSEECOM: %s: QSEECOM_IOCTL_FBE_CLEAR_KEY IOCTL is deprecated\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QSEECOM: %s: Invalid IOCTL: 0x%x\n\0".as_ptr()) as *const u8), ((b"qseecom_ioctl\0".as_ptr()) as *const u8), cmd) };
            return ((((515 as i32)).wrapping_neg()) as i64);
        },
    }
    return ((ret) as i64);
}

// source line 8517
unsafe extern "C" fn qseecom_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data: *mut qseecom_dev_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_dev_handle);
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((496u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((496u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qseecom_dev_handle);
    if (!(!(data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(file)).private_data = ((data) as *mut core::ffi::c_void);
    (*(data)).abort = (0 as i32);
    (*(data)).r#type = (((4 as i32)) as u32);
    (*(data)).released = ((0 as i32)) != 0;
    memset((((((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    (*(data)).mode = (0 as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(data)).abort_wq)) as *mut wait_queue_head), ((b"&data->abort_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    atomic_set((((&raw mut (*(data)).ioctl_count)) as *mut atomic_t), (0 as i32));
    (*(data)).sglistinfo_ptr = ((__qseecom_alloc_tzbuf((((32 as u64)) as u32), (((&raw mut ((*(data)).sglistinfo_shm).paddr)) as *mut u64), (((&raw mut (*(data)).sglistinfo_shm)) as *mut qtee_shm))) as *mut sglist_info);
    if (!(!((*(data)).sglistinfo_ptr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 8545
unsafe extern "C" fn __qseecom_release_disable_clk(mut data: *mut qseecom_dev_handle) {
    if (qseecom).no_clock_support {
        return;
    }
    if (qseecom).support_bus_scaling {
        mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
        if (((*(data)).mode) != ((0 as u32))) {
            qseecom_unregister_bus_bandwidth_needs(data);
            if (((qseecom).cumulative_mode) == ((0 as u32))) {
                __qseecom_set_msm_bus_request((0 as u32));
            }
        }
        mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
    } else {
        if (*(data)).fast_load_enabled {
            qsee_disable_clock_vote(data, (1 as i32));
        }
        if (*(data)).perf_enabled {
            qsee_disable_clock_vote(data, (0 as i32));
        }
    }
}

// source line 8565
unsafe extern "C" fn qseecom_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut data: *mut qseecom_dev_handle = (((*(file)).private_data) as *mut qseecom_dev_handle);
    let mut ret: i32 = (0 as i32);
    let mut free_private_data: bool = ((1 as i32)) != 0;
    __qseecom_release_disable_clk(data);
    if (!((*(data)).released)) {
        (0 as i32);
        match (((*(data)).r#type) as i128) {
            2 => '__kf_sw_1: {
                (0 as i32);
                mutex_lock((((&raw mut (listener_access_lock))) as *mut mutex));
                ret = qseecom_unregister_listener(data);
                if (!((ret) != 0)) {
                    free_private_data = ((0 as i32)) != 0;
                }
                ((*(data)).listener).release_called = ((1 as i32)) != 0;
                mutex_unlock((((&raw mut (listener_access_lock))) as *mut mutex));
                __wakeup_unregister_listener_kthread();
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                (0 as i32);
                if (core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).app_id)) as *const u32)) != 0 {
                    free_private_data = ((0 as i32)) != 0;
                    mutex_lock((((&raw mut (unload_app_pending_list_lock))) as *mut mutex));
                    ret = qseecom_prepare_unload_app(data);
                    mutex_unlock((((&raw mut (unload_app_pending_list_lock))) as *mut mutex));
                    __wakeup_unload_app_kthread();
                }
                break '__kf_sw_1;
            },
            3 | 4 => '__kf_sw_1: {
                if !(core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf)).is_null() {
                    qseecom_vaddr_unmap(((core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sb_virt)) as *const *mut u8)) as *mut core::ffi::c_void), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sgt)) as *const *mut sg_table), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).attach)) as *const *mut dma_buf_attachment), core::ptr::read_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *const *mut dma_buf));
                    {
                        core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).sgt)) as *mut *mut sg_table, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table));
                        core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).attach)) as *mut *mut dma_buf_attachment, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment));
                        core::ptr::write_unaligned(((&raw mut (*((qseecom_dev_handle::__fld_ptr_client(((data) as *mut qseecom_dev_handle))) as *mut qseecom_client_handle)).dmabuf)) as *mut *mut dma_buf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf));
                    }
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013QSEECOM: %s: Unsupported clnt_handle_type %d\n\0".as_ptr()) as *const u8), ((b"qseecom_release\0".as_ptr()) as *const u8), (*(data)).r#type) };
                break '__kf_sw_1;
            },
        }
    }
    if free_private_data {
        __qseecom_free_tzbuf((((&raw mut (*(data)).sglistinfo_shm)) as *mut qtee_shm));
        kfree(((data) as *const core::ffi::c_void));
    }
    return ret;
}

// source line 8633
unsafe extern "C" fn __qseecom_init_clk(mut ce: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut qclk: *mut qseecom_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_clk);
    let mut core_clk_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut core_clk: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut iface_clk: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bus_clk: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    match ((ce) as i128) {
        0 => '__kf_sw_1: {
            {
                core_clk_src = ((b"core_clk_src\0".as_ptr()) as *mut u8);
                core_clk = ((b"core_clk\0".as_ptr()) as *mut u8);
                iface_clk = ((b"iface_clk\0".as_ptr()) as *mut u8);
                bus_clk = ((b"bus_clk\0".as_ptr()) as *mut u8);
                qclk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
                (*(qclk)).instance = (0 as u32);
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                core_clk_src = ((b"ce_drv_core_clk_src\0".as_ptr()) as *mut u8);
                core_clk = ((b"ce_drv_core_clk\0".as_ptr()) as *mut u8);
                iface_clk = ((b"ce_drv_iface_clk\0".as_ptr()) as *mut u8);
                bus_clk = ((b"ce_drv_bus_clk\0".as_ptr()) as *mut u8);
                qclk = (((&raw mut (qseecom).ce_drv)) as *mut qseecom_clk);
                (*(qclk)).instance = (((1 as i32)) as u32);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QSEECOM: %s: Invalid ce hw instance: %d!\n\0".as_ptr()) as *const u8), ((b"__qseecom_init_clk\0".as_ptr()) as *const u8), ce) };
            return ((5 as i32)).wrapping_neg();
        },
    }
    if (qseecom).no_clock_support {
        (*(qclk)).ce_core_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        (*(qclk)).ce_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        (*(qclk)).ce_bus_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        (*(qclk)).ce_core_src_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        return (0 as i32);
    }
    dev = (qseecom).dev;
    (*(qclk)).ce_core_src_clk = clk_get(dev, ((core_clk_src) as *const u8));
    if (!(__kforge_is_err((((*(qclk)).ce_core_src_clk) as *const core::ffi::c_void)))) {
        rc = clk_set_rate((*(qclk)).ce_core_src_clk, (((qseecom).ce_opp_freq_hz) as u64));
        if (rc) != 0 {
            clk_put((*(qclk)).ce_core_src_clk);
            (*(qclk)).ce_core_src_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            { {
}
_printk(((b"\x013QSEECOM: %s: Unable to set the core src clk @%uMhz.\n\0".as_ptr()) as *const u8), ((b"__qseecom_init_clk\0".as_ptr()) as *const u8), { let __a: u32 = (qseecom).ce_opp_freq_hz; let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) };
            return ((5 as i32)).wrapping_neg();
        }
    } else {
        { {
}
_printk(((b"\x014QSEECOM: %s: Unable to get CE core src clk, set to NULL\n\0".as_ptr()) as *const u8), ((b"__qseecom_init_clk\0".as_ptr()) as *const u8)) };
        (*(qclk)).ce_core_src_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    }
    (*(qclk)).ce_core_clk = clk_get(dev, ((core_clk) as *const u8));
    if __kforge_is_err((((*(qclk)).ce_core_clk) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err((((*(qclk)).ce_core_clk) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013QSEECOM: %s: Unable to get CE core clk\n\0".as_ptr()) as *const u8), ((b"__qseecom_init_clk\0".as_ptr()) as *const u8)) };
        if (((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_put((*(qclk)).ce_core_src_clk);
        }
        return ((5 as i32)).wrapping_neg();
    }
    (*(qclk)).ce_clk = clk_get(dev, ((iface_clk) as *const u8));
    if __kforge_is_err((((*(qclk)).ce_clk) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err((((*(qclk)).ce_clk) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013QSEECOM: %s: Unable to get CE interface clk\n\0".as_ptr()) as *const u8), ((b"__qseecom_init_clk\0".as_ptr()) as *const u8)) };
        if (((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_put((*(qclk)).ce_core_src_clk);
        }
        clk_put((*(qclk)).ce_core_clk);
        return ((5 as i32)).wrapping_neg();
    }
    (*(qclk)).ce_bus_clk = clk_get(dev, ((bus_clk) as *const u8));
    if __kforge_is_err((((*(qclk)).ce_bus_clk) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err((((*(qclk)).ce_bus_clk) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013QSEECOM: %s: Unable to get CE BUS interface clk\n\0".as_ptr()) as *const u8), ((b"__qseecom_init_clk\0".as_ptr()) as *const u8)) };
        if (((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_put((*(qclk)).ce_core_src_clk);
        }
        clk_put((*(qclk)).ce_core_clk);
        clk_put((*(qclk)).ce_clk);
        return ((5 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 8730
unsafe extern "C" fn __qseecom_deinit_clk(mut ce: u32) {
    let mut qclk: *mut qseecom_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_clk);
    if ((ce) == ((0 as u32))) {
        qclk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
    } else {
        qclk = (((&raw mut (qseecom).ce_drv)) as *mut qseecom_clk);
    }
    if (((*(qclk)).ce_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        clk_put((*(qclk)).ce_clk);
        (*(qclk)).ce_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    }
    if (((*(qclk)).ce_core_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        clk_put((*(qclk)).ce_core_clk);
        (*(qclk)).ce_core_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    }
    if (((*(qclk)).ce_bus_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        clk_put((*(qclk)).ce_bus_clk);
        (*(qclk)).ce_bus_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    }
    if (((*(qclk)).ce_core_src_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        clk_put((*(qclk)).ce_core_src_clk);
        (*(qclk)).ce_core_src_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    }
    (*(qclk)).instance = (((2 as i32)) as u32);
}

// source line 8758
unsafe extern "C" fn qseecom_retrieve_ce_data(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hlos_num_ce_hw_instances: u32 = 0 as u32;
    let mut disk_encrypt_pipe: u32 = 0 as u32;
    let mut file_encrypt_pipe: u32 = 0 as u32;
    let mut hlos_ce_hw_instance: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut i: i32 = 0 as i32;
    let mut tbl: *const i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const i32);
    let mut size: i32 = 0 as i32;
    let mut entry: i32 = 0 as i32;
    let mut pfde_tbl: *mut qseecom_crypto_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_crypto_info);
    let mut p: *mut qseecom_crypto_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_crypto_info);
    let mut tbl_size: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut old_db: bool = false;
    let mut pce_info_use: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    let mut unit_tbl: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut total_units: i32 = 0 as i32;
    let mut pce_entry: *mut qseecom_ce_pipe_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry);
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
    let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__15: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__16: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__17: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__18: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__19: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__20: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__21: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__22: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        '__lbl_out1: {
            rc = (0 as i32);
            hlos_ce_hw_instance = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
            pfde_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_crypto_info);
            old_db = ((1 as i32)) != 0;
            unit_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            total_units = (0 as i32);
            ((qseecom).ce_info).fde = { let __lp = ((&raw mut ((qseecom).ce_info).pfe)) as *mut *mut qseecom_ce_info_use; let __v: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use); *__lp = __v; __v };
            ((qseecom).ce_info).num_fde = { let __lp = ((&raw mut ((qseecom).ce_info).num_pfe)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
            if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,qsee-ce-hw-instance\0".as_ptr()) as *const u8), (((&raw mut ((qseecom).ce_info).qsee_ce_hw_instance)) as *mut u32))) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: Fail to get qsee ce hw instance information.\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            } else {
                (0 as i32);
            }
            (qseecom).support_fde = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,support-fde\0".as_ptr()) as *const u8));
            (qseecom).support_pfe = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,support-pfe\0".as_ptr()) as *const u8));
            if (((!((qseecom).support_pfe))) && ((!((qseecom).support_fde)))) {
                { {
}
_printk(((b"\x014QSEECOM: %s: Device does not support PFE/FDE\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                break '__lbl_out;
            }
            if (qseecom).support_fde {
                tbl = ((of_get_property((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,full-disk-encrypt-info\0".as_ptr()) as *const u8), (((&raw mut (size))) as *mut i32))) as *const i32);
            } else {
                tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *const i32);
            }
            if !(tbl).is_null() {
                old_db = ((0 as i32)) != 0;
                if ({ let __a: u64 = ((size) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: full-disk-encrypt-info tbl size(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8), size) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                tbl_size = (({ let __a: u64 = ((size) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                pfde_tbl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qseecom_crypto_info);
                unit_tbl = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((tbl_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((tbl_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u32);
                total_units = (0 as i32);
                if (((!(!(pfde_tbl).is_null()))) || ((!(!(unit_tbl).is_null())))) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                if (of_property_read_u32_array((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,full-disk-encrypt-info\0".as_ptr()) as *const u8), ((pfde_tbl) as *mut u32), { let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed to read full-disk-encrypt-info tbl\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                {
                    { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut qseecom_crypto_info = pfde_tbl; p = __v; __v } };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old } }; }
                        if !(((i) < (tbl_size))) { break '__kf_loop_1; }
                        {
                            j = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < (total_units))) { break '__kf_loop_2; }
                                if (((*(p)).unit_num) == ((*((unit_tbl).wrapping_offset((j) as isize))))) {
                                    break '__kf_loop_2;
                                }
                            }
                        }
                        if ((j) == (total_units)) {
                            (*((unit_tbl).wrapping_offset((total_units) as isize))) = (*(p)).unit_num;
                            { let __old = total_units; let __nv = (__old).wrapping_add(1); total_units = __nv; __old };
                        }
                    }
                }
                ((qseecom).ce_info).num_fde = ((total_units) as u32);
                pce_info_use = { let __lp = ((&raw mut ((qseecom).ce_info).fde)) as *mut *mut qseecom_ce_info_use; let __v: *mut qseecom_ce_info_use = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof(((total_units) as u64), (56u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof(((total_units) as u64), (56u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut qseecom_ce_info_use); *__lp = __v; __v };
                if (!(!(pce_info_use).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; { let __old = pce_info_use; let __nv = (__old).wrapping_offset(1); pce_info_use = __nv; __old } }; }
                        if !(((j) < (total_units))) { break '__kf_loop_3; }
                        (*(pce_info_use)).unit_num = (*((unit_tbl).wrapping_offset((j) as isize)));
                        (*(pce_info_use)).alloc = ((0 as i32)) != 0;
                        (*(pce_info_use)).r#type = (0 as u32);
                        (*(pce_info_use)).num_ce_pipe_entries = (0 as u32);
                        (*(pce_info_use)).ce_pipe_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry);
                        {
                            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut qseecom_crypto_info = pfde_tbl; p = __v; __v } };
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old } }; }
                                if !(((i) < (tbl_size))) { break '__kf_loop_4; }
                                if (((*(p)).unit_num) == ((*(pce_info_use)).unit_num)) {
                                    { let __lp = ((&raw mut (*(pce_info_use)).num_ce_pipe_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                }
                            }
                        }
                        entry = (((*(pce_info_use)).num_ce_pipe_entries) as i32);
                        pce_entry = { let __lp = ((&raw mut (*(pce_info_use)).ce_pipe_entry)) as *mut *mut qseecom_ce_pipe_entry; let __v: *mut qseecom_ce_pipe_entry = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kmalloc_array_noprof(((entry) as u64), (12u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kmalloc_array_noprof(((entry) as u64), (12u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut qseecom_ce_pipe_entry); *__lp = __v; __v };
                        if ((pce_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry))) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_out;
                        }
                        {
                            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut qseecom_crypto_info = pfde_tbl; p = __v; __v } };
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old } }; }
                                if !(((i) < (tbl_size))) { break '__kf_loop_5; }
                                if (((*(p)).unit_num) == ((*(pce_info_use)).unit_num)) {
                                    (*(pce_entry)).ce_num = (*(p)).ce;
                                    (*(pce_entry)).ce_pipe_pair = (*(p)).pipe_pair;
                                    (*(pce_entry)).valid = (1 as i32);
                                    { let __old = pce_entry; let __nv = (__old).wrapping_offset(1); pce_entry = __nv; __old };
                                }
                            }
                        }
                    }
                }
                kfree(((unit_tbl) as *const core::ffi::c_void));
                unit_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                kfree(((pfde_tbl) as *const core::ffi::c_void));
                pfde_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_crypto_info);
            }
            if (qseecom).support_pfe {
                tbl = ((of_get_property((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,per-file-encrypt-info\0".as_ptr()) as *const u8), (((&raw mut (size))) as *mut i32))) as *const i32);
            } else {
                tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *const i32);
            }
            if !(tbl).is_null() {
                old_db = ((0 as i32)) != 0;
                if ({ let __a: u64 = ((size) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: per-file-encrypt-info tbl size(%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8), size) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                tbl_size = (({ let __a: u64 = ((size) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                pfde_tbl = (({ { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } }) as *mut qseecom_crypto_info);
                unit_tbl = (({ { let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__9 = _kmalloc_array_noprof(((tbl_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__9 = _kmalloc_array_noprof(((tbl_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__9 } }) as *mut u32);
                total_units = (0 as i32);
                if (((!(!(pfde_tbl).is_null()))) || ((!(!(unit_tbl).is_null())))) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                if (of_property_read_u32_array((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,per-file-encrypt-info\0".as_ptr()) as *const u8), ((pfde_tbl) as *mut u32), { let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: failed to read per-file-encrypt-info tbl\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                {
                    { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut qseecom_crypto_info = pfde_tbl; p = __v; __v } };
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old } }; }
                        if !(((i) < (tbl_size))) { break '__kf_loop_6; }
                        {
                            j = (0 as i32);
                            let mut __kf_first_7: bool = true;
                            '__kf_loop_7: loop {
                                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < (total_units))) { break '__kf_loop_7; }
                                if (((*(p)).unit_num) == ((*((unit_tbl).wrapping_offset((j) as isize))))) {
                                    break '__kf_loop_7;
                                }
                            }
                        }
                        if ((j) == (total_units)) {
                            (*((unit_tbl).wrapping_offset((total_units) as isize))) = (*(p)).unit_num;
                            { let __old = total_units; let __nv = (__old).wrapping_add(1); total_units = __nv; __old };
                        }
                    }
                }
                ((qseecom).ce_info).num_pfe = ((total_units) as u32);
                pce_info_use = { let __lp = ((&raw mut ((qseecom).ce_info).pfe)) as *mut *mut qseecom_ce_info_use; let __v: *mut qseecom_ce_info_use = (({ { let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__11 = _kmalloc_array_noprof(((total_units) as u64), (56u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__11 = _kmalloc_array_noprof(((total_units) as u64), (56u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__11 } }) as *mut qseecom_ce_info_use); *__lp = __v; __v };
                if (!(!(pce_info_use).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; { let __old = pce_info_use; let __nv = (__old).wrapping_offset(1); pce_info_use = __nv; __old } }; }
                        if !(((j) < (total_units))) { break '__kf_loop_8; }
                        (*(pce_info_use)).unit_num = (*((unit_tbl).wrapping_offset((j) as isize)));
                        (*(pce_info_use)).alloc = ((0 as i32)) != 0;
                        (*(pce_info_use)).r#type = (((1 as i32)) as u32);
                        (*(pce_info_use)).num_ce_pipe_entries = (0 as u32);
                        (*(pce_info_use)).ce_pipe_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry);
                        {
                            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut qseecom_crypto_info = pfde_tbl; p = __v; __v } };
                            let mut __kf_first_9: bool = true;
                            '__kf_loop_9: loop {
                                if __kf_first_9 { __kf_first_9 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old } }; }
                                if !(((i) < (tbl_size))) { break '__kf_loop_9; }
                                if (((*(p)).unit_num) == ((*(pce_info_use)).unit_num)) {
                                    { let __lp = ((&raw mut (*(pce_info_use)).num_ce_pipe_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                }
                            }
                        }
                        entry = (((*(pce_info_use)).num_ce_pipe_entries) as i32);
                        pce_entry = { let __lp = ((&raw mut (*(pce_info_use)).ce_pipe_entry)) as *mut *mut qseecom_ce_pipe_entry; let __v: *mut qseecom_ce_pipe_entry = (({ { let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__13 = _kmalloc_array_noprof(((entry) as u64), (12u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__13 = _kmalloc_array_noprof(((entry) as u64), (12u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__13 } }) as *mut qseecom_ce_pipe_entry); *__lp = __v; __v };
                        if ((pce_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry))) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_out;
                        }
                        {
                            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut qseecom_crypto_info = pfde_tbl; p = __v; __v } };
                            let mut __kf_first_10: bool = true;
                            '__kf_loop_10: loop {
                                if __kf_first_10 { __kf_first_10 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old } }; }
                                if !(((i) < (tbl_size))) { break '__kf_loop_10; }
                                if (((*(p)).unit_num) == ((*(pce_info_use)).unit_num)) {
                                    (*(pce_entry)).ce_num = (*(p)).ce;
                                    (*(pce_entry)).ce_pipe_pair = (*(p)).pipe_pair;
                                    (*(pce_entry)).valid = (1 as i32);
                                    { let __old = pce_entry; let __nv = (__old).wrapping_offset(1); pce_entry = __nv; __old };
                                }
                            }
                        }
                    }
                }
                kfree(((unit_tbl) as *const core::ffi::c_void));
                unit_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                kfree(((pfde_tbl) as *const core::ffi::c_void));
                pfde_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_crypto_info);
            }
            if (!(old_db)) {
                break '__lbl_out1;
            }
            if of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,support-multiple-ce-hw-instance\0".as_ptr()) as *const u8)) {
                if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,hlos-num-ce-hw-instances\0".as_ptr()) as *const u8), (((&raw mut (hlos_num_ce_hw_instances))) as *mut u32))) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Fail: get hlos number of ce hw instance\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
            } else {
                hlos_num_ce_hw_instances = (((1 as i32)) as u32);
            }
            if ((hlos_num_ce_hw_instances) > ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: Fail: hlos number of ce hw instance exceeds %d\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8), (3 as i32)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            if (of_property_read_u32_array((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,hlos-ce-hw-instance\0".as_ptr()) as *const u8), (((&raw mut (hlos_ce_hw_instance))) as *mut u32), ((hlos_num_ce_hw_instances) as u64))) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: Fail: get hlos ce hw instance info\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            if (qseecom).support_fde {
                pce_info_use = { let __lp = ((&raw mut ((qseecom).ce_info).fde)) as *mut *mut qseecom_ce_info_use; let __v: *mut qseecom_ce_info_use = (({ { let mut _res__15: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__16: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__15 = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__15 = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__15 } }) as *mut qseecom_ce_info_use); *__lp = __v; __v };
                if (!(!(pce_info_use).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                ((qseecom).ce_info).num_fde = (((1 as i32)) as u32);
                (*(pce_info_use)).unit_num = (0 as u32);
                (*(pce_info_use)).alloc = ((0 as i32)) != 0;
                (*(pce_info_use)).r#type = (0 as u32);
                (*(pce_info_use)).ce_pipe_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry);
                if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,disk-encrypt-pipe-pair\0".as_ptr()) as *const u8), (((&raw mut (disk_encrypt_pipe))) as *mut u32))) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Fail to get FDE pipe information.\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                } else {
                    (0 as i32);
                }
                entry = (({ let __lp = ((&raw mut (*(pce_info_use)).num_ce_pipe_entries)) as *mut u32; let __v: u32 = hlos_num_ce_hw_instances; *__lp = __v; __v }) as i32);
                pce_entry = { let __lp = ((&raw mut (*(pce_info_use)).ce_pipe_entry)) as *mut *mut qseecom_ce_pipe_entry; let __v: *mut qseecom_ce_pipe_entry = (({ { let mut _res__17: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__18: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__17 = _kmalloc_array_noprof(((entry) as u64), (12u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__17 = _kmalloc_array_noprof(((entry) as u64), (12u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__17 } }) as *mut qseecom_ce_pipe_entry); *__lp = __v; __v };
                if ((pce_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry))) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_11: bool = true;
                    '__kf_loop_11: loop {
                        if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (entry))) { break '__kf_loop_11; }
                        (*(pce_entry)).ce_num = (*((((&raw mut (hlos_ce_hw_instance))) as *mut u32)).wrapping_offset((i) as isize));
                        (*(pce_entry)).ce_pipe_pair = disk_encrypt_pipe;
                        (*(pce_entry)).valid = (1 as i32);
                        { let __old = pce_entry; let __nv = (__old).wrapping_offset(1); pce_entry = __nv; __old };
                    }
                }
            } else {
                { {
}
_printk(((b"\x014QSEECOM: %s: Device does not support FDE\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                disk_encrypt_pipe = (((255 as i32)) as u32);
            }
            if (qseecom).support_pfe {
                pce_info_use = { let __lp = ((&raw mut ((qseecom).ce_info).pfe)) as *mut *mut qseecom_ce_info_use; let __v: *mut qseecom_ce_info_use = (({ { let mut _res__19: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__20: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__19 = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__19 = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__19 } }) as *mut qseecom_ce_info_use); *__lp = __v; __v };
                if (!(!(pce_info_use).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                ((qseecom).ce_info).num_pfe = (((1 as i32)) as u32);
                (*(pce_info_use)).unit_num = (0 as u32);
                (*(pce_info_use)).alloc = ((0 as i32)) != 0;
                (*(pce_info_use)).r#type = (((1 as i32)) as u32);
                (*(pce_info_use)).ce_pipe_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry);
                if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,file-encrypt-pipe-pair\0".as_ptr()) as *const u8), (((&raw mut (file_encrypt_pipe))) as *mut u32))) != 0 {
                    { {
}
_printk(((b"\x013QSEECOM: %s: Fail to get PFE pipe information.\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                } else {
                    (0 as i32);
                }
                entry = (({ let __lp = ((&raw mut (*(pce_info_use)).num_ce_pipe_entries)) as *mut u32; let __v: u32 = hlos_num_ce_hw_instances; *__lp = __v; __v }) as i32);
                pce_entry = { let __lp = ((&raw mut (*(pce_info_use)).ce_pipe_entry)) as *mut *mut qseecom_ce_pipe_entry; let __v: *mut qseecom_ce_pipe_entry = (({ { let mut _res__21: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__22: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__21 = _kmalloc_array_noprof(((entry) as u64), (12u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__21 = _kmalloc_array_noprof(((entry) as u64), (12u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__21 } }) as *mut qseecom_ce_pipe_entry); *__lp = __v; __v };
                if ((pce_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry))) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_12: bool = true;
                    '__kf_loop_12: loop {
                        if __kf_first_12 { __kf_first_12 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (entry))) { break '__kf_loop_12; }
                        (*(pce_entry)).ce_num = (*((((&raw mut (hlos_ce_hw_instance))) as *mut u32)).wrapping_offset((i) as isize));
                        (*(pce_entry)).ce_pipe_pair = file_encrypt_pipe;
                        (*(pce_entry)).valid = (1 as i32);
                        { let __old = pce_entry; let __nv = (__old).wrapping_offset(1); pce_entry = __nv; __old };
                    }
                }
            } else {
                { {
}
_printk(((b"\x014QSEECOM: %s: Device does not support PFE\n\0".as_ptr()) as *const u8), ((b"qseecom_retrieve_ce_data\0".as_ptr()) as *const u8)) };
                file_encrypt_pipe = (((255 as i32)) as u32);
            }
        } // label: out1
        ((qseecom).qsee).instance = ((qseecom).ce_info).qsee_ce_hw_instance;
        ((qseecom).ce_drv).instance = (*((((&raw mut (hlos_ce_hw_instance))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    } // label: out
    if (rc) != 0 {
        if !(((qseecom).ce_info).fde).is_null() {
            pce_info_use = ((qseecom).ce_info).fde;
            {
                i = (0 as i32);
                let mut __kf_first_13: bool = true;
                '__kf_loop_13: loop {
                    if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (((qseecom).ce_info).num_fde))) { break '__kf_loop_13; }
                    pce_entry = (*(pce_info_use)).ce_pipe_entry;
                    kfree(((pce_entry) as *const core::ffi::c_void));
                    { let __old = pce_info_use; let __nv = (__old).wrapping_offset(1); pce_info_use = __nv; __old };
                }
            }
        }
        kfree(((((qseecom).ce_info).fde) as *const core::ffi::c_void));
        ((qseecom).ce_info).fde = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
        if !(((qseecom).ce_info).pfe).is_null() {
            pce_info_use = ((qseecom).ce_info).pfe;
            {
                i = (0 as i32);
                let mut __kf_first_14: bool = true;
                '__kf_loop_14: loop {
                    if __kf_first_14 { __kf_first_14 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (((qseecom).ce_info).num_pfe))) { break '__kf_loop_14; }
                    pce_entry = (*(pce_info_use)).ce_pipe_entry;
                    kfree(((pce_entry) as *const core::ffi::c_void));
                    { let __old = pce_info_use; let __nv = (__old).wrapping_offset(1); pce_info_use = __nv; __old };
                }
            }
        }
        kfree(((((qseecom).ce_info).pfe) as *const core::ffi::c_void));
        ((qseecom).ce_info).pfe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    }
    kfree(((unit_tbl) as *const core::ffi::c_void));
    kfree(((pfde_tbl) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 9130
unsafe extern "C" fn qseecom_get_ce_info(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_ce_info_req = core::mem::zeroed::<qseecom_ce_info_req>();
    let mut pinfo: *mut qseecom_ce_info_req = (((&raw mut (req))) as *mut qseecom_ce_info_req);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut entries: u32 = 0 as u32;
    let mut pce_info_use: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    let mut p: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    let mut total: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    let mut pce_entry: *mut qseecom_ce_pipe_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry);
    {
        ret = ((copy_from_user(((pinfo) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (80u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_get_ce_info\0".as_ptr()) as *const u8)) };
        return ret;
    }
    match (((*(pinfo)).usage) as i128) {
        1 | 3 | 4 => '__kf_sw_1: {
            if (qseecom).support_fde {
                p = ((qseecom).ce_info).fde;
                total = ((((qseecom).ce_info).num_fde) as i32);
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: system does not support fde\n\0".as_ptr()) as *const u8), ((b"qseecom_get_ce_info\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (qseecom).support_pfe {
                p = ((qseecom).ce_info).pfe;
                total = ((((qseecom).ce_info).num_pfe) as i32);
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: system does not support pfe\n\0".as_ptr()) as *const u8), ((b"qseecom_get_ce_info\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QSEECOM: %s: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"qseecom_get_ce_info\0".as_ptr()) as *const u8), (*(pinfo)).usage) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    pce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (total))) { break '__kf_loop_2; }
            if (!((*(p)).alloc)) {
                pce_info_use = p;
            } else {
                if (!((memcmp((((((&raw mut (*(p)).handle)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(pinfo)).handle)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64))) != 0)) {
                    pce_info_use = p;
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
            }
            { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old };
        }
    }
    if ((pce_info_use) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use))) {
        return ((16 as i32)).wrapping_neg();
    }
    (*(pinfo)).unit_num = (*(pce_info_use)).unit_num;
    if (!((*(pce_info_use)).alloc)) {
        (*(pce_info_use)).alloc = ((1 as i32)) != 0;
        memcpy((((((&raw mut (*(pce_info_use)).handle)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pinfo)).handle)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    }
    if (((*(pce_info_use)).num_ce_pipe_entries) > ((((3 as i32)) as u32))) {
        entries = (((3 as i32)) as u32);
    } else {
        entries = (*(pce_info_use)).num_ce_pipe_entries;
    }
    (*(pinfo)).num_ce_pipe_entries = entries;
    pce_entry = (*(pce_info_use)).ce_pipe_entry;
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce_entry; let __nv = (__old).wrapping_offset(1); pce_entry = __nv; __old } }; }
            if !(((((i) as u32)) < (entries))) { break '__kf_loop_3; }
            (*((((&raw mut (*(pinfo)).ce_pipe_entry)) as *mut qseecom_ce_pipe_entry)).wrapping_offset((i) as isize)) = (*(pce_entry));
        }
    }
    {
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_4; }
            ((*((((&raw mut (*(pinfo)).ce_pipe_entry)) as *mut qseecom_ce_pipe_entry)).wrapping_offset((i) as isize))).valid = (0 as i32);
        }
    }
    {
        ret = ((copy_to_user(argp, ((pinfo) as *const core::ffi::c_void), (80u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_to_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_get_ce_info\0".as_ptr()) as *const u8)) };
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 9216
unsafe extern "C" fn qseecom_free_ce_info(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_ce_info_req = core::mem::zeroed::<qseecom_ce_info_req>();
    let mut pinfo: *mut qseecom_ce_info_req = (((&raw mut (req))) as *mut qseecom_ce_info_req);
    let mut ret: i32 = (0 as i32);
    let mut p: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    let mut total: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    {
        ret = ((copy_from_user(((pinfo) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (80u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_free_ce_info\0".as_ptr()) as *const u8)) };
        return ret;
    }
    match (((*(pinfo)).usage) as i128) {
        1 | 3 | 4 => '__kf_sw_1: {
            if (qseecom).support_fde {
                p = ((qseecom).ce_info).fde;
                total = ((((qseecom).ce_info).num_fde) as i32);
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: system does not support fde\n\0".as_ptr()) as *const u8), ((b"qseecom_free_ce_info\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (qseecom).support_pfe {
                p = ((qseecom).ce_info).pfe;
                total = ((((qseecom).ce_info).num_pfe) as i32);
            } else {
                { {
}
_printk(((b"\x013QSEECOM: %s: system does not support pfe\n\0".as_ptr()) as *const u8), ((b"qseecom_free_ce_info\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QSEECOM: %s: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"qseecom_free_ce_info\0".as_ptr()) as *const u8), (*(pinfo)).usage) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (total))) { break '__kf_loop_2; }
            if ((((((*(p)).alloc) as i32)) != 0) && ((!((memcmp((((((&raw mut (*(p)).handle)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(pinfo)).handle)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64))) != 0)))) {
                memset((((((&raw mut (*(p)).handle)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
                (*(p)).alloc = ((0 as i32)) != 0;
                found = ((1 as i32)) != 0;
                break '__kf_loop_2;
            }
            { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old };
        }
    }
    return ret;
}

// source line 9273
unsafe extern "C" fn qseecom_query_ce_info(mut data: *mut qseecom_dev_handle, mut argp: *mut core::ffi::c_void) -> i32 {
    let mut req: qseecom_ce_info_req = core::mem::zeroed::<qseecom_ce_info_req>();
    let mut pinfo: *mut qseecom_ce_info_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_req);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut entries: u32 = 0 as u32;
    let mut pce_info_use: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    let mut p: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    let mut total: i32 = 0 as i32;
    let mut found: bool = false;
    let mut pce_entry: *mut qseecom_ce_pipe_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_pipe_entry);
    '__lbl_out: {
        pinfo = (((&raw mut (req))) as *mut qseecom_ce_info_req);
        ret = (0 as i32);
        total = (0 as i32);
        found = ((0 as i32)) != 0;
        {
            ret = ((copy_from_user(((pinfo) as *mut core::ffi::c_void), ((argp) as *const core::ffi::c_void), (80u64))) as i32);
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013QSEECOM: %s: copy_from_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_query_ce_info\0".as_ptr()) as *const u8)) };
            return ret;
        }
        match (((*(pinfo)).usage) as i128) {
            1 | 3 | 4 => '__kf_sw_1: {
                if (qseecom).support_fde {
                    p = ((qseecom).ce_info).fde;
                    total = ((((qseecom).ce_info).num_fde) as i32);
                } else {
                    { {
}
_printk(((b"\x013QSEECOM: %s: system does not support fde\n\0".as_ptr()) as *const u8), ((b"qseecom_query_ce_info\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                if (qseecom).support_pfe {
                    p = ((qseecom).ce_info).pfe;
                    total = ((((qseecom).ce_info).num_pfe) as i32);
                } else {
                    { {
}
_printk(((b"\x013QSEECOM: %s: system does not support pfe\n\0".as_ptr()) as *const u8), ((b"qseecom_query_ce_info\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013QSEECOM: %s: unsupported usage %d\n\0".as_ptr()) as *const u8), ((b"qseecom_query_ce_info\0".as_ptr()) as *const u8), (*(pinfo)).usage) };
                return ((22 as i32)).wrapping_neg();
            },
        }
        pce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
        (*(pinfo)).unit_num = (4294967295 as u32);
        (*(pinfo)).num_ce_pipe_entries = (0 as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
                ((*((((&raw mut (*(pinfo)).ce_pipe_entry)) as *mut qseecom_ce_pipe_entry)).wrapping_offset((i) as isize))).valid = (0 as i32);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (total))) { break '__kf_loop_3; }
                if ((((((*(p)).alloc) as i32)) != 0) && ((!((memcmp((((((&raw mut (*(p)).handle)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(pinfo)).handle)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64))) != 0)))) {
                    pce_info_use = p;
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_3;
                }
                { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old };
            }
        }
        if (!(!(pce_info_use).is_null())) {
            break '__lbl_out;
        }
        (*(pinfo)).unit_num = (*(pce_info_use)).unit_num;
        if (((*(pce_info_use)).num_ce_pipe_entries) > ((((3 as i32)) as u32))) {
            entries = (((3 as i32)) as u32);
        } else {
            entries = (*(pce_info_use)).num_ce_pipe_entries;
        }
        (*(pinfo)).num_ce_pipe_entries = entries;
        pce_entry = (*(pce_info_use)).ce_pipe_entry;
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce_entry; let __nv = (__old).wrapping_offset(1); pce_entry = __nv; __old } }; }
                if !(((((i) as u32)) < (entries))) { break '__kf_loop_4; }
                (*((((&raw mut (*(pinfo)).ce_pipe_entry)) as *mut qseecom_ce_pipe_entry)).wrapping_offset((i) as isize)) = (*(pce_entry));
            }
        }
        {
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_5; }
                ((*((((&raw mut (*(pinfo)).ce_pipe_entry)) as *mut qseecom_ce_pipe_entry)).wrapping_offset((i) as isize))).valid = (0 as i32);
            }
        }
    } // label: out
    {
        ret = ((copy_to_user(argp, ((pinfo) as *const core::ffi::c_void), (80u64))) as i32);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: copy_to_user failed\n\0".as_ptr()) as *const u8), ((b"qseecom_query_ce_info\0".as_ptr()) as *const u8)) };
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
    0 as i32
}

// source line 9361
unsafe extern "C" fn qseecom_check_whitelist_feature() -> i32 {
    let mut desc: qseecom_scm_desc = { let mut __init: qseecom_scm_desc = core::mem::zeroed();
__init.arginfo = (0 as u32);
__init };
    let mut version: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    (*((((&raw mut (desc).args)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (((15 as i32)) as u64);
    (desc).arginfo = (((1 as i32)) as u32);
    mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
    ret = __qseecom_scm_call2_locked((((33555971 as i32)) as u32), (((&raw mut (desc))) as *mut qseecom_scm_desc));
    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
    if (!((ret) != 0)) {
        version = (((*((((&raw mut (desc).ret)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    }
    return ((((version) >= ((4194304 as i32)))) as i32);
}

// source line 9379
unsafe extern "C" fn qseecom_init_clk() -> i32 {
    let mut rc: i32 = 0 as i32;
    if (qseecom).no_clock_support {
        return (0 as i32);
    }
    rc = __qseecom_init_clk((0 as u32));
    if (rc) != 0 {
        return rc;
    }
    if ((((((qseecom).qsee).instance) != (((qseecom).ce_drv).instance))) && (((((((qseecom).support_pfe) as i32)) != 0) || (((((qseecom).support_fde) as i32)) != 0)))) {
        rc = __qseecom_init_clk((((1 as i32)) as u32));
        if (rc) != 0 {
            __qseecom_deinit_clk((0 as u32));
            return rc;
        }
    } else {
        ((qseecom).ce_drv).ce_core_clk = ((qseecom).qsee).ce_core_clk;
        ((qseecom).ce_drv).ce_clk = ((qseecom).qsee).ce_clk;
        ((qseecom).ce_drv).ce_core_src_clk = ((qseecom).qsee).ce_core_src_clk;
        ((qseecom).ce_drv).ce_bus_clk = ((qseecom).qsee).ce_bus_clk;
    }
    return rc;
}

// source line 9407
unsafe extern "C" fn qseecom_deinit_clk() {
    if (qseecom).no_clock_support {
        return;
    }
    __qseecom_deinit_clk((0 as u32));
    if ((((((qseecom).qsee).instance) != (((qseecom).ce_drv).instance))) && (((((((qseecom).support_pfe) as i32)) != 0) || (((((qseecom).support_fde) as i32)) != 0)))) {
        __qseecom_deinit_clk((((1 as i32)) as u32));
    }
}

// source line 9417
unsafe extern "C" fn qseecom_init_bus(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!((qseecom).support_bus_scaling)) {
        return (0 as i32);
    }
    if (qseecom).no_clock_support {
        { {
}
_printk(((b"\x013QSEECOM: %s: Can not support bus_scalling if no clock support\n\0".as_ptr()) as *const u8), ((b"qseecom_init_bus\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    timer_init_key((((&raw mut (qseecom).bw_scale_down_timer)) as *mut timer_list), Some(qseecom_scale_bus_bandwidth_timer_callback), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (qseecom).bw_inactive_req_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (qseecom).bw_inactive_req_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (qseecom).bw_inactive_req_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (qseecom).bw_inactive_req_ws)) as *mut work_struct))).func = Some(qseecom_bw_inactive_req_work);
        }
    }
    (qseecom).timer_running = ((0 as i32)) != 0;
    (qseecom).icc_path = of_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"data_path\0".as_ptr()) as *const u8));
    if __kforge_is_err((((qseecom).icc_path) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((qseecom).icc_path) as *const core::ffi::c_void))) as i32);
        if ((ret) != (((517 as i32)).wrapping_neg())) {
            { {
}
_printk(((b"\x013QSEECOM: %s: Unable to get Interconnect path\n\0".as_ptr()) as *const u8), ((b"qseecom_init_bus\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    return (0 as i32);
}

// source line 9444
unsafe extern "C" fn qseecom_deinit_bus() {
    if (((!((qseecom).support_bus_scaling))) || (((((qseecom).no_clock_support) as i32)) != 0)) {
        return;
    }
    qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (0 as i32));
    icc_put((qseecom).icc_path);
    cancel_work_sync((((&raw mut (qseecom).bw_inactive_req_ws)) as *mut work_struct));
    timer_delete_sync((((&raw mut (qseecom).bw_scale_down_timer)) as *mut timer_list));
}

// source line 9454
unsafe extern "C" fn qseecom_send_app_region(mut pdev: *mut platform_device) -> i32 {
    let mut resource: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut req_64bit: qsee_apps_region_info_64bit_ireq = core::mem::zeroed::<qsee_apps_region_info_64bit_ireq>();
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut cmd_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cmd_len: u64 = 0 as u64;
    let mut rc: i32 = (0 as i32);
    if (((((((qseecom).qsee_version) < ((((4202496 as i32)) as u32)))) || (((qseecom).is_apps_region_protected) != 0))) || (((((qseecom).appsbl_qseecom_support) as i32)) != 0)) {
        return (0 as i32);
    }
    resource = platform_get_resource_byname(pdev, (((512 as i32)) as u32), ((b"secapp-region\0".as_ptr()) as *const u8));
    if (!(!(resource).is_null())) {
        { {
}
_printk(((b"\x013QSEECOM: %s: Fail to get secure app region info\n\0".as_ptr()) as *const u8), ((b"qseecom_send_app_region\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (req_64bit).qsee_cmd_id)) as *mut u32, (13 as u32));
    core::ptr::write_unaligned(((&raw mut (req_64bit).addr)) as *mut u64, (*(resource)).start);
    core::ptr::write_unaligned(((&raw mut (req_64bit).size)) as *mut u32, ((resource_size(((resource) as *const resource))) as u32));
    cmd_buf = (((((&raw mut (req_64bit))) as *mut qsee_apps_region_info_64bit_ireq)) as *mut core::ffi::c_void);
    cmd_len = (16u64);
    { {
}
_printk(((b"\x014QSEECOM: %s: secure app region addr=0x%llx size=0x%x\n\0".as_ptr()) as *const u8), ((b"qseecom_send_app_region\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (req_64bit).addr)) as *const u64), core::ptr::read_unaligned(((&raw mut (req_64bit).size)) as *const u32)) };
    rc = __qseecom_enable_clk((0 as u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: CLK_QSEE enabling failed (%d)\n\0".as_ptr()) as *const u8), ((b"qseecom_send_app_region\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
    rc = qseecom_scm_call((((252 as i32)) as u32), (((1 as i32)) as u32), ((cmd_buf) as *const core::ffi::c_void), cmd_len, (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
    __qseecom_disable_clk((0 as u32));
    if (((rc) != 0) || (((core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) != ((0 as u32))))) {
        { {
}
_printk(((b"\x013QSEECOM: %s: send secapp reg fail %d resp.res %d\n\0".as_ptr()) as *const u8), ((b"qseecom_send_app_region\0".as_ptr()) as *const u8), rc, core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 9502
unsafe extern "C" fn qseecom_release_ce_data() {
    let mut i: i32 = 0 as i32;
    let mut pce_info_use: *mut qseecom_ce_info_use = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_ce_info_use);
    if !(((qseecom).ce_info).fde).is_null() {
        pce_info_use = ((qseecom).ce_info).fde;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((qseecom).ce_info).num_fde))) { break '__kf_loop_1; }
                kfree_sensitive((((*(pce_info_use)).ce_pipe_entry) as *const core::ffi::c_void));
                { let __old = pce_info_use; let __nv = (__old).wrapping_offset(1); pce_info_use = __nv; __old };
            }
        }
        kfree(((((qseecom).ce_info).fde) as *const core::ffi::c_void));
    }
    if !(((qseecom).ce_info).pfe).is_null() {
        pce_info_use = ((qseecom).ce_info).pfe;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((qseecom).ce_info).num_pfe))) { break '__kf_loop_2; }
                kfree_sensitive((((*(pce_info_use)).ce_pipe_entry) as *const core::ffi::c_void));
                { let __old = pce_info_use; let __nv = (__old).wrapping_offset(1); pce_info_use = __nv; __old };
            }
        }
        kfree(((((qseecom).ce_info).pfe) as *const core::ffi::c_void));
    }
}

// source line 9525
unsafe extern "C" fn qseecom_reboot_worker(mut nb: *mut notifier_block, mut val: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut entry: *mut qseecom_registered_listener_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_listener_list);
    {
        entry = { {
}
((((((((*((((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_listener_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qseecom_registered_listener_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_listener_list) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(entry)).abort = (1 as i32);
        }
    }
    __wake_up((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 9549
unsafe extern "C" fn qseecom_register_reboot_notifier() -> i32 {
    let mut rc: i32 = (0 as i32);
    ((qseecom).reboot_nb).notifier_call = Some(qseecom_reboot_worker);
    rc = register_reboot_notifier((((&raw mut (qseecom).reboot_nb)) as *mut notifier_block));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: failed to register reboot notifier\n\0".as_ptr()) as *const u8), ((b"qseecom_register_reboot_notifier\0".as_ptr()) as *const u8)) };
    }
    return rc;
}

// source line 9566
unsafe extern "C" fn qseecom_create_device(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit_destroy_class: {
        rc = (0 as i32);
        (qseecom).driver_class = class_create(((b"qseecom\0".as_ptr()) as *const u8));
        if __kforge_is_err((((qseecom).driver_class) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((qseecom).driver_class) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013QSEECOM: %s: class_create failed %x\n\0".as_ptr()) as *const u8), ((b"qseecom_create_device\0".as_ptr()) as *const u8), rc) };
            return rc;
        }
        (qseecom).pdev = device_create((((qseecom).driver_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (qseecom).qseecom_device_no, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"qseecom\0".as_ptr()) as *const u8));
        if __kforge_is_err((((qseecom).pdev) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013QSEECOM: %s: class_device_create failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_create_device\0".as_ptr()) as *const u8), rc) };
            rc = ((__kforge_ptr_err((((qseecom).pdev) as *const core::ffi::c_void))) as i32);
            break '__lbl_exit_destroy_class;
        }
        (*((qseecom).pdev)).of_node = ((*(pdev)).dev).of_node;
        return (0 as i32);
    } // label: exit_destroy_class
    class_destroy((((qseecom).driver_class) as *const class));
    return rc;
    0 as i32
}

// source line 9597
unsafe extern "C" fn qseecom_init_dev(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit_unreg_chrdev_region: {
        '__lbl_exit_del_cdev: {
            rc = (0 as i32);
            rc = alloc_chrdev_region((((&raw mut (qseecom).qseecom_device_no)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"qseecom\0".as_ptr()) as *const u8));
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: alloc_chrdev_region failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_init_dev\0".as_ptr()) as *const u8), rc) };
                return rc;
            }
            cdev_init((((&raw mut (qseecom).cdev)) as *mut cdev), (((&raw const (qseecom_fops))) as *const file_operations));
            ((qseecom).cdev).owner = (((&raw mut (__this_module))) as *mut module);
            rc = cdev_add((((&raw mut (qseecom).cdev)) as *mut cdev), (((((qseecom).qseecom_device_no) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32)), (((1 as i32)) as u32));
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013QSEECOM: %s: cdev_add failed %d\n\0".as_ptr()) as *const u8), ((b"qseecom_init_dev\0".as_ptr()) as *const u8), rc) };
                break '__lbl_exit_unreg_chrdev_region;
            }
            (qseecom).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
            rc = dma_set_mask((qseecom).dev, (18446744073709551615 as u64));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: qseecom failed to set dma mask %d\n\0".as_ptr()) as *const u8), ((b"qseecom_init_dev\0".as_ptr()) as *const u8), rc) };
                break '__lbl_exit_del_cdev;
            }
            if (!(!((*((qseecom).dev)).dma_parms).is_null())) {
                (*((qseecom).dev)).dma_parms = ((devm_kzalloc((qseecom).dev, (16u64), (3264 as u32))) as *mut device_dma_parameters);
                if (!(!((*((qseecom).dev)).dma_parms).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit_del_cdev;
                }
            }
            dma_set_max_seg_size((qseecom).dev, (((4294967295 as u64)) as u32));
            rc = of_reserved_mem_device_init_by_idx((((&raw mut (*(pdev)).dev)) as *mut device), (*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node, (0 as i32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: Failed to initialize reserved mem, ret %d\n\0".as_ptr()) as *const u8), ((b"qseecom_init_dev\0".as_ptr()) as *const u8), rc) };
                break '__lbl_exit_del_cdev;
            }
            rc = qseecom_register_reboot_notifier();
            if (rc) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: failed in registering reboot notifier %d\n\0".as_ptr()) as *const u8), ((b"qseecom_init_dev\0".as_ptr()) as *const u8), rc) };
                break '__lbl_exit_del_cdev;
            }
            return (0 as i32);
        } // label: exit_del_cdev
        cdev_del((((&raw mut (qseecom).cdev)) as *mut cdev));
    } // label: exit_unreg_chrdev_region
    unregister_chrdev_region((qseecom).qseecom_device_no, (((1 as i32)) as u32));
    return rc;
    0 as i32
}

// source line 9660
unsafe extern "C" fn qseecom_deinit_dev() {
    unregister_reboot_notifier((((&raw mut (qseecom).reboot_nb)) as *mut notifier_block));
    cdev_del((((&raw mut (qseecom).cdev)) as *mut cdev));
    unregister_chrdev_region((qseecom).qseecom_device_no, (((1 as i32)) as u32));
}

// source line 9667
unsafe extern "C" fn qseecom_destroy_device() {
    device_destroy((((qseecom).driver_class) as *const class), (qseecom).qseecom_device_no);
    class_destroy((((qseecom).driver_class) as *const class));
}

// source line 9673
unsafe extern "C" fn qseecom_init_control() -> i32 {
    let mut feature: u32 = (((10 as i32)) as u32);
    let mut resp: qseecom_command_scm_resp = core::mem::zeroed::<qseecom_command_scm_resp>();
    let mut rc: i32 = (0 as i32);
    (qseecom).qsee_version = (((4194304 as i32)) as u32);
    mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
    rc = qseecom_scm_call((((6 as i32)) as u32), (((3 as i32)) as u32), (((((&raw mut (feature))) as *mut u32)) as *const core::ffi::c_void), (4u64), (((((&raw mut (resp))) as *mut qseecom_command_scm_resp)) as *mut core::ffi::c_void), (12u64));
    mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
    { {
}
_printk(((b"\x016QSEECOM: %s: qseecom.qsee_version = 0x%x\n\0".as_ptr()) as *const u8), ((b"qseecom_init_control\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32)) };
    if (rc) != 0 {
        { {
}
_printk(((b"\x013QSEECOM: %s: Failed to get QSEE version info %d\n\0".as_ptr()) as *const u8), ((b"qseecom_init_control\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    (qseecom).qsee_version = core::ptr::read_unaligned(((&raw mut (resp).result)) as *const u32);
    atomic_set((((&raw mut (qseecom).qseecom_state)) as *mut atomic_t), (0 as i32));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (qseecom).app_block_wq)) as *mut wait_queue_head), ((b"&qseecom.app_block_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (qseecom).whitelist_support = ((1 as i32)) != 0;
    INIT_LIST_HEAD((((&raw mut (qseecom).registered_listener_list_head)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (qseecom).registered_app_list_head)) as *mut list_head));
    {
        spinlock_check((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock));
        (*((((&raw mut (qseecom).registered_app_list_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (qseecom).unregister_lsnr_pending_list_head)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (qseecom).registered_kclient_list_head)) as *mut list_head));
    {
        spinlock_check((((&raw mut (qseecom).registered_kclient_list_lock)) as *mut spinlock));
        (*((((&raw mut (qseecom).registered_kclient_list_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (qseecom).send_resp_wq)) as *mut wait_queue_head), ((b"&qseecom.send_resp_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (qseecom).register_lsnr_pending_wq)) as *mut wait_queue_head), ((b"&qseecom.register_lsnr_pending_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (qseecom).unregister_lsnr_kthread_wq)) as *mut wait_queue_head), ((b"&qseecom.unregister_lsnr_kthread_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut (qseecom).unload_app_pending_list_head)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (qseecom).unload_app_kthread_wq)) as *mut wait_queue_head), ((b"&qseecom.unload_app_kthread_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (qseecom).send_resp_flag = (0 as i32);
    (qseecom).qseos_version = (((20 as i32)) as u32);
    (qseecom).commonlib_loaded = ((0 as i32)) != 0;
    (qseecom).commonlib64_loaded = ((0 as i32)) != 0;
    (qseecom).commonlib_loaded_by_hostvm = ((0 as i32)) != 0;
    (qseecom).whitelist_support = (qseecom_check_whitelist_feature()) != 0;
    return rc;
}

// source line 9714
unsafe extern "C" fn qseecom_parse_dt(mut pdev: *mut platform_device) -> i32 {
    if (!(!(((*(pdev)).dev).of_node).is_null())) {
        { {
}
_printk(((b"\x013QSEECOM: %s: NULL of_node\n\0".as_ptr()) as *const u8), ((b"qseecom_parse_dt\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    (qseecom).support_bus_scaling = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,support-bus-scaling\0".as_ptr()) as *const u8));
    (qseecom).appsbl_qseecom_support = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,appsbl-qseecom-support\0".as_ptr()) as *const u8));
    (qseecom).commonlib64_loaded = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,commonlib64-loaded-by-uefi\0".as_ptr()) as *const u8));
    (qseecom).commonlib_loaded_by_hostvm = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,commonlib-loaded-by-hostvm\0".as_ptr()) as *const u8));
    (qseecom).fde_key_size = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,fde-key-size\0".as_ptr()) as *const u8));
    (qseecom).no_clock_support = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,no-clock-support\0".as_ptr()) as *const u8));
    (qseecom).enable_key_wrap_in_ks = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,enable-key-wrap-in-ks\0".as_ptr()) as *const u8));
    if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,qsee-reentrancy-support\0".as_ptr()) as *const u8), (((&raw mut (qseecom).qsee_reentrancy_support)) as *mut u32))) != 0 {
        { {
}
_printk(((b"\x014QSEECOM: %s: qsee reentrancy support phase is not defined, setting to default 0\n\0".as_ptr()) as *const u8), ((b"qseecom_parse_dt\0".as_ptr()) as *const u8)) };
        (qseecom).qsee_reentrancy_support = (0 as u32);
    }
    if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,ce-opp-freq\0".as_ptr()) as *const u8), (((&raw mut (qseecom).ce_opp_freq_hz)) as *mut u32))) != 0 {
        (0 as i32);
        (qseecom).ce_opp_freq_hz = (((100000000 as i32)) as u32);
    }
    if ((((qseecom).is_apps_region_protected) != 0) || (((((qseecom).appsbl_qseecom_support) as i32)) != 0)) {
        (qseecom).commonlib_loaded = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 9766
unsafe extern "C" fn qseecom_create_kthreads() -> i32 {
    let mut rc: i32 = (0 as i32);
    (qseecom).unregister_lsnr_kthread_task = { let mut __k: *mut task_struct = kthread_create_on_node(Some(__qseecom_unregister_listener_kthread_func), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"qseecom-unreg-lsnr\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
    if __kforge_is_err((((qseecom).unregister_lsnr_kthread_task) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err((((qseecom).unregister_lsnr_kthread_task) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013QSEECOM: %s: fail to create kthread to unreg lsnr, rc = %x\n\0".as_ptr()) as *const u8), ((b"qseecom_create_kthreads\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    atomic_set((((&raw mut (qseecom).unregister_lsnr_kthread_work_pending)) as *mut atomic_t), (0 as i32));
    (qseecom).unload_app_kthread_task = { let mut __k: *mut task_struct = kthread_create_on_node(Some(__qseecom_unload_app_kthread_func), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"qseecom-unload-ta\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
    if __kforge_is_err((((qseecom).unload_app_kthread_task) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err((((qseecom).unload_app_kthread_task) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013QSEECOM: %s: failed to create kthread to unload ta, rc = %x\n\0".as_ptr()) as *const u8), ((b"qseecom_create_kthreads\0".as_ptr()) as *const u8), rc) };
        kthread_stop((qseecom).unregister_lsnr_kthread_task);
        return rc;
    }
    atomic_set((((&raw mut (qseecom).unload_app_kthread_state)) as *mut atomic_t), (0 as i32));
    return (0 as i32);
}

// source line 9795
unsafe extern "C" fn qseecom_register_heap_shmbridge(mut pdev: *mut platform_device, mut heap_mem_region_name: *mut u8, mut handle: *mut u64) -> i32 {
    let mut heap_pa: u64 = (0 as u64);
    let mut heap_size: u64 = (0 as u64);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rmem: *mut reserved_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reserved_mem);
    let mut ns_vmids: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((3 as i32)) as u32);
__init };
    let mut ns_vm_perms: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((6 as i32)) as u32);
__init };
    node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((heap_mem_region_name) as *const u8), (0 as i32));
    if (!(!(node).is_null())) {
        { {
}
_printk(((b"\x013QSEECOM: %s: unable to parse memory-region of heap %s\n\0".as_ptr()) as *const u8), ((b"qseecom_register_heap_shmbridge\0".as_ptr()) as *const u8), heap_mem_region_name) };
        return ((22 as i32)).wrapping_neg();
    }
    rmem = of_reserved_mem_lookup(node);
    if (!(!(rmem).is_null())) {
        { {
}
_printk(((b"\x013QSEECOM: %s: unable to acquire memory-region of heap %s\n\0".as_ptr()) as *const u8), ((b"qseecom_register_heap_shmbridge\0".as_ptr()) as *const u8), heap_mem_region_name) };
        return ((22 as i32)).wrapping_neg();
    }
    heap_pa = (*(rmem)).base;
    heap_size = (*(rmem)).size;
    (0 as i32);
    return qtee_shmbridge_register(heap_pa, heap_size, (((&raw mut (ns_vmids))) as *mut u32), (((&raw mut (ns_vm_perms))) as *mut u32), (((1 as i32)) as u32), (((6 as i32)) as u32), handle);
}

// source line 9826
unsafe extern "C" fn qseecom_register_shmbridge(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(qtee_shmbridge_is_enabled())) {
        return (0 as i32);
    }
    ret = qseecom_register_heap_shmbridge(pdev, ((b"qseecom_ta_mem\0".as_ptr()) as *mut u8), (((&raw mut (qseecom).ta_bridge_handle)) as *mut u64));
    if (ret) != 0 {
        return ret;
    }
    ret = qseecom_register_heap_shmbridge(pdev, ((b"qseecom_mem\0".as_ptr()) as *mut u8), (((&raw mut (qseecom).qseecom_bridge_handle)) as *mut u64));
    if (ret) != 0 {
        qtee_shmbridge_deregister((qseecom).ta_bridge_handle);
        return ret;
    }
    (qseecom).no_user_contig_mem_support = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,no-user-contig-mem-support\0".as_ptr()) as *const u8));
    if (!((qseecom).no_user_contig_mem_support)) {
        ret = qseecom_register_heap_shmbridge(pdev, ((b"user_contig_mem\0".as_ptr()) as *mut u8), (((&raw mut (qseecom).user_contig_bridge_handle)) as *mut u64));
        if (ret) != 0 {
            qtee_shmbridge_deregister((qseecom).qseecom_bridge_handle);
            qtee_shmbridge_deregister((qseecom).ta_bridge_handle);
            return ret;
        }
    }
    return (0 as i32);
}

// source line 9857
unsafe extern "C" fn qseecom_deregister_shmbridge() {
    qtee_shmbridge_deregister((qseecom).user_contig_bridge_handle);
    qtee_shmbridge_deregister((qseecom).qseecom_bridge_handle);
    qtee_shmbridge_deregister((qseecom).ta_bridge_handle);
}

// source line 9864
unsafe extern "C" fn qseecom_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit_unregister_bridge: {
        '__lbl_exit_deinit_dev: {
            '__lbl_exit_release_ce_data: {
                '__lbl_exit_deinit_clock: {
                    '__lbl_exit_deinit_bus: {
                        rc = (0 as i32);
                        rc = qseecom_register_shmbridge(pdev);
                        if (rc) != 0 {
                            return rc;
                        }
                        rc = qseecom_init_control();
                        if (rc) != 0 {
                            break '__lbl_exit_unregister_bridge;
                        }
                        rc = qseecom_init_dev(pdev);
                        if (rc) != 0 {
                            break '__lbl_exit_unregister_bridge;
                        }
                        rc = qseecom_parse_dt(pdev);
                        if (rc) != 0 {
                            break '__lbl_exit_deinit_dev;
                        }
                        rc = qseecom_retrieve_ce_data(pdev);
                        if (rc) != 0 {
                            break '__lbl_exit_deinit_dev;
                        }
                        rc = qseecom_init_clk();
                        if (rc) != 0 {
                            break '__lbl_exit_release_ce_data;
                        }
                        rc = qseecom_init_bus(pdev);
                        if (rc) != 0 {
                            break '__lbl_exit_deinit_clock;
                        }
                        rc = qseecom_send_app_region(pdev);
                        if (rc) != 0 {
                            break '__lbl_exit_deinit_bus;
                        }
                        rc = qseecom_create_kthreads();
                        if (rc) != 0 {
                            break '__lbl_exit_deinit_bus;
                        }
                        rc = qseecom_create_device(pdev);
                        if (rc) != 0 {
                            break '__lbl_exit_deinit_bus;
                        }
                        atomic_set((((&raw mut (qseecom).qseecom_state)) as *mut atomic_t), (2 as i32));
                        return (0 as i32);
                    } // label: exit_deinit_bus
                    qseecom_deinit_bus();
                } // label: exit_deinit_clock
                qseecom_deinit_clk();
            } // label: exit_release_ce_data
            qseecom_release_ce_data();
        } // label: exit_deinit_dev
        qseecom_deinit_dev();
    } // label: exit_unregister_bridge
    qseecom_deregister_shmbridge();
    return rc;
    0 as i32
}

// source line 9925
unsafe extern "C" fn qseecom_remove(mut pdev: *mut platform_device) {
    let mut kclient: *mut qseecom_registered_kclient_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_kclient_list);
    let mut kclient_tmp: *mut qseecom_registered_kclient_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_registered_kclient_list);
    let mut flags: u64 = (0 as u64);
    let mut ret: i32 = (0 as i32);
    atomic_set((((&raw mut (qseecom).qseecom_state)) as *mut atomic_t), (0 as i32));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (qseecom).registered_kclient_list_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut qseecom_registered_kclient_list = { {
}
((((((((*((((&raw mut (qseecom).registered_kclient_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_kclient_list) }; kclient = __v; __v }; { let __v: *mut qseecom_registered_kclient_list = { {
}
(((((((((*(kclient)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_kclient_list) }; kclient_tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut qseecom_registered_kclient_list = kclient_tmp; kclient = __v; __v }; { let __v: *mut qseecom_registered_kclient_list = { {
}
(((((((((*(kclient_tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qseecom_registered_kclient_list) }; kclient_tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(kclient)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qseecom).registered_kclient_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!((*(kclient)).handle).is_null())) {
                list_del((((&raw mut (*(kclient)).list)) as *mut list_head));
                kfree_sensitive(((kclient) as *const core::ffi::c_void));
                break '__kf_loop_1;
            }
            list_del((((&raw mut (*(kclient)).list)) as *mut list_head));
            mutex_lock((((&raw mut (app_access_lock))) as *mut mutex));
            ret = qseecom_unload_app((((*((*(kclient)).handle)).dev) as *mut qseecom_dev_handle), ((0 as i32)) != 0);
            mutex_unlock((((&raw mut (app_access_lock))) as *mut mutex));
            if (!((ret) != 0)) {
                kfree_sensitive((((*((*(kclient)).handle)).dev) as *const core::ffi::c_void));
                kfree_sensitive((((*(kclient)).handle) as *const core::ffi::c_void));
                kfree_sensitive(((kclient) as *const core::ffi::c_void));
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (qseecom).registered_kclient_list_lock)) as *mut spinlock), flags);
    if (((qseecom).qseos_version) > ((((4194304 as i32)) as u32))) {
        qseecom_unload_commonlib_image();
    }
    qseecom_deregister_shmbridge();
    kthread_stop((qseecom).unload_app_kthread_task);
    kthread_stop((qseecom).unregister_lsnr_kthread_task);
    qseecom_destroy_device();
    qseecom_deinit_bus();
    qseecom_deinit_clk();
    qseecom_release_ce_data();
    qseecom_deinit_dev();
}

// source line 9975
unsafe extern "C" fn qseecom_suspend(mut pdev: *mut platform_device, mut state: pm_message) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut qclk: *mut qseecom_clk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
    atomic_set((((&raw mut (qseecom).qseecom_state)) as *mut atomic_t), (1 as i32));
    if (qseecom).no_clock_support {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (clk_access_lock))) as *mut mutex));
    if ((*(qclk)).clk_access_cnt) != 0 {
        if (((*(qclk)).ce_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_disable_unprepare((*(qclk)).ce_clk);
        }
        if (((*(qclk)).ce_core_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_disable_unprepare((*(qclk)).ce_core_clk);
        }
        if (((*(qclk)).ce_bus_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            clk_disable_unprepare((*(qclk)).ce_bus_clk);
        }
    }
    mutex_unlock((((&raw mut (clk_access_lock))) as *mut mutex));
    if (qseecom).support_bus_scaling {
        mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
        if (((qseecom).current_mode) != ((0 as u32))) {
            ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), (0 as i32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013QSEECOM: %s: Fail to scale down bus\n\0".as_ptr()) as *const u8), ((b"qseecom_suspend\0".as_ptr()) as *const u8)) };
            } else {
                (qseecom).current_mode = (0 as u32);
            }
        }
        timer_delete_sync((((&raw mut (qseecom).bw_scale_down_timer)) as *mut timer_list));
        (qseecom).timer_running = ((0 as i32)) != 0;
        mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
        cancel_work_sync((((&raw mut (qseecom).bw_inactive_req_ws)) as *mut work_struct));
    }
    return (0 as i32);
}

// source line 10017
unsafe extern "C" fn qseecom_resume(mut pdev: *mut platform_device) -> i32 {
    let mut mode: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut qclk: *mut qseecom_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_clk);
    '__lbl_exit: {
        '__lbl_err: {
            '__lbl_ce_clk_err: {
                '__lbl_ce_bus_clk_err: {
                    mode = (0 as i32);
                    ret = (0 as i32);
                    qclk = (((&raw mut (qseecom).qsee)) as *mut qseecom_clk);
                    if (qseecom).no_clock_support {
                        break '__lbl_exit;
                    }
                    mutex_lock((((&raw mut (clk_access_lock))) as *mut mutex));
                    if ((*(qclk)).clk_access_cnt) != 0 {
                        if (((*(qclk)).ce_core_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                            ret = clk_prepare_enable((*(qclk)).ce_core_clk);
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013QSEECOM: %s: Unable to enable/prep CE core clk\n\0".as_ptr()) as *const u8), ((b"qseecom_resume\0".as_ptr()) as *const u8)) };
                                (*(qclk)).clk_access_cnt = (0 as u32);
                                break '__lbl_err;
                            }
                        }
                        if (((*(qclk)).ce_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                            ret = clk_prepare_enable((*(qclk)).ce_clk);
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013QSEECOM: %s: Unable to enable/prep CE iface clk\n\0".as_ptr()) as *const u8), ((b"qseecom_resume\0".as_ptr()) as *const u8)) };
                                (*(qclk)).clk_access_cnt = (0 as u32);
                                break '__lbl_ce_clk_err;
                            }
                        }
                        if (((*(qclk)).ce_bus_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                            ret = clk_prepare_enable((*(qclk)).ce_bus_clk);
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013QSEECOM: %s: Unable to enable/prep CE bus clk\n\0".as_ptr()) as *const u8), ((b"qseecom_resume\0".as_ptr()) as *const u8)) };
                                (*(qclk)).clk_access_cnt = (0 as u32);
                                break '__lbl_ce_bus_clk_err;
                            }
                        }
                    }
                    if (qseecom).support_bus_scaling {
                        mutex_lock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                        if (((qseecom).cumulative_mode) >= ((((3 as i32)) as u32))) {
                            mode = (3 as i32);
                        } else {
                            mode = (((qseecom).cumulative_mode) as i32);
                        }
                        if (((qseecom).cumulative_mode) != ((0 as u32))) {
                            ret = qseecom_bus_scale_update_request((((qseecom).qsee_perf_client) as i32), mode);
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013QSEECOM: %s: Fail to scale up bus to %d\n\0".as_ptr()) as *const u8), ((b"qseecom_resume\0".as_ptr()) as *const u8), mode) };
                            } else {
                                (qseecom).current_mode = ((mode) as u32);
                            }
                        }
                        if ((((*(qclk)).clk_access_cnt) != 0) || (((qseecom).cumulative_mode) != 0)) {
                            ((qseecom).bw_scale_down_timer).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((2000 as i32)) as u32))));
                            mod_timer((((&raw mut (qseecom).bw_scale_down_timer)) as *mut timer_list), ((qseecom).bw_scale_down_timer).expires);
                            (qseecom).timer_running = ((1 as i32)) != 0;
                        }
                        mutex_unlock((((&raw mut (qsee_bw_mutex))) as *mut mutex));
                    }
                    mutex_unlock((((&raw mut (clk_access_lock))) as *mut mutex));
                    break '__lbl_exit;
                } // label: ce_bus_clk_err
                if !((*(qclk)).ce_clk).is_null() {
                    clk_disable_unprepare((*(qclk)).ce_clk);
                }
            } // label: ce_clk_err
            if !((*(qclk)).ce_core_clk).is_null() {
                clk_disable_unprepare((*(qclk)).ce_core_clk);
            }
        } // label: err
        mutex_unlock((((&raw mut (clk_access_lock))) as *mut mutex));
        ret = ((5 as i32)).wrapping_neg();
    } // label: exit
    atomic_set((((&raw mut (qseecom).qseecom_state)) as *mut atomic_t), (2 as i32));
    return ret;
    0 as i32
}

// source line 10117
#[unsafe(no_mangle)]
unsafe extern "C" fn qseecom_init() -> i32 {
    return __platform_driver_register((((&raw mut (qseecom_plat_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"qseecom_dlkm\0".as_ptr()) as *const u8));
}

// source line 10122
#[unsafe(no_mangle)]
unsafe extern "C" fn qseecom_exit() {
    platform_driver_unregister((((&raw mut (qseecom_plat_driver))) as *mut platform_driver));
}

