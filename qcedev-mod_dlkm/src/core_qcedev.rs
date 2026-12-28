// ===========================================================================
// LAYER 1: Module Core Logic — qcedev
// Source: qcom/opensource/securemsm-kernel/crypto-qti/qcedev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut _std_init_vector_sha1_uint8: [u8; 20] = unsafe { { let mut __init: [u8; 20] = core::mem::zeroed();
__init[0] = (((103 as i32)) as u8);
__init[1] = (((69 as i32)) as u8);
__init[2] = (((35 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init[4] = (((239 as i32)) as u8);
__init[5] = (((205 as i32)) as u8);
__init[6] = (((171 as i32)) as u8);
__init[7] = (((137 as i32)) as u8);
__init[8] = (((152 as i32)) as u8);
__init[9] = (((186 as i32)) as u8);
__init[10] = (((220 as i32)) as u8);
__init[11] = (((254 as i32)) as u8);
__init[12] = (((16 as i32)) as u8);
__init[13] = (((50 as i32)) as u8);
__init[14] = (((84 as i32)) as u8);
__init[15] = (((118 as i32)) as u8);
__init[16] = (((195 as i32)) as u8);
__init[17] = (((210 as i32)) as u8);
__init[18] = (((225 as i32)) as u8);
__init[19] = (((240 as i32)) as u8);
__init } };
    pub static mut _std_init_vector_sha256_uint8: [u8; 32] = unsafe { { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (((106 as i32)) as u8);
__init[1] = (((9 as i32)) as u8);
__init[2] = (((230 as i32)) as u8);
__init[3] = (((103 as i32)) as u8);
__init[4] = (((187 as i32)) as u8);
__init[5] = (((103 as i32)) as u8);
__init[6] = (((174 as i32)) as u8);
__init[7] = (((133 as i32)) as u8);
__init[8] = (((60 as i32)) as u8);
__init[9] = (((110 as i32)) as u8);
__init[10] = (((243 as i32)) as u8);
__init[11] = (((114 as i32)) as u8);
__init[12] = (((165 as i32)) as u8);
__init[13] = (((79 as i32)) as u8);
__init[14] = (((245 as i32)) as u8);
__init[15] = (((58 as i32)) as u8);
__init[16] = (((81 as i32)) as u8);
__init[17] = (((14 as i32)) as u8);
__init[18] = (((82 as i32)) as u8);
__init[19] = (((127 as i32)) as u8);
__init[20] = (((155 as i32)) as u8);
__init[21] = (((5 as i32)) as u8);
__init[22] = (((104 as i32)) as u8);
__init[23] = (((140 as i32)) as u8);
__init[24] = (((31 as i32)) as u8);
__init[25] = (((131 as i32)) as u8);
__init[26] = (((217 as i32)) as u8);
__init[27] = (((171 as i32)) as u8);
__init[28] = (((91 as i32)) as u8);
__init[29] = (((224 as i32)) as u8);
__init[30] = (((205 as i32)) as u8);
__init[31] = (((25 as i32)) as u8);
__init } };
    pub static mut qcedev_sent_bw_req: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut hash_access_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut qcedev_device_no: u32 = 0 as u32;
    pub static mut driver_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut class_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static qcedev_match: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 113u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 101u8;
__init[0].compatible[8] = 100u8;
__init[0].compatible[9] = 101u8;
__init[0].compatible[10] = 118u8;
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 113u8;
__init[1].compatible[6] = 99u8;
__init[1].compatible[7] = 101u8;
__init[1].compatible[8] = 100u8;
__init[1].compatible[9] = 101u8;
__init[1].compatible[10] = 118u8;
__init[1].compatible[11] = 44u8;
__init[1].compatible[12] = 99u8;
__init[1].compatible[13] = 111u8;
__init[1].compatible[14] = 110u8;
__init[1].compatible[15] = 116u8;
__init[1].compatible[16] = 101u8;
__init[1].compatible[17] = 120u8;
__init[1].compatible[18] = 116u8;
__init[1].compatible[19] = 45u8;
__init[1].compatible[20] = 98u8;
__init[1].compatible[21] = 97u8;
__init[1].compatible[22] = 110u8;
__init[1].compatible[23] = 107u8;
__init } };
    pub static qcedev_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(qcedev_ioctl);
__init.open = Some(qcedev_open);
__init.release = Some(qcedev_release);
__init } };
    pub static mut qce_dev: [qcedev_control; 1] = unsafe { { let mut __init: [qcedev_control; 1] = core::mem::zeroed();
__init[0].magic = (((1447249220 as i32)) as u32);
__init } };
    pub static mut _qcedev_stat: qcedev_stat = unsafe { core::mem::zeroed() };
    pub static mut _debug_dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut _debug_read_buf: [u8; 1024] = [0 as u8; 1024];
    pub static mut _debug_qcedev: i32 = 0 as i32;
    pub static mut qcedev_plat_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(qcedev_probe);
__init.remove = Some(qcedev_remove);
__init.suspend = Some(qcedev_suspend);
__init.resume = Some(qcedev_resume);
__init.driver.name = ((b"qce\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (qcedev_match))) as *const of_device_id);
__init } };
    pub static _debug_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_debug_stats_read);
__init.write = Some(_debug_stats_write);
__init } };
}
use __globals::_std_init_vector_sha1_uint8;
use __globals::_std_init_vector_sha256_uint8;
use __globals::qcedev_sent_bw_req;
use __globals::hash_access_lock;
use __globals::qcedev_device_no;
use __globals::driver_class;
use __globals::class_dev;
use __globals::qcedev_match;
use __globals::qcedev_fops;
use __globals::qce_dev;
use __globals::_qcedev_stat;
use __globals::_debug_dent;
use __globals::_debug_read_buf;
use __globals::_debug_qcedev;
use __globals::qcedev_plat_driver;
use __globals::_debug_stats_ops;

core::arch::global_asm!(".globl __mod_device_table__kmod_qcedev_mod_dlkm__of__qcedev_match\n.set __mod_device_table__kmod_qcedev_mod_dlkm__of__qcedev_match, qcedev_match\n.type __mod_device_table__kmod_qcedev_mod_dlkm__of__qcedev_match, %object\n.size __mod_device_table__kmod_qcedev_mod_dlkm__of__qcedev_match, 600");
core::arch::global_asm!(".globl init_module\n.set init_module, qcedev_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, qcedev_exit");

// source line 121
unsafe extern "C" fn qcedev_control_clocks(mut podev: *mut qcedev_control, mut enable: bool) -> i32 {
    let mut control_flag: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    if ((*(podev)).ce_support).req_bw_before_clk {
        if enable {
            control_flag = (((2 as i32)) as u32);
        } else {
            control_flag = (((3 as i32)) as u32);
        }
    } else {
        if enable {
            control_flag = (((1 as i32)) as u32);
        } else {
            control_flag = (((4 as i32)) as u32);
        }
    }
    match ((control_flag) as i128) {
        1 => '__kf_sw_1: {
            ret = qce_enable_clk((*(podev)).qce);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable enable clk\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                return ret;
            }
            ret = icc_set_bw((*(podev)).icc_path, (*(podev)).icc_avg_bw, (*(podev)).icc_peak_bw);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to set high bw\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                ret = qce_disable_clk((*(podev)).qce);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s Unable disable clk\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                }
                return ret;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = icc_set_bw((*(podev)).icc_path, (*(podev)).icc_avg_bw, (*(podev)).icc_peak_bw);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to set high bw\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                return ret;
            }
            ret = qce_enable_clk((*(podev)).qce);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable enable clk\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                ret = icc_set_bw((*(podev)).icc_path, (0 as u32), (0 as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s Unable to set low bw\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                }
                return ret;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = qce_disable_clk((*(podev)).qce);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to disable clk\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                return ret;
            }
            ret = icc_set_bw((*(podev)).icc_path, (0 as u32), (0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to set low bw\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                ret = qce_enable_clk((*(podev)).qce);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s Unable enable clk\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                }
                return ret;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = icc_set_bw((*(podev)).icc_path, (0 as u32), (0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to set low bw\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                return ret;
            }
            ret = qce_disable_clk((*(podev)).qce);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to disable clk\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                ret = icc_set_bw((*(podev)).icc_path, (*(podev)).icc_avg_bw, (*(podev)).icc_peak_bw);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s Unable to set high bw\n\0".as_ptr()) as *const u8), ((b"qcedev_control_clocks\0".as_ptr()) as *const u8)) };
                }
                return ret;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((2 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 209
unsafe extern "C" fn qcedev_ce_high_bw_req(mut podev: *mut qcedev_control, mut high_bw_req: bool) {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit_unlock_mutex: {
        ret = (0 as i32);
        if ((podev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control))) {
            return;
        }
        mutex_lock((((&raw mut (qcedev_sent_bw_req))) as *mut mutex));
        if high_bw_req {
            if (((*(podev)).high_bw_req_count) == ((0 as u32))) {
                ret = qcedev_control_clocks(podev, ((1 as i32)) != 0);
                if (ret) != 0 {
                    break '__lbl_exit_unlock_mutex;
                }
                ret = qce_set_irqs((*(podev)).qce, ((1 as i32)) != 0);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s: could not enable bam irqs, ret = %d\0".as_ptr()) as *const u8), ((b"qcedev_ce_high_bw_req\0".as_ptr()) as *const u8), ret) };
                    qcedev_control_clocks(podev, ((0 as i32)) != 0);
                    break '__lbl_exit_unlock_mutex;
                }
            }
            { let __lp = ((&raw mut (*(podev)).high_bw_req_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((*(podev)).high_bw_req_count) == ((((1 as i32)) as u32))) {
                ret = qce_set_irqs((*(podev)).qce, ((0 as i32)) != 0);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s: could not disable bam irqs, ret = %d\0".as_ptr()) as *const u8), ((b"qcedev_ce_high_bw_req\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit_unlock_mutex;
                }
                ret = qcedev_control_clocks(podev, ((0 as i32)) != 0);
                if (ret) != 0 {
                    break '__lbl_exit_unlock_mutex;
                }
            }
            { let __lp = ((&raw mut (*(podev)).high_bw_req_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    } // label: exit_unlock_mutex
    mutex_unlock((((&raw mut (qcedev_sent_bw_req))) as *mut mutex));
}

// source line 295
unsafe extern "C" fn qcedev_minor_to_control(mut n: u32) -> *mut qcedev_control {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (qce_dev))) as *mut qcedev_control)).wrapping_offset((i) as isize))).minor) as u32)) == (n)) {
                return (((((((&raw mut (qce_dev))) as *mut qcedev_control)).wrapping_offset((n) as isize))) as *mut qcedev_control);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
}

// source line 306
unsafe extern "C" fn qcedev_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut handle: *mut qcedev_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_handle);
    let mut podev: *mut qcedev_control = qcedev_minor_to_control((((*(inode)).i_rdev) & ((1048575 as u32))));
    if ((podev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control))) {
        { {
}
_printk(((b"\x013%s: no such device %d\n\0".as_ptr()) as *const u8), ((b"qcedev_open\0".as_ptr()) as *const u8), (((*(inode)).i_rdev) & ((1048575 as u32)))) };
        return ((2 as i32)).wrapping_neg();
    }
    handle = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((240u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((240u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qcedev_handle);
    if ((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_handle))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(handle)).cntl = podev;
    (*(file)).private_data = ((handle) as *mut core::ffi::c_void);
    qcedev_ce_high_bw_req(podev, ((1 as i32)) != 0);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut ((*(handle)).registeredbufs).lock)) as *mut mutex), ((b"&handle->registeredbufs.lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut ((*(handle)).registeredbufs).list)) as *mut list_head));
    return (0 as i32);
}

// source line 332
unsafe extern "C" fn qcedev_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut handle: *mut qcedev_handle = (((*(file)).private_data) as *mut qcedev_handle);
    podev = (*(handle)).cntl;
    if ((((podev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control)))) && ((((*(podev)).magic) != ((((1447249220 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013%s: invalid handle %pK\n\0".as_ptr()) as *const u8), ((b"qcedev_release\0".as_ptr()) as *const u8), podev) };
    }
    if !(podev).is_null() {
        qcedev_ce_high_bw_req(podev, ((0 as i32)) != 0);
    }
    if (qcedev_unmap_all_buffers(((handle) as *mut core::ffi::c_void))) != 0 {
        { {
}
_printk(((b"\x013%s: failed to unmap all ion buffers\n\0".as_ptr()) as *const u8), ((b"qcedev_release\0".as_ptr()) as *const u8)) };
    }
    kfree_sensitive(((handle) as *const core::ffi::c_void));
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 355
unsafe extern "C" fn req_done(mut data: u64) {
    let mut podev: *mut qcedev_control = ((data) as *mut qcedev_control);
    let mut areq: *mut qcedev_async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    let mut flags: u64 = (0 as u64);
    let mut new_req: *mut qcedev_async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(podev)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    areq = (*(podev)).active_command;
    (*(podev)).active_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    if !(areq).is_null() {
        (*(areq)).state = (((3 as i32)) as u16);
        if (!((*(areq)).timed_out)) {
            complete((((&raw mut (*(areq)).complete)) as *mut completion));
        }
    }
    if (!((list_empty((((((&raw mut (*(podev)).ready_commands)) as *mut list_head)) as *const list_head))) != 0)) {
        new_req = { {
}
(((((((((*(podev)).ready_commands).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcedev_async_req) };
        list_del((((&raw mut (*(new_req)).list)) as *mut list_head));
        (*(new_req)).state = (0 as u16);
        __wake_up((((&raw mut (*(new_req)).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    spin_unlock_irqrestore((((&raw mut (*(podev)).lock)) as *mut spinlock), flags);
}

// source line 384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_sha_req_cb(mut cookie: *mut core::ffi::c_void, mut digest: *mut u8, mut authdata: *mut u8, mut ret: i32) {
    let mut areq: *mut qcedev_sha_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_sha_req);
    let mut pdev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut handle: *mut qcedev_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_handle);
    let mut auth32: *mut u32 = ((authdata) as *mut u32);
    areq = ((cookie) as *mut qcedev_sha_req);
    if (((!(!(areq).is_null()))) || ((!(!((*(areq)).cookie).is_null())))) {
        return;
    }
    handle = (((*(areq)).cookie) as *mut qcedev_handle);
    if (((!(!(handle).is_null()))) || ((!(!((*(handle)).cntl).is_null())))) {
        return;
    }
    pdev = (*(handle)).cntl;
    if (!(!(pdev).is_null())) {
        return;
    }
    if !(digest).is_null() {
        memcpy((((((((((&raw mut ((*(handle)).sha_ctxt).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((digest) as *const core::ffi::c_void), (((32 as i32)) as u64));
    }
    if !(authdata).is_null() {
        (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(auth32).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(auth32).wrapping_offset(((1 as i32)) as isize));
    }
    tasklet_schedule((((&raw mut (*(pdev)).done_tasklet)) as *mut tasklet_struct));
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_cipher_req_cb(mut cookie: *mut core::ffi::c_void, mut icv: *mut u8, mut iv: *mut u8, mut ret: i32) {
    let mut areq: *mut qcedev_cipher_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_cipher_req);
    let mut handle: *mut qcedev_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_handle);
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut qcedev_areq: *mut qcedev_async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    areq = ((cookie) as *mut qcedev_cipher_req);
    if (((!(!(areq).is_null()))) || ((!(!((*(areq)).cookie).is_null())))) {
        return;
    }
    handle = (((*(areq)).cookie) as *mut qcedev_handle);
    if (((!(!(handle).is_null()))) || ((!(!((*(handle)).cntl).is_null())))) {
        return;
    }
    podev = (*(handle)).cntl;
    if (!(!(podev).is_null())) {
        return;
    }
    qcedev_areq = (*(podev)).active_command;
    if ((!(iv).is_null()) && (!(qcedev_areq).is_null())) {
        memcpy((((((((((&raw mut ((*(qcedev_areq)).cipher_op_req).iv)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((iv) as *const core::ffi::c_void), ((((*(qcedev_areq)).cipher_op_req).ivlen) as u64));
    }
    tasklet_schedule((((&raw mut (*(podev)).done_tasklet)) as *mut tasklet_struct));
}

// source line 444
unsafe extern "C" fn start_cipher_req(mut podev: *mut qcedev_control, mut current_req_info: *mut i32) -> i32 {
    let mut qcedev_areq: *mut qcedev_async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    let mut creq: qce_req = core::mem::zeroed::<qce_req>();
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_unsupported: {
        ret = (0 as i32);
        memset((((((&raw mut (creq))) as *mut qce_req)) as *mut core::ffi::c_void), (0 as i32), (176u64));
        qcedev_areq = (*(podev)).active_command;
        ((*(qcedev_areq)).cipher_req).cookie = (((*(qcedev_areq)).handle) as *mut core::ffi::c_void);
        if ((((((*(qcedev_areq)).cipher_op_req).use_pmem) as i32)) == ((1 as i32))) {
            { {
}
_printk(((b"\x013%s: Use of PMEM is not supported\n\0".as_ptr()) as *const u8), ((b"start_cipher_req\0".as_ptr()) as *const u8)) };
            break '__lbl_unsupported;
        }
        (creq).pmem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_pmem_info);
        match ((((*(qcedev_areq)).cipher_op_req).alg) as i128) {
            0 => '__kf_sw_1: {
                (creq).alg = (0 as u32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                (creq).alg = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (creq).alg = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return ((22 as i32)).wrapping_neg();
            },
        }
        match ((((*(qcedev_areq)).cipher_op_req).mode) as i128) {
            0 | 5 => '__kf_sw_2: {
                (creq).mode = (0 as u32);
                break '__kf_sw_2;
            },
            1 | 6 => '__kf_sw_2: {
                (creq).mode = (((1 as i32)) as u32);
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                (creq).mode = (((2 as i32)) as u32);
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                (creq).mode = (((3 as i32)) as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                return ((22 as i32)).wrapping_neg();
            },
        }
        if (((((creq).alg) == ((((2 as i32)) as u32)))) && ((((creq).mode) == ((((2 as i32)) as u32))))) {
            (creq).dir = (0 as u32);
        } else {
            if ((((*(qcedev_areq)).cipher_op_req).op) == ((((1 as i32)) as u32))) {
                (creq).dir = (0 as u32);
            } else {
                (creq).dir = (((1 as i32)) as u32);
            }
        }
        (creq).iv = (((((((&raw mut ((*(qcedev_areq)).cipher_op_req).iv)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        (creq).ivsize = ((*(qcedev_areq)).cipher_op_req).ivlen;
        (creq).iv_ctr_size = (0 as u32);
        (creq).enckey = (((((((&raw mut ((*(qcedev_areq)).cipher_op_req).enckey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        (creq).encklen = ((*(qcedev_areq)).cipher_op_req).encklen;
        (creq).cryptlen = ((*(qcedev_areq)).cipher_op_req).data_len;
        if ((((*(qcedev_areq)).cipher_op_req).encklen) == ((0 as u32))) {
            if ((((((*(qcedev_areq)).cipher_op_req).op) == ((((3 as i32)) as u32)))) || (((((*(qcedev_areq)).cipher_op_req).op) == ((((2 as i32)) as u32))))) {
                (creq).op = (((1 as i32)) as u32);
            } else {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((64 as i32)))) { break '__kf_loop_3; }
                        if (((((*((((&raw mut ((*(qcedev_areq)).cipher_op_req).enckey)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((0 as i32))) {
                            break '__kf_loop_3;
                        }
                    }
                }
                if ((((((*(podev)).platform_support).hw_key_support) == ((((1 as i32)) as u32)))) && (((i) == ((64 as i32))))) {
                    (creq).op = (0 as u32);
                } else {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_unsupported;
                }
            }
        } else {
            (creq).op = (0 as u32);
        }
        (creq).qce_cb = Some(qcedev_cipher_req_cb);
        (creq).areq = (((((&raw mut (*(qcedev_areq)).cipher_req)) as *mut qcedev_cipher_req)) as *mut core::ffi::c_void);
        (creq).flags = (0 as u32);
        (creq).offload_op = (0 as u32);
        ret = qce_ablk_cipher_req((*(podev)).qce, (((&raw mut (creq))) as *mut qce_req));
        (*(current_req_info)) = (creq).current_req_info;
    } // label: unsupported
    (*(qcedev_areq)).err = (if (ret) != 0 { ((6 as i32)).wrapping_neg() } else { (0 as i32) });
    return ret;
    0 as i32
}

// source line 549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_offload_cipher_req_cb(mut cookie: *mut core::ffi::c_void, mut icv: *mut u8, mut iv: *mut u8, mut ret: i32) {
    let mut areq: *mut qcedev_cipher_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_cipher_req);
    let mut handle: *mut qcedev_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_handle);
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut qcedev_areq: *mut qcedev_async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    areq = ((cookie) as *mut qcedev_cipher_req);
    if (((!(!(areq).is_null()))) || ((!(!((*(areq)).cookie).is_null())))) {
        return;
    }
    handle = (((*(areq)).cookie) as *mut qcedev_handle);
    if (((!(!(handle).is_null()))) || ((!(!((*(handle)).cntl).is_null())))) {
        return;
    }
    podev = (*(handle)).cntl;
    if (!(!(podev).is_null())) {
        return;
    }
    qcedev_areq = (*(podev)).active_command;
    if ((!(iv).is_null()) && (!(qcedev_areq).is_null())) {
        memcpy((((((((((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).iv)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((iv) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).ivlen)) as *const u32)) as u64));
    }
    tasklet_schedule((((&raw mut (*(podev)).done_tasklet)) as *mut tasklet_struct));
}

// source line 575
unsafe extern "C" fn start_offload_cipher_req(mut podev: *mut qcedev_control, mut current_req_info: *mut i32) -> i32 {
    let mut qcedev_areq: *mut qcedev_async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    let mut creq: qce_req = core::mem::zeroed::<qce_req>();
    let mut patt_sz: u8 = (0 as u8);
    let mut proc_data_sz: u8 = (0 as u8);
    let mut ret: i32 = (0 as i32);
    memset((((((&raw mut (creq))) as *mut qce_req)) as *mut core::ffi::c_void), (0 as i32), (176u64));
    qcedev_areq = (*(podev)).active_command;
    ((*(qcedev_areq)).cipher_req).cookie = (((*(qcedev_areq)).handle) as *mut core::ffi::c_void);
    match ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).alg)) as *const u32)) as i128) {
        2 => '__kf_sw_1: {
            (creq).alg = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    match ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).mode)) as *const u32)) as i128) {
        0 => '__kf_sw_2: {
            (creq).mode = (0 as u32);
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            (creq).mode = (((2 as i32)) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).is_copy_op)) as *const u8)) as i32)) != 0) || ((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).encrypt)) as *const u8)) as i32)) != 0)) {
        (creq).dir = (0 as u32);
    } else {
        match ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).op)) as *const u32)) as i128) {
            1 | 2 | 3 | 4 => '__kf_sw_3: {
                (creq).dir = (((1 as i32)) as u32);
                break '__kf_sw_3;
            },
            5 => '__kf_sw_3: {
                (creq).dir = (0 as u32);
                break '__kf_sw_3;
            },
            _ => '__kf_sw_3: {
                return ((22 as i32)).wrapping_neg();
            },
        }
    }
    (creq).iv = (((((((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).iv)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    (creq).ivsize = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).ivlen)) as *const u32);
    (creq).iv_ctr_size = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).iv_ctr_size)) as *const u32);
    (creq).encklen = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).encklen)) as *const u32);
    (creq).flags = (((2 as i32)) as u32);
    (creq).op = (((1 as i32)) as u32);
    (creq).offload_op = ((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).op)) as *const u32)) as i32)) as u32);
    if (core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).is_copy_op)) as *const u8)) != 0 {
        (creq).is_copy_op = ((1 as i32)) != 0;
    }
    (creq).cryptlen = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).data_len)) as *const u32);
    (creq).qce_cb = Some(qcedev_offload_cipher_req_cb);
    (creq).areq = (((((&raw mut (*(qcedev_areq)).cipher_req)) as *mut qcedev_cipher_req)) as *mut core::ffi::c_void);
    patt_sz = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).pattern_info)) as *mut pattern_info)).patt_sz)) as *const u8);
    proc_data_sz = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).pattern_info)) as *mut pattern_info)).proc_data_sz)) as *const u8);
    (creq).is_pattern_valid = (core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).is_pattern_valid)) as *const u8)) != 0;
    if (creq).is_pattern_valid {
        (creq).pattern_info = (((1 as i32)) as u32);
        if (patt_sz) != 0 {
            { let __lp = ((&raw mut (creq).pattern_info)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((patt_sz) as i32)).wrapping_sub((1 as i32)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        }
        if (proc_data_sz) != 0 {
            { let __lp = ((&raw mut (creq).pattern_info)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((proc_data_sz) as i32)).wrapping_sub((1 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        }
        { let __lp = ((&raw mut (creq).pattern_info)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).pattern_info)) as *mut pattern_info)).patt_offset)) as *const u8)) as i32)) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    (creq).block_offset = ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).block_offset)) as *const u8)) as u32);
    ret = qce_ablk_cipher_req((*(podev)).qce, (((&raw mut (creq))) as *mut qce_req));
    (*(current_req_info)) = (creq).current_req_info;
    (*(qcedev_areq)).err = (if (ret) != 0 { ((6 as i32)).wrapping_neg() } else { (0 as i32) });
    return ret;
}

// source line 667
unsafe extern "C" fn start_sha_req(mut podev: *mut qcedev_control, mut current_req_info: *mut i32) -> i32 {
    let mut qcedev_areq: *mut qcedev_async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    let mut sreq: qce_sha_req = core::mem::zeroed::<qce_sha_req>();
    let mut ret: i32 = (0 as i32);
    let mut handle: *mut qcedev_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_handle);
    qcedev_areq = (*(podev)).active_command;
    handle = (*(qcedev_areq)).handle;
    match ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) as i128) {
        0 => '__kf_sw_1: {
            (sreq).alg = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (sreq).alg = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((*(podev)).ce_support).sha_hmac {
                (sreq).alg = (((2 as i32)) as u32);
                (sreq).authkey = (((((((&raw mut ((*(handle)).sha_ctxt).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                (sreq).authklen = (((64 as i32)) as u32);
            } else {
                (sreq).alg = (0 as u32);
                (sreq).authkey = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((*(podev)).ce_support).sha_hmac {
                (sreq).alg = (((3 as i32)) as u32);
                (sreq).authkey = (((((((&raw mut ((*(handle)).sha_ctxt).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                (sreq).authklen = (((64 as i32)) as u32);
            } else {
                (sreq).alg = (((1 as i32)) as u32);
                (sreq).authkey = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (sreq).alg = (((4 as i32)) as u32);
            (sreq).authkey = (((((((&raw mut ((*(handle)).sha_ctxt).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            (sreq).authklen = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authklen)) as *const u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013Algorithm %d not supported, exiting\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).cookie)) as *mut *mut core::ffi::c_void, ((handle) as *mut core::ffi::c_void));
    (sreq).qce_cb = Some(qcedev_sha_req_cb);
    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) != ((((4 as i32)) as u32))) {
        (*((((&raw mut (sreq).auth_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (sreq).auth_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (sreq).auth_data)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (sreq).auth_data)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
        (sreq).digest = (((((((&raw mut ((*(handle)).sha_ctxt).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        (sreq).first_blk = (((*(handle)).sha_ctxt).first_blk) != 0;
        (sreq).last_blk = (((*(handle)).sha_ctxt).last_blk) != 0;
    }
    (sreq).size = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).nbytes)) as *const u32);
    (sreq).src = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *const *mut scatterlist);
    (sreq).areq = ((((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)) as *mut core::ffi::c_void);
    (sreq).flags = (0 as u32);
    ret = qce_process_sha_req((*(podev)).qce, (((&raw mut (sreq))) as *mut qce_sha_req));
    (*(current_req_info)) = (sreq).current_req_info;
    (*(qcedev_areq)).err = (if (ret) != 0 { ((6 as i32)).wrapping_neg() } else { (0 as i32) });
    return ret;
}

// source line 743
unsafe extern "C" fn qcedev_check_crypto_status(mut qcedev_areq: *mut qcedev_async_req, mut handle: *mut core::ffi::c_void) {
    let mut error: qce_error = { let mut __init: qce_error = core::mem::zeroed();
__init.no_error = ((0 as i32)) != 0;
__init };
    core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).err)) as *mut u32, (0 as u32));
    qce_get_crypto_status(handle, (((&raw mut (error))) as *mut qce_error));
    if (error).timer_error {
        core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).err)) as *mut u32, (((2 as i32)) as u32));
    } else {
        if (error).key_paused {
            core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).err)) as *mut u32, (((3 as i32)) as u32));
        } else {
            if (error).generic_error {
                core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).err)) as *mut u32, (((1 as i32)) as u32));
            }
        }
    }
    return;
}

// source line 767
unsafe extern "C" fn submit_req(mut qcedev_areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle) -> i32 {
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut pstat: *mut qcedev_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_stat);
    let mut current_req_info: i32 = 0 as i32;
    let mut wait: i32 = 0 as i32;
    let mut new_req: *mut qcedev_async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    let mut retries: i32 = 0 as i32;
    let mut req_wait: i32 = 0 as i32;
    let mut crypto_wait: u32 = 0 as u32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flags = (0 as u64);
                ret = (0 as i32);
                current_req_info = (0 as i32);
                wait = (1500 as i32);
                new_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
                retries = (0 as i32);
                req_wait = (5000 as i32);
                crypto_wait = (0 as u32);
                (*(qcedev_areq)).err = (0 as i32);
                podev = (*(handle)).cntl;
                {
                    __init_waitqueue_head((((&raw mut (*(qcedev_areq)).wait_q)) as *mut wait_queue_head), ((b"&qcedev_areq->wait_q\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(podev)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                '__kf_loop_1: loop {
                    '__kf_dw_1: {
                        if (((*(podev)).active_command) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req))) {
                            (*(podev)).active_command = qcedev_areq;
                            (*(qcedev_areq)).state = (((2 as i32)) as u16);
                            match (((*(qcedev_areq)).op_type) as i128) {
                                0 => '__kf_sw_2: {
                                    ret = start_cipher_req(podev, (((&raw mut (current_req_info))) as *mut i32));
                                    crypto_wait = (((1500 as i32)) as u32);
                                    break '__kf_sw_2;
                                },
                                2 => '__kf_sw_2: {
                                    ret = start_offload_cipher_req(podev, (((&raw mut (current_req_info))) as *mut i32));
                                    crypto_wait = (((50 as i32)) as u32);
                                    break '__kf_sw_2;
                                },
                                _ => '__kf_sw_2: {
                                    crypto_wait = (((1500 as i32)) as u32);
                                    ret = start_sha_req(podev, (((&raw mut (current_req_info))) as *mut i32));
                                    break '__kf_sw_2;
                                },
                            }
                        } else {
                            list_add_tail((((&raw mut (*(qcedev_areq)).list)) as *mut list_head), (((&raw mut (*(podev)).ready_commands)) as *mut list_head));
                            (*(qcedev_areq)).state = (((1 as i32)) as u16);
                            req_wait = (({ let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
if (!(({ let mut __cond: bool = (((((*(qcedev_areq)).state) as i32)) == ((0 as i32)));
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
__ret__1 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_203: loop {
        __int = prepare_to_wait_event((((&raw mut (*(qcedev_areq)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((((*(qcedev_areq)).state) as i32)) == ((0 as i32)));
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
        spin_unlock_irq((((&raw mut (*(podev)).lock)) as *mut spinlock));
        __ret__1 = schedule_timeout(__ret__1);
        spin_lock_irq((((&raw mut (*(podev)).lock)) as *mut spinlock));
        if ({ let mut __cond__3: bool = (((((*(qcedev_areq)).state) as i32)) == ((0 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_203;
        }
    }
}
finish_wait((((&raw mut (*(qcedev_areq)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                            if ((((req_wait) == ((0 as i32)))) || (((req_wait) == (((512 as i32)).wrapping_neg())))) {
                                { {
}
_printk(((b"\x013%s: request timed out, req_wait = %d\n\0".as_ptr()) as *const u8), ((b"submit_req\0".as_ptr()) as *const u8), req_wait) };
                                list_del_init((((&raw mut (*(qcedev_areq)).list)) as *mut list_head));
                                spin_unlock_irqrestore((((&raw mut (*(podev)).lock)) as *mut spinlock), flags);
                                return (if ((req_wait) == ((0 as i32))) { ((110 as i32)).wrapping_neg() } else { req_wait });
                            }
                        }
                    }
                    if !((((((*(qcedev_areq)).state) as i32)) != ((2 as i32)))) { break '__kf_loop_1; }
                }
                if ((ret) != ((0 as i32))) {
                    (*(podev)).active_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
                    if (!((list_empty((((((&raw mut (*(podev)).ready_commands)) as *mut list_head)) as *const list_head))) != 0)) {
                        new_req = { {
}
(((((((((*(podev)).ready_commands).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcedev_async_req) };
                        list_del((((&raw mut (*(new_req)).list)) as *mut list_head));
                        (*(new_req)).state = (0 as u16);
                        __wake_up((((&raw mut (*(new_req)).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(podev)).lock)) as *mut spinlock), flags);
                (*(qcedev_areq)).timed_out = ((0 as i32)) != 0;
                if ((ret) == ((0 as i32))) {
                    wait = ((wait_for_completion_timeout((((&raw mut (*(qcedev_areq)).complete)) as *mut completion), msecs_to_jiffies(crypto_wait))) as i32);
                }
                if (!((wait) != 0)) {
                    { {
}
_printk(((b"\x013%s: wait timed out, req info = %d\n\0".as_ptr()) as *const u8), ((b"submit_req\0".as_ptr()) as *const u8), current_req_info) };
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(podev)).lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    (*(qcedev_areq)).timed_out = ((1 as i32)) != 0;
                    spin_unlock_irqrestore((((&raw mut (*(podev)).lock)) as *mut spinlock), flags);
                    qcedev_check_crypto_status(qcedev_areq, (*(podev)).qce);
                    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).err)) as *const u32)) == ((0 as u32))) {
                        { {
}
_printk(((b"\x013%s: no error, wait for request to be done\0".as_ptr()) as *const u8), ((b"submit_req\0".as_ptr()) as *const u8)) };
                        '__kf_loop_3: while (((((((*(qcedev_areq)).state) as i32)) != ((3 as i32)))) && (((retries) < ((333 as i32))))) {
                            usleep_range((((3000 as i32)) as u64), (((5000 as i32)) as u64));
                            { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
                            { {
}
_printk(((b"\x013%s: waiting for req state to be done, retries = %d\0".as_ptr()) as *const u8), ((b"submit_req\0".as_ptr()) as *const u8), retries) };
                        }
                        return (0 as i32);
                    }
                    ret = qce_manage_timeout((*(podev)).qce, current_req_info);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013%s: error during manage timeout\0".as_ptr()) as *const u8), ((b"submit_req\0".as_ptr()) as *const u8)) };
                    }
                    req_done(((podev) as u64));
                    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).err)) as *const u32)) != ((0 as u32))) {
                        return (0 as i32);
                    }
                }
                if (ret) != 0 {
                    (*(qcedev_areq)).err = ((5 as i32)).wrapping_neg();
                }
                pstat = (((&raw mut (_qcedev_stat))) as *mut qcedev_stat);
                if (((*(qcedev_areq)).op_type) == ((0 as u32))) {
                    match ((((*(qcedev_areq)).cipher_op_req).op) as i128) {
                        0 => '__kf_sw_4: {
                            if ((*(qcedev_areq)).err) != 0 {
                                { let __lp = ((&raw mut (*(pstat)).qcedev_dec_fail)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            } else {
                                { let __lp = ((&raw mut (*(pstat)).qcedev_dec_success)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                            break '__kf_sw_4;
                        },
                        1 => '__kf_sw_4: {
                            if ((*(qcedev_areq)).err) != 0 {
                                { let __lp = ((&raw mut (*(pstat)).qcedev_enc_fail)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            } else {
                                { let __lp = ((&raw mut (*(pstat)).qcedev_enc_success)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                            break '__kf_sw_4;
                        },
                        _ => '__kf_sw_4: {
                            break '__kf_sw_4;
                        },
                    }
                } else {
                    if (((*(qcedev_areq)).op_type) == ((((2 as i32)) as u32))) {
                    } else {
                        if ((*(qcedev_areq)).err) != 0 {
                            { let __lp = ((&raw mut (*(pstat)).qcedev_sha_fail)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        } else {
                            { let __lp = ((&raw mut (*(pstat)).qcedev_sha_success)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                }
                return (*(qcedev_areq)).err;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 924
unsafe extern "C" fn qcedev_sha_init(mut areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle) -> i32 {
    let mut sha_ctxt: *mut qcedev_sha_ctxt = (((&raw mut (*(handle)).sha_ctxt)) as *mut qcedev_sha_ctxt);
    memset(((sha_ctxt) as *mut core::ffi::c_void), (0 as i32), (188u64));
    (*(sha_ctxt)).first_blk = (((1 as i32)) as u8);
    if ((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((0 as u32)))) || (((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((2 as i32)) as u32))))) {
        memcpy((((((((((&raw mut (*(sha_ctxt)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha1_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((20 as i32)) as u64));
        (*(sha_ctxt)).diglen = (((20 as i32)) as u32);
    } else {
        if ((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((1 as i32)) as u32)))) || (((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((3 as i32)) as u32))))) {
            memcpy((((((((((&raw mut (*(sha_ctxt)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha256_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
            (*(sha_ctxt)).diglen = (((32 as i32)) as u32);
        }
    }
    (*(sha_ctxt)).init_done = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 951
unsafe extern "C" fn qcedev_sha_update_max_xfer(mut qcedev_areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle, mut sg_src: *mut scatterlist) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut total: u32 = 0 as u32;
    let mut user_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut k_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut k_buf_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: u32 = (0 as u32);
    let mut k_align_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sha_pad_len: u32 = (0 as u32);
    let mut trailing_buf_len: u32 = (0 as u32);
    let mut t_buf: u32 = ((*(handle)).sha_ctxt).trailing_buf_len;
    let mut sha_block_size: u32 = 0 as u32;
    total = ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data_len)) as *const u32)).wrapping_add(t_buf));
    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((0 as u32))) {
        sha_block_size = (((64 as i32)) as u32);
    } else {
        sha_block_size = (((64 as i32)) as u32);
    }
    if ((total) <= (sha_block_size)) {
        let mut len: u32 = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data_len)) as *const u32);
        i = (0 as i32);
        k_src = (((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset((t_buf) as isize))) as *mut u8);
        '__kf_loop_1: while ((len) > ((0 as u32))) {
            user_src = ((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
            if ((!(user_src).is_null()) && ((copy_from_user(((k_src) as *mut core::ffi::c_void), ((((user_src) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as u64))) != 0)) {
                return ((14 as i32)).wrapping_neg();
            }
            { let __old = len; let __nv = __old.wrapping_sub(((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len); len = __nv; __nv };
            { let __old = k_src; let __nv = __old.wrapping_offset((((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as isize); k_src = __nv; __nv };
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        ((*(handle)).sha_ctxt).trailing_buf_len = total;
        return (0 as i32);
    }
    buf_size = ((total).wrapping_add((((128 as i32)) as u32)));
    k_buf_src = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((k_buf_src) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((12 as i32)).wrapping_neg();
    }
    k_align_src = ((((((((k_buf_src) as u64)).wrapping_add((63 as u64)))) & ((!((63 as u64)))))) as *mut u8);
    k_src = k_align_src;
    if ((t_buf) > ((0 as u32))) {
        memcpy(((k_src) as *mut core::ffi::c_void), (((((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((t_buf) as u64));
        { let __old = k_src; let __nv = __old.wrapping_offset((t_buf) as isize); k_src = __nv; __nv };
    }
    user_src = ((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).vaddr;
    if ((!(user_src).is_null()) && ((copy_from_user(((k_src) as *mut core::ffi::c_void), ((((user_src) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).len) as u64))) != 0)) {
        memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
        kfree(((k_buf_src) as *const core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    { let __old = k_src; let __nv = __old.wrapping_offset((((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).len) as isize); k_src = __nv; __nv };
    {
        i = (1 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).entries)) as *const u32)))) { break '__kf_loop_2; }
            user_src = ((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
            if ((!(user_src).is_null()) && ((copy_from_user(((k_src) as *mut core::ffi::c_void), ((((user_src) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as u64))) != 0)) {
                memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
                kfree(((k_buf_src) as *const core::ffi::c_void));
                return ((14 as i32)).wrapping_neg();
            }
            { let __old = k_src; let __nv = __old.wrapping_offset((((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as isize); k_src = __nv; __nv };
        }
    }
    sha_pad_len = ((((((total).wrapping_add((63 as u32)))) & ((!((63 as u32)))))).wrapping_sub(total));
    trailing_buf_len = (((((64 as i32)) as u32)).wrapping_sub(sha_pad_len));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *mut *mut scatterlist, sg_src);
    sg_init_one(core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *const *mut scatterlist), ((k_align_src) as *const core::ffi::c_void), ((total).wrapping_sub(trailing_buf_len)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).nbytes)) as *mut u32, ((total).wrapping_sub(trailing_buf_len)));
    if ((trailing_buf_len) > ((0 as u32))) {
        memset((((((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
        memcpy((((((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((k_src).wrapping_offset(((trailing_buf_len) as isize).wrapping_neg())) as *const core::ffi::c_void), ((trailing_buf_len) as u64));
    }
    ((*(handle)).sha_ctxt).trailing_buf_len = trailing_buf_len;
    err = submit_req(qcedev_areq, handle);
    ((*(handle)).sha_ctxt).last_blk = (0 as u8);
    ((*(handle)).sha_ctxt).first_blk = (0 as u8);
    memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
    kfree(((k_buf_src) as *const core::ffi::c_void));
    return err;
}

// source line 1068
unsafe extern "C" fn qcedev_sha_update(mut qcedev_areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle, mut sg_src: *mut scatterlist) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    let mut num_entries: i32 = (0 as i32);
    let mut total: u32 = (0 as u32);
    if (!(((*(handle)).sha_ctxt).init_done)) {
        { {
}
_printk(((b"\x013%s Init was not called\n\0".as_ptr()) as *const u8), ((b"qcedev_sha_update\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data_len)) as *const u32)) > ((((65280 as i32)) as u32))) {
        let mut saved_req: *mut qcedev_sha_op_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_sha_op_req);
        let mut req: qcedev_sha_op_req = core::mem::zeroed::<qcedev_sha_op_req>();
        let mut sreq: *mut qcedev_sha_op_req = ((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req);
        let mut req_size: u32 = (0 as u32);
        req_size = (((320u64)) as u32);
        saved_req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((req_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((req_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qcedev_sha_op_req);
        if ((saved_req) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_sha_op_req))) {
            { {
}
_printk(((b"\x013%s:Can't Allocate mem:saved_req 0x%lx\n\0".as_ptr()) as *const u8), ((b"qcedev_sha_update\0".as_ptr()) as *const u8), ((saved_req) as u64)) };
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((((((&raw mut (req))) as *mut qcedev_sha_op_req)) as *mut core::ffi::c_void), ((sreq) as *const core::ffi::c_void), (320u64));
        memcpy(((saved_req) as *mut core::ffi::c_void), ((sreq) as *const core::ffi::c_void), (320u64));
        i = (0 as i32);
        '__kf_loop_1: while ((((((i) as u32)) < ((req).entries))) && (((err) == ((0 as i32))))) {
            if ((((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) > ((((65280 as i32)) as u32))) {
                ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).len = (((65280 as i32)) as u32);
                if ((i) > ((0 as i32))) {
                    ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).vaddr = ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
                }
                (*(sreq)).data_len = (((65280 as i32)) as u32);
                (*(sreq)).entries = (((1 as i32)) as u32);
                err = qcedev_sha_update_max_xfer(qcedev_areq, handle, sg_src);
                ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((((*((((&raw mut (req).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len).wrapping_sub((((65280 as i32)) as u32)));
                ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = (((*((((&raw mut (req).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr).wrapping_offset(((65280 as i32)) as isize);
                ((*((((&raw mut (req).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
                ((*((((&raw mut (req).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len;
            } else {
                total = (0 as u32);
                {
                    j = i;
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((req).entries))) { break '__kf_loop_2; }
                        { let __old = num_entries; let __nv = (__old).wrapping_add(1); num_entries = __nv; __old };
                        if ((((total).wrapping_add(((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((j) as isize))).len))) >= ((((65280 as i32)) as u32))) {
                            ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((j) as isize))).len = (((((65280 as i32)) as u32)).wrapping_sub(total));
                            total = (((65280 as i32)) as u32);
                            break '__kf_loop_2;
                        }
                        { let __old = total; let __nv = __old.wrapping_add(((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((j) as isize))).len); total = __nv; __nv };
                    }
                }
                (*(sreq)).data_len = total;
                if ((i) > ((0 as i32))) {
                    {
                        k = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < (num_entries))) { break '__kf_loop_3; }
                            ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((k) as isize))).len = ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((((i).wrapping_add(k))) as isize))).len;
                            ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((k) as isize))).vaddr = ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((((i).wrapping_add(k))) as isize))).vaddr;
                        }
                    }
                }
                (*(sreq)).entries = ((num_entries) as u32);
                i = j;
                err = qcedev_sha_update_max_xfer(qcedev_areq, handle, sg_src);
                num_entries = (0 as i32);
                ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = (((*((((&raw mut (req).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr).wrapping_offset((((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as isize);
                ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((((*((((&raw mut (req).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len).wrapping_sub(((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len));
                ((*((((&raw mut (req).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
                ((*((((&raw mut (req).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len;
                if ((((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) == ((0 as u32))) {
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(saved_req)).entries))) { break '__kf_loop_4; }
                ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((*((((&raw mut (*(saved_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len;
                ((*((((&raw mut (*(sreq)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = ((*((((&raw mut (*(saved_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
            }
        }
        (*(sreq)).entries = (*(saved_req)).entries;
        (*(sreq)).data_len = (*(saved_req)).data_len;
        memset(((saved_req) as *mut core::ffi::c_void), (0 as i32), ((req_size) as u64));
        kfree(((saved_req) as *const core::ffi::c_void));
    } else {
        err = qcedev_sha_update_max_xfer(qcedev_areq, handle, sg_src);
    }
    return err;
}

// source line 1181
unsafe extern "C" fn qcedev_sha_final(mut qcedev_areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut sg_src: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut total: u32 = 0 as u32;
    let mut k_buf_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: u32 = (0 as u32);
    let mut k_align_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(((*(handle)).sha_ctxt).init_done)) {
        { {
}
_printk(((b"\x013%s Init was not called\n\0".as_ptr()) as *const u8), ((b"qcedev_sha_final\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(handle)).sha_ctxt).last_blk = (((1 as i32)) as u8);
    total = ((*(handle)).sha_ctxt).trailing_buf_len;
    buf_size = ((total).wrapping_add((((128 as i32)) as u32)));
    k_buf_src = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((k_buf_src) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((12 as i32)).wrapping_neg();
    }
    k_align_src = ((((((((k_buf_src) as u64)).wrapping_add((63 as u64)))) & ((!((63 as u64)))))) as *mut u8);
    memcpy(((k_align_src) as *mut core::ffi::c_void), (((((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((total) as u64));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *mut *mut scatterlist, (((&raw mut (sg_src))) as *mut scatterlist));
    sg_init_one(core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *const *mut scatterlist), ((k_align_src) as *const core::ffi::c_void), total);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).nbytes)) as *mut u32, total);
    err = submit_req(qcedev_areq, handle);
    ((*(handle)).sha_ctxt).first_blk = (0 as u8);
    ((*(handle)).sha_ctxt).last_blk = (0 as u8);
    (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    ((*(handle)).sha_ctxt).trailing_buf_len = (0 as u32);
    ((*(handle)).sha_ctxt).init_done = ((0 as i32)) != 0;
    memset((((((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
    kfree(((k_buf_src) as *const core::ffi::c_void));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *mut *mut scatterlist, (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist));
    return err;
}

// source line 1230
unsafe extern "C" fn qcedev_hash_cmac(mut qcedev_areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle, mut sg_src: *mut scatterlist) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut total: u32 = 0 as u32;
    let mut user_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut k_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut k_buf_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: u32 = (0 as u32);
    total = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data_len)) as *const u32);
    if ((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authklen)) as *const u32)) != ((((16 as i32)) as u32)))) && (((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authklen)) as *const u32)) != ((((32 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013%s: unsupported key length\n\0".as_ptr()) as *const u8), ((b"qcedev_hash_cmac\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((((((&raw mut ((*(handle)).sha_ctxt).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authkey)) as *const *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authklen)) as *const u32)) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if ((total) > ((4294967167 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    buf_size = ((total).wrapping_add((((128 as i32)) as u32)));
    k_buf_src = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((k_buf_src) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((12 as i32)).wrapping_neg();
    }
    k_src = k_buf_src;
    user_src = ((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).vaddr;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).entries)) as *const u32)))) { break '__kf_loop_1; }
            user_src = ((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
            if ((!(user_src).is_null()) && ((copy_from_user(((k_src) as *mut core::ffi::c_void), ((((user_src) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as u64))) != 0)) {
                memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
                kfree(((k_buf_src) as *const core::ffi::c_void));
                return ((14 as i32)).wrapping_neg();
            }
            { let __old = k_src; let __nv = __old.wrapping_offset((((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as isize); k_src = __nv; __nv };
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *mut *mut scatterlist, sg_src);
    sg_init_one(core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *const *mut scatterlist), ((k_buf_src) as *const core::ffi::c_void), total);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).nbytes)) as *mut u32, total);
    ((*(handle)).sha_ctxt).diglen = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).diglen)) as *const u32);
    err = submit_req(qcedev_areq, handle);
    memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
    kfree(((k_buf_src) as *const core::ffi::c_void));
    return err;
}

// source line 1291
unsafe extern "C" fn qcedev_set_hmac_auth_key(mut areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle, mut sg_src: *mut scatterlist) -> i32 {
    let mut err: i32 = (0 as i32);
    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authklen)) as *const u32)) <= ((((64 as i32)) as u32))) {
        qcedev_sha_init(areq, handle);
        if (copy_from_user((((((((((&raw mut ((*(handle)).sha_ctxt).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authkey)) as *const *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authklen)) as *const u32)) as u64))) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
    } else {
        let mut authkey_areq: qcedev_async_req = core::mem::zeroed::<qcedev_async_req>();
        let mut authkey: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
        init_completion((((&raw mut (authkey_areq).complete)) as *mut completion));
        core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req((((&raw mut (authkey_areq))) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).entries)) as *mut u32, (((1 as i32)) as u32));
        ((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req((((&raw mut (authkey_areq))) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).vaddr = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authkey)) as *const *mut u8);
        ((*((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req((((&raw mut (authkey_areq))) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).len = core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authklen)) as *const u32);
        core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req((((&raw mut (authkey_areq))) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).data_len)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).authklen)) as *const u32));
        core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req((((&raw mut (authkey_areq))) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).diglen)) as *mut u32, (0 as u32));
        (authkey_areq).handle = handle;
        memset((((((((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req((((&raw mut (authkey_areq))) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
        if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((2 as i32)) as u32))) {
            core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req((((&raw mut (authkey_areq))) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *mut u32, (0 as u32));
        }
        if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((3 as i32)) as u32))) {
            core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req((((&raw mut (authkey_areq))) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *mut u32, (((1 as i32)) as u32));
        }
        (authkey_areq).op_type = (((1 as i32)) as u32);
        qcedev_sha_init((((&raw mut (authkey_areq))) as *mut qcedev_async_req), handle);
        err = qcedev_sha_update((((&raw mut (authkey_areq))) as *mut qcedev_async_req), handle, sg_src);
        if (!((err) != 0)) {
            err = qcedev_sha_final((((&raw mut (authkey_areq))) as *mut qcedev_async_req), handle);
        } else {
            return err;
        }
        memcpy((((((((((&raw mut (authkey))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(handle)).sha_ctxt).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*(handle)).sha_ctxt).diglen) as u64));
        qcedev_sha_init(areq, handle);
        memcpy((((((((((&raw mut ((*(handle)).sha_ctxt).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (authkey))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*(handle)).sha_ctxt).diglen) as u64));
    }
    return err;
}

// source line 1342
unsafe extern "C" fn qcedev_hmac_get_ohash(mut qcedev_areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut sg_src: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut k_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sha_block_size: u32 = (0 as u32);
    let mut sha_digest_size: u32 = (0 as u32);
    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((2 as i32)) as u32))) {
        sha_digest_size = (((20 as i32)) as u32);
        sha_block_size = (((64 as i32)) as u32);
    } else {
        if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((3 as i32)) as u32))) {
            sha_digest_size = (((32 as i32)) as u32);
            sha_block_size = (((64 as i32)) as u32);
        }
    }
    k_src = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((sha_block_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((sha_block_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((k_src) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((12 as i32)).wrapping_neg();
    }
    memcpy(((k_src) as *mut core::ffi::c_void), (((((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*(handle)).sha_ctxt).trailing_buf_len) as u64));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *mut *mut scatterlist, (((&raw mut (sg_src))) as *mut scatterlist));
    sg_init_one(core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *const *mut scatterlist), ((k_src) as *const core::ffi::c_void), sha_block_size);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).nbytes)) as *mut u32, sha_block_size);
    memset((((((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), ((sha_block_size) as u64));
    memcpy((((((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(handle)).sha_ctxt).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((sha_digest_size) as u64));
    ((*(handle)).sha_ctxt).trailing_buf_len = sha_digest_size;
    ((*(handle)).sha_ctxt).first_blk = (((1 as i32)) as u8);
    ((*(handle)).sha_ctxt).last_blk = (0 as u8);
    (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut ((*(handle)).sha_ctxt).auth_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((2 as i32)) as u32))) {
        memcpy((((((((((&raw mut ((*(handle)).sha_ctxt).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha1_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((20 as i32)) as u64));
        ((*(handle)).sha_ctxt).diglen = (((20 as i32)) as u32);
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((3 as i32)) as u32))) {
        memcpy((((((((((&raw mut ((*(handle)).sha_ctxt).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha256_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
        ((*(handle)).sha_ctxt).diglen = (((32 as i32)) as u32);
    }
    err = submit_req(qcedev_areq, handle);
    ((*(handle)).sha_ctxt).last_blk = (0 as u8);
    ((*(handle)).sha_ctxt).first_blk = (0 as u8);
    memset(((k_src) as *mut core::ffi::c_void), (0 as i32), ((sha_block_size) as u64));
    kfree(((k_src) as *const core::ffi::c_void));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_req)).sreq)) as *mut ahash_request)).src)) as *mut *mut scatterlist, (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist));
    return err;
}

// source line 1403
unsafe extern "C" fn qcedev_hmac_update_iokey(mut areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle, mut ikey: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut constant: u32 = 0 as u32;
    let mut sha_block_size: u32 = 0 as u32;
    if ikey {
        constant = (((54 as i32)) as u32);
    } else {
        constant = (((92 as i32)) as u32);
    }
    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((2 as i32)) as u32))) {
        sha_block_size = (((64 as i32)) as u32);
    } else {
        sha_block_size = (((64 as i32)) as u32);
    }
    memset((((((((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), ((sha_block_size) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (sha_block_size))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(handle)).sha_ctxt).trailing_buf)) as *mut u8)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut ((*(handle)).sha_ctxt).authkey)) as *mut u8)).wrapping_offset((i) as isize))) as u32)) ^ (constant))) as u8);
        }
    }
    ((*(handle)).sha_ctxt).trailing_buf_len = sha_block_size;
    return (0 as i32);
}

// source line 1429
unsafe extern "C" fn qcedev_hmac_init(mut areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle, mut sg_src: *mut scatterlist) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut podev: *mut qcedev_control = (*(handle)).cntl;
    err = qcedev_set_hmac_auth_key(areq, handle, sg_src);
    if (err) != 0 {
        return err;
    }
    if (!(((*(podev)).ce_support).sha_hmac)) {
        qcedev_hmac_update_iokey(areq, handle, ((1 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 1444
unsafe extern "C" fn qcedev_hmac_final(mut areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut podev: *mut qcedev_control = (*(handle)).cntl;
    err = qcedev_sha_final(areq, handle);
    if ((*(podev)).ce_support).sha_hmac {
        return err;
    }
    qcedev_hmac_update_iokey(areq, handle, ((0 as i32)) != 0);
    err = qcedev_hmac_get_ohash(areq, handle);
    if (err) != 0 {
        return err;
    }
    err = qcedev_sha_final(areq, handle);
    return err;
}

// source line 1463
unsafe extern "C" fn qcedev_hash_init(mut areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle, mut sg_src: *mut scatterlist) -> i32 {
    if ((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((0 as u32)))) || (((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((1 as i32)) as u32))))) {
        return qcedev_sha_init(areq, handle);
    } else {
        return qcedev_hmac_init(areq, handle, sg_src);
    }
    0 as i32
}

// source line 1474
unsafe extern "C" fn qcedev_hash_update(mut qcedev_areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle, mut sg_src: *mut scatterlist) -> i32 {
    return qcedev_sha_update(qcedev_areq, handle, sg_src);
}

// source line 1481
unsafe extern "C" fn qcedev_hash_final(mut areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle) -> i32 {
    if ((((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((0 as u32)))) || (((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((1 as i32)) as u32))))) {
        return qcedev_sha_final(areq, handle);
    } else {
        return qcedev_hmac_final(areq, handle);
    }
    0 as i32
}

// source line 1491
unsafe extern "C" fn qcedev_vbuf_ablk_cipher_max_xfer(mut areq: *mut qcedev_async_req, mut di: *mut i32, mut handle: *mut qcedev_handle, mut k_align_src: *mut u8) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dst_i: i32 = 0 as i32;
    let mut sg_src: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut byteoffset: u32 = 0 as u32;
    let mut user_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut k_align_dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut creq: *mut qcedev_cipher_op_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_cipher_op_req);
    '__lbl_exit: {
        err = (0 as i32);
        i = (0 as i32);
        dst_i = (*(di));
        byteoffset = (0 as u32);
        user_src = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        k_align_dst = k_align_src;
        creq = (((&raw mut (*(areq)).cipher_op_req)) as *mut qcedev_cipher_op_req);
        if ((((*(areq)).cipher_op_req).mode) == ((((2 as i32)) as u32))) {
            byteoffset = ((*(areq)).cipher_op_req).byteoffset;
        }
        user_src = ((*((((&raw mut (((*(areq)).cipher_op_req).vbuf).src)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).vaddr;
        if ((!(user_src).is_null()) && ((copy_from_user((((k_align_src).wrapping_offset((byteoffset) as isize)) as *mut core::ffi::c_void), ((((user_src) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((*((((&raw mut (((*(areq)).cipher_op_req).vbuf).src)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).len) as u64))) != 0)) {
            return ((14 as i32)).wrapping_neg();
        }
        { let __old = k_align_src; let __nv = __old.wrapping_offset((((byteoffset).wrapping_add(((*((((&raw mut (((*(areq)).cipher_op_req).vbuf).src)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).len))) as isize); k_align_src = __nv; __nv };
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(areq)).cipher_op_req).entries))) { break '__kf_loop_1; }
                user_src = ((*((((&raw mut (((*(areq)).cipher_op_req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
                if ((!(user_src).is_null()) && ((copy_from_user(((k_align_src) as *mut core::ffi::c_void), ((((user_src) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((*((((&raw mut (((*(areq)).cipher_op_req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as u64))) != 0)) {
                    return ((14 as i32)).wrapping_neg();
                }
                { let __old = k_align_src; let __nv = __old.wrapping_offset((((*((((&raw mut (((*(areq)).cipher_op_req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as isize); k_align_src = __nv; __nv };
            }
        }
        k_align_src = k_align_dst;
        { let __lp = ((&raw mut ((*(areq)).cipher_op_req).data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(byteoffset); *__lp = __nv; __nv };
        (((*(areq)).cipher_req).creq).src = (((&raw mut (sg_src))) as *mut scatterlist);
        (((*(areq)).cipher_req).creq).dst = (((&raw mut (sg_src))) as *mut scatterlist);
        sg_init_one((((*(areq)).cipher_req).creq).src, ((k_align_dst) as *const core::ffi::c_void), ((*(areq)).cipher_op_req).data_len);
        (((*(areq)).cipher_req).creq).cryptlen = ((*(areq)).cipher_op_req).data_len;
        (((*(areq)).cipher_req).creq).iv = (((&raw mut ((*(areq)).cipher_op_req).iv)) as *mut u8);
        ((*(areq)).cipher_op_req).entries = (((1 as i32)) as u32);
        err = submit_req(areq, handle);
        { let __lp = ((&raw mut (*(creq)).data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(byteoffset); *__lp = __nv; __nv };
        '__kf_loop_2: while (((*(creq)).data_len) > ((0 as u32))) {
            if ((((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((dst_i) as isize))).len) <= ((*(creq)).data_len)) {
                if ((((err) == ((0 as i32)))) && ((copy_to_user(((((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((dst_i) as isize))).vaddr) as *mut core::ffi::c_void), (((k_align_dst).wrapping_offset((byteoffset) as isize)) as *const core::ffi::c_void), ((((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((dst_i) as isize))).len) as u64))) != 0)) {
                    err = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                { let __old = k_align_dst; let __nv = __old.wrapping_offset((((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((dst_i) as isize))).len) as isize); k_align_dst = __nv; __nv };
                { let __lp = ((&raw mut (*(creq)).data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((dst_i) as isize))).len); *__lp = __nv; __nv };
                { let __old = dst_i; let __nv = (__old).wrapping_add(1); dst_i = __nv; __old };
            } else {
                if ((((err) == ((0 as i32)))) && ((copy_to_user(((((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((dst_i) as isize))).vaddr) as *mut core::ffi::c_void), (((k_align_dst).wrapping_offset((byteoffset) as isize)) as *const core::ffi::c_void), (((*(creq)).data_len) as u64))) != 0)) {
                    err = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                { let __old = k_align_dst; let __nv = __old.wrapping_offset(((*(creq)).data_len) as isize); k_align_dst = __nv; __nv };
                { let __lp = ((&raw mut ((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((dst_i) as isize))).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(creq)).data_len); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((dst_i) as isize))).vaddr)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((*(creq)).data_len) as isize); *__lp = __nv; __nv };
                (*(creq)).data_len = (0 as u32);
            }
        }
        (*(di)) = dst_i;
    } // label: exit
    (((*(areq)).cipher_req).creq).src = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    (((*(areq)).cipher_req).creq).dst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    return err;
    0 as i32
}

// source line 1582
unsafe extern "C" fn qcedev_vbuf_ablk_cipher(mut areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle) -> i32 {
    let mut err: i32 = (0 as i32);
    let mut di: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    let mut byteoffset: u32 = (0 as u32);
    let mut num_entries: i32 = (0 as i32);
    let mut total: u32 = (0 as u32);
    let mut len: u32 = 0 as u32;
    let mut k_buf_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: u32 = (0 as u32);
    let mut k_align_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut max_data_xfer: u32 = 0 as u32;
    let mut saved_req: *mut qcedev_cipher_op_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_cipher_op_req);
    let mut req_size: u32 = (0 as u32);
    let mut creq: *mut qcedev_cipher_op_req = (((&raw mut (*(areq)).cipher_op_req)) as *mut qcedev_cipher_op_req);
    total = (0 as u32);
    if ((((*(areq)).cipher_op_req).mode) == ((((2 as i32)) as u32))) {
        byteoffset = ((*(areq)).cipher_op_req).byteoffset;
    }
    buf_size = (((65408 as i32)) as u32);
    k_buf_src = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((k_buf_src) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((12 as i32)).wrapping_neg();
    }
    k_align_src = ((((((((k_buf_src) as u64)).wrapping_add((63 as u64)))) & ((!((63 as u64)))))) as *mut u8);
    max_data_xfer = (((((65280 as i32)) as u32)).wrapping_sub(byteoffset));
    req_size = (((672u64)) as u32);
    saved_req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((creq) as *const core::ffi::c_void), ((req_size) as u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((creq) as *const core::ffi::c_void), ((req_size) as u64), (3264 as u32));
}
_res } }) as *mut qcedev_cipher_op_req);
    if ((saved_req) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_cipher_op_req))) {
        memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
        kfree(((k_buf_src) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    if ((((*(areq)).cipher_op_req).data_len) > (max_data_xfer)) {
        let mut req: qcedev_cipher_op_req = core::mem::zeroed::<qcedev_cipher_op_req>();
        memcpy((((((&raw mut (req))) as *mut qcedev_cipher_op_req)) as *mut core::ffi::c_void), ((creq) as *const core::ffi::c_void), (672u64));
        i = (0 as i32);
        '__kf_loop_1: while ((((((i) as u32)) < ((req).entries))) && (((err) == ((0 as i32))))) {
            if ((((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) > (max_data_xfer)) {
                ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).len = max_data_xfer;
                if ((i) > ((0 as i32))) {
                    ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset(((0 as i32)) as isize))).vaddr = ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
                }
                (*(creq)).data_len = max_data_xfer;
                (*(creq)).entries = (((1 as i32)) as u32);
                err = qcedev_vbuf_ablk_cipher_max_xfer(areq, (((&raw mut (di))) as *mut i32), handle, k_align_src);
                if ((err) < ((0 as i32))) {
                    memset(((saved_req) as *mut core::ffi::c_void), (0 as i32), ((req_size) as u64));
                    memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
                    kfree(((k_buf_src) as *const core::ffi::c_void));
                    kfree(((saved_req) as *const core::ffi::c_void));
                    return err;
                }
                ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((((*((((&raw mut ((req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len).wrapping_sub(max_data_xfer));
                ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = (((*((((&raw mut ((req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr).wrapping_offset((max_data_xfer) as isize);
                ((*((((&raw mut ((req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
                ((*((((&raw mut ((req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len;
            } else {
                total = ((*(areq)).cipher_op_req).byteoffset;
                {
                    j = i;
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((req).entries))) { break '__kf_loop_2; }
                        { let __old = num_entries; let __nv = (__old).wrapping_add(1); num_entries = __nv; __old };
                        if ((((total).wrapping_add(((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((j) as isize))).len))) >= (max_data_xfer)) {
                            ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((j) as isize))).len = ((max_data_xfer).wrapping_sub(total));
                            total = max_data_xfer;
                            break '__kf_loop_2;
                        }
                        { let __old = total; let __nv = __old.wrapping_add(((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((j) as isize))).len); total = __nv; __nv };
                    }
                }
                (*(creq)).data_len = total;
                if ((i) > ((0 as i32))) {
                    {
                        k = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < (num_entries))) { break '__kf_loop_3; }
                            ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((k) as isize))).len = ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((((i).wrapping_add(k))) as isize))).len;
                            ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((k) as isize))).vaddr = ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((((i).wrapping_add(k))) as isize))).vaddr;
                        }
                    }
                }
                (*(creq)).entries = ((num_entries) as u32);
                i = j;
                err = qcedev_vbuf_ablk_cipher_max_xfer(areq, (((&raw mut (di))) as *mut i32), handle, k_align_src);
                if ((err) < ((0 as i32))) {
                    memset(((saved_req) as *mut core::ffi::c_void), (0 as i32), ((req_size) as u64));
                    memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
                    kfree(((k_buf_src) as *const core::ffi::c_void));
                    kfree(((saved_req) as *const core::ffi::c_void));
                    return err;
                }
                num_entries = (0 as i32);
                ((*(areq)).cipher_op_req).byteoffset = (0 as u32);
                ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = (((*((((&raw mut ((req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr).wrapping_offset((((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as isize);
                ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((((*((((&raw mut ((req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len).wrapping_sub(((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len));
                ((*((((&raw mut ((req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
                ((*((((&raw mut ((req).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len;
                if ((((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) == ((0 as u32))) {
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                }
            }
            ((*(areq)).cipher_op_req).byteoffset = (0 as u32);
            max_data_xfer = (((65280 as i32)) as u32);
            byteoffset = (0 as u32);
        }
    } else {
        err = qcedev_vbuf_ablk_cipher_max_xfer(areq, (((&raw mut (di))) as *mut i32), handle, k_align_src);
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(saved_req)).entries))) { break '__kf_loop_4; }
            ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((*((((&raw mut ((*(saved_req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len;
            ((*((((&raw mut ((*(creq)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = ((*((((&raw mut ((*(saved_req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
        }
    }
    {
        { { let __v: u32 = (0 as u32); len = __v; __v }; { let __v: i32 = (0 as i32); i = __v; __v } };
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((len) < ((*(saved_req)).data_len))) { break '__kf_loop_5; }
            ((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len = ((*((((&raw mut ((*(saved_req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len;
            ((*((((&raw mut ((*(creq)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr = ((*((((&raw mut ((*(saved_req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
            { let __old = len; let __nv = __old.wrapping_add(((*((((&raw mut ((*(saved_req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len); len = __nv; __nv };
        }
    }
    (*(creq)).entries = (*(saved_req)).entries;
    (*(creq)).data_len = (*(saved_req)).data_len;
    (*(creq)).byteoffset = (*(saved_req)).byteoffset;
    memset(((saved_req) as *mut core::ffi::c_void), (0 as i32), ((req_size) as u64));
    memset(((k_buf_src) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
    kfree(((saved_req) as *const core::ffi::c_void));
    kfree(((k_buf_src) as *const core::ffi::c_void));
    return err;
}

// source line 1743
unsafe extern "C" fn qcedev_smmu_ablk_offload_cipher(mut areq: *mut qcedev_async_req, mut handle: *mut qcedev_handle) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut err: i32 = 0 as i32;
    let mut byteoffset: u64 = 0 as u64;
    let mut transfer_data_len: u64 = 0 as u64;
    let mut pending_data_len: u64 = 0 as u64;
    let mut max_data_xfer: u64 = 0 as u64;
    let mut user_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut user_dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sg_src: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut sg_dst: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut __UNIQUE_ID_x__705: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__706: u64 = 0 as u64;
    '__lbl_exit: {
        i = (0 as i32);
        err = (0 as i32);
        byteoffset = (0 as u64);
        transfer_data_len = (0 as u64);
        pending_data_len = (0 as u64);
        max_data_xfer = (((((4194304 as i32)) as u64)).wrapping_sub(byteoffset));
        user_src = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        user_dst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).mode)) as *const u32)) == ((((2 as i32)) as u32))) {
            byteoffset = ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).byteoffset)) as *const u32)) as u64);
        }
        (((*(areq)).cipher_req).creq).src = (((&raw mut (sg_src))) as *mut scatterlist);
        (((*(areq)).cipher_req).creq).dst = (((&raw mut (sg_dst))) as *mut scatterlist);
        sg_init_table((((&raw mut (sg_src))) as *mut scatterlist), (((1 as i32)) as u32));
        sg_init_table((((&raw mut (sg_dst))) as *mut scatterlist), (((1 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).entries)) as *const u32)))) { break '__kf_loop_1; }
                transfer_data_len = (0 as u64);
                pending_data_len = ((((*((((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).vbuf)) as *mut qcedev_vbuf_info)).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) as u64);
                user_src = ((*((((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).vbuf)) as *mut qcedev_vbuf_info)).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
                { let __old = user_src; let __nv = __old.wrapping_offset((byteoffset) as isize); user_src = __nv; __nv };
                user_dst = ((*((((&raw mut (*(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).vbuf)) as *mut qcedev_vbuf_info)).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr;
                { let __old = user_dst; let __nv = __old.wrapping_offset((byteoffset) as isize); user_dst = __nv; __nv };
                (((*(areq)).cipher_req).creq).iv = (((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).iv)) as *mut u8);
                '__kf_loop_2: while (pending_data_len) != 0 {
                    transfer_data_len = { let mut __UNIQUE_ID_x__705: u64 = max_data_xfer;
let mut __UNIQUE_ID_y__706: u64 = pending_data_len;
{
    {
    }
}
(if ((__UNIQUE_ID_x__705) < (__UNIQUE_ID_y__706)) { __UNIQUE_ID_x__705 } else { __UNIQUE_ID_y__706 }) };
                    (sg_src).dma_address = ((user_src) as u64);
                    (sg_dst).dma_address = ((user_dst) as u64);
                    (((*(areq)).cipher_req).creq).cryptlen = ((transfer_data_len) as u32);
                    (sg_src).length = ((transfer_data_len) as u32);
                    (sg_dst).length = ((transfer_data_len) as u32);
                    err = submit_req(areq, handle);
                    if (err) != 0 {
                        { {
}
_printk(((b"\x013%s: Error processing req, err = %d\n\0".as_ptr()) as *const u8), ((b"qcedev_smmu_ablk_offload_cipher\0".as_ptr()) as *const u8), err) };
                        break '__lbl_exit;
                    }
                    { let __old = pending_data_len; let __nv = __old.wrapping_sub(transfer_data_len); pending_data_len = __nv; __nv };
                    { let __old = user_src; let __nv = __old.wrapping_offset((transfer_data_len) as isize); user_src = __nv; __nv };
                    { let __old = user_dst; let __nv = __old.wrapping_offset((transfer_data_len) as isize); user_dst = __nv; __nv };
                }
            }
        }
    } // label: exit
    (((*(areq)).cipher_req).creq).src = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    (((*(areq)).cipher_req).creq).dst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    return err;
    0 as i32
}

// source line 1811
unsafe extern "C" fn qcedev_check_cipher_key(mut req: *mut qcedev_cipher_op_req, mut podev: *mut qcedev_control) -> i32 {
    let mut i: i32 = 0 as i32;
    '__lbl_error: {
        if (((*(req)).encklen) == ((0 as u32))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
                    if ((*((((&raw mut (*(req)).enckey)) as *mut u8)).wrapping_offset((i) as isize))) != 0 {
                        { {
}
_printk(((b"\x013%s: Invalid key: non-zero key input\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_key\0".as_ptr()) as *const u8)) };
                        break '__lbl_error;
                    }
                }
            }
            if (((((*(req)).op) != ((((3 as i32)) as u32)))) && ((((*(req)).op) != ((((2 as i32)) as u32))))) {
                if (!((((*(podev)).platform_support).hw_key_support) != 0)) {
                    { {
}
_printk(((b"\x013%s: Invalid op %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_key\0".as_ptr()) as *const u8), (*(req)).op) };
                    break '__lbl_error;
                }
            }
        } else {
            if (((*(req)).encklen) == ((((24 as i32)) as u32))) {
                if (!(((*(podev)).ce_support).aes_key_192)) {
                    { {
}
_printk(((b"\x013%s: AES-192 not supported\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_key\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
            } else {
                if (((*(req)).mode) == ((((3 as i32)) as u32))) {
                    if (((((*(req)).encklen) != ((((32 as i32)) as u32)))) && ((((*(req)).encklen) != ((((64 as i32)) as u32))))) {
                        { {
}
_printk(((b"\x013%s: unsupported key size: %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_key\0".as_ptr()) as *const u8), (*(req)).encklen) };
                        break '__lbl_error;
                    }
                } else {
                    if (((((*(req)).encklen) != ((((16 as i32)) as u32)))) && ((((*(req)).encklen) != ((((32 as i32)) as u32))))) {
                        { {
}
_printk(((b"\x013%s: unsupported key size %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_key\0".as_ptr()) as *const u8), (*(req)).encklen) };
                        break '__lbl_error;
                    }
                }
            }
        }
        return (0 as i32);
    } // label: error
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1866
unsafe extern "C" fn qcedev_check_cipher_params(mut req: *mut qcedev_cipher_op_req, mut podev: *mut qcedev_control) -> i32 {
    let mut total: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    '__lbl_error: {
        total = (0 as u32);
        if ((*(req)).use_pmem) != 0 {
            { {
}
_printk(((b"\x013%s: Use of PMEM is not supported\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if (((((((*(req)).entries) == ((0 as u32)))) || ((((*(req)).data_len) == ((0 as u32)))))) || ((((*(req)).entries) > ((((16 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013%s: Invalid cipher length/entries\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if (((((*(req)).alg) >= ((((3 as i32)) as u32)))) || ((((*(req)).mode) >= ((((7 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013%s: Invalid algorithm %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8), (*(req)).alg) };
            break '__lbl_error;
        }
        if (((((*(req)).mode) == ((((3 as i32)) as u32)))) && ((!(((*(podev)).ce_support).aes_xts)))) {
            { {
}
_printk(((b"\x013%s: XTS algorithm is not supported\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if (((*(req)).alg) == ((((2 as i32)) as u32))) {
            if (qcedev_check_cipher_key(req, podev)) != 0 {
                break '__lbl_error;
            }
        }
        if ((*(req)).byteoffset) != 0 {
            if (((*(req)).mode) != ((((2 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: Operation on byte offset not supported\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
                break '__lbl_error;
            }
            if (((*(req)).byteoffset) >= ((((16 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: Invalid byte offset\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
                break '__lbl_error;
            }
            total = (*(req)).byteoffset;
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(req)).entries))) { break '__kf_loop_1; }
                    if ((total) > ((((!((0 as u32)))).wrapping_sub(((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len)))) {
                        { {
}
_printk(((b"\x013%s:Integer overflow on total src len\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
                        break '__lbl_error;
                    }
                    { let __old = total; let __nv = __old.wrapping_add(((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len); total = __nv; __nv };
                }
            }
        }
        if (((*(req)).data_len) < ((*(req)).byteoffset)) {
            { {
}
_printk(((b"\x013%s: req data length %u is less than byteoffset %u\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8), (*(req)).data_len, (*(req)).byteoffset) };
            break '__lbl_error;
        }
        if (((*(req)).ivlen) > ((((32 as i32)) as u32))) {
            { {
}
_printk(((b"\x013%s: ivlen is not correct: %u\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8), (*(req)).ivlen) };
            break '__lbl_error;
        }
        if (((*(req)).encklen) > ((((64 as i32)) as u32))) {
            { {
}
_printk(((b"\x013%s: Klen is not correct: %u\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8), (*(req)).encklen) };
            break '__lbl_error;
        }
        if (((*(req)).ivlen) > ((0 as u32))) {
            if (((((*(req)).mode) == ((((1 as i32)) as u32)))) || ((((*(req)).mode) == ((((6 as i32)) as u32))))) {
                { {
}
_printk(((b"\x013%s: Expecting a zero length IV\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
                break '__lbl_error;
            }
        } else {
            if (((((*(req)).mode) != ((((1 as i32)) as u32)))) && ((((*(req)).mode) != ((((6 as i32)) as u32))))) {
                { {
}
_printk(((b"\x013%s: Expecting a non-zero ength IV\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
                break '__lbl_error;
            }
        }
        {
            { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); total = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req)).entries))) { break '__kf_loop_2; }
                if (((!(!(((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr).is_null()))) && ((((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len) != 0)) {
                    { {
}
_printk(((b"\x013%s: NULL req dst vbuf[%d] with length %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8), i, ((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len) };
                    break '__lbl_error;
                }
                if ((((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len) >= ((((!((0 as u32)))).wrapping_sub(total)))) {
                    { {
}
_printk(((b"\x013%s: Integer overflow on total req dst vbuf length\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
                { let __old = total; let __nv = __old.wrapping_add(((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len); total = __nv; __nv };
            }
        }
        if ((total) != ((*(req)).data_len)) {
            { {
}
_printk(((b"\x013%s: Total (i=%d) dst(%d) buf size != data_len (%d)\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8), i, total, (*(req)).data_len) };
            break '__lbl_error;
        }
        {
            { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); total = __v; __v } };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req)).entries))) { break '__kf_loop_3; }
                if (((!(!(((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr).is_null()))) && ((((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) != 0)) {
                    { {
}
_printk(((b"\x013%s: NULL req src vbuf[%d] with length %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8), i, ((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) };
                    break '__lbl_error;
                }
                if ((((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) > ((((!((0 as u32)))).wrapping_sub(total)))) {
                    { {
}
_printk(((b"\x013%s: Integer overflow on total req src vbuf length\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
                { let __old = total; let __nv = __old.wrapping_add(((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len); total = __nv; __nv };
            }
        }
        if ((total) != ((*(req)).data_len)) {
            { {
}
_printk(((b"\x013%s: Total src(%d) buf size != data_len (%d)\n\0".as_ptr()) as *const u8), ((b"qcedev_check_cipher_params\0".as_ptr()) as *const u8), total, (*(req)).data_len) };
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1995
unsafe extern "C" fn qcedev_check_sha_params(mut req: *mut qcedev_sha_op_req, mut podev: *mut qcedev_control) -> i32 {
    let mut total: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    '__lbl_sha_error: {
        total = (0 as u32);
        if (((((*(req)).alg) == ((((4 as i32)) as u32)))) && ((!(((*(podev)).ce_support).cmac)))) {
            { {
}
_printk(((b"\x013%s: CMAC not supported\n\0".as_ptr()) as *const u8), ((b"qcedev_check_sha_params\0".as_ptr()) as *const u8)) };
            break '__lbl_sha_error;
        }
        if (((!(((*(req)).entries) != 0))) || ((((*(req)).entries) > ((((16 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013%s: Invalid num entries (%d)\n\0".as_ptr()) as *const u8), ((b"qcedev_check_sha_params\0".as_ptr()) as *const u8), (*(req)).entries) };
            break '__lbl_sha_error;
        }
        if (((*(req)).alg) >= ((((5 as i32)) as u32))) {
            { {
}
_printk(((b"\x013%s: Invalid algorithm (%d)\n\0".as_ptr()) as *const u8), ((b"qcedev_check_sha_params\0".as_ptr()) as *const u8), (*(req)).alg) };
            break '__lbl_sha_error;
        }
        if (((((*(req)).alg) == ((((2 as i32)) as u32)))) || ((((*(req)).alg) == ((((3 as i32)) as u32))))) {
            if (((*(req)).authkey) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                { {
}
_printk(((b"\x013%s: Invalid authkey pointer\n\0".as_ptr()) as *const u8), ((b"qcedev_check_sha_params\0".as_ptr()) as *const u8)) };
                break '__lbl_sha_error;
            }
            if (((*(req)).authklen) <= ((0 as u32))) {
                { {
}
_printk(((b"\x013%s: Invalid authkey length (%d)\n\0".as_ptr()) as *const u8), ((b"qcedev_check_sha_params\0".as_ptr()) as *const u8), (*(req)).authklen) };
                break '__lbl_sha_error;
            }
        }
        if (((*(req)).alg) == ((((4 as i32)) as u32))) {
            if (((((*(req)).authklen) != ((((16 as i32)) as u32)))) && ((((*(req)).authklen) != ((((32 as i32)) as u32))))) {
                { {
}
_printk(((b"\x013%s: unsupported key length\n\0".as_ptr()) as *const u8), ((b"qcedev_check_sha_params\0".as_ptr()) as *const u8)) };
                break '__lbl_sha_error;
            }
        }
        {
            { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); total = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req)).entries))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (*(req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len) > ((((!((0 as u32)))).wrapping_sub(total)))) {
                    { {
}
_printk(((b"\x013%s: Integer overflow on total req buf length\n\0".as_ptr()) as *const u8), ((b"qcedev_check_sha_params\0".as_ptr()) as *const u8)) };
                    break '__lbl_sha_error;
                }
                { let __old = total; let __nv = __old.wrapping_add(((*((((&raw mut (*(req)).data)) as *mut buf_info)).wrapping_offset((i) as isize))).len); total = __nv; __nv };
            }
        }
        if ((total) != ((*(req)).data_len)) {
            { {
}
_printk(((b"\x013%s: Total src(%d) buf size != data_len (%d)\n\0".as_ptr()) as *const u8), ((b"qcedev_check_sha_params\0".as_ptr()) as *const u8), total, (*(req)).data_len) };
            break '__lbl_sha_error;
        }
        return (0 as i32);
    } // label: sha_error
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2057
unsafe extern "C" fn qcedev_check_offload_cipher_key(mut req: *mut qcedev_offload_cipher_op_req, mut podev: *mut qcedev_control) -> i32 {
    '__lbl_error: {
        if (((*(req)).encklen) == ((0 as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(req)).encklen) != ((((16 as i32)) as u32)))) && ((((*(req)).encklen) != ((((32 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013%s: unsupported key size %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_key\0".as_ptr()) as *const u8), (*(req)).encklen) };
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2076
unsafe extern "C" fn qcedev_check_offload_cipher_params(mut req: *mut qcedev_offload_cipher_op_req, mut podev: *mut qcedev_control) -> i32 {
    let mut total: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_error: {
        total = (0 as u32);
        i = (0 as i32);
        if (((((((*(req)).entries) == ((0 as u32)))) || ((((*(req)).data_len) == ((0 as u32)))))) || ((((*(req)).entries) > ((((16 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013%s: Invalid cipher length/entries\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if (((((*(req)).alg) != ((((2 as i32)) as u32)))) || ((((*(req)).mode) > ((((2 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013%s: Invalid algorithm %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8), (*(req)).alg) };
            break '__lbl_error;
        }
        if (qcedev_check_offload_cipher_key(req, podev)) != 0 {
            break '__lbl_error;
        }
        if (((((*(req)).block_offset) as i32)) >= ((16 as i32))) {
            break '__lbl_error;
        }
        if ((*(req)).byteoffset) != 0 {
            if (((*(req)).mode) != ((((2 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: Operation on byte offset not supported\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8)) };
                break '__lbl_error;
            }
            if (((*(req)).byteoffset) >= ((((16 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: Invalid byte offset\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8)) };
                break '__lbl_error;
            }
            total = (*(req)).byteoffset;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(req)).entries))) { break '__kf_loop_1; }
                    if ((total) > ((((!((0 as u32)))).wrapping_sub(((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len)))) {
                        { {
}
_printk(((b"\x013%s:Int overflow on total src len\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8)) };
                        break '__lbl_error;
                    }
                    { let __old = total; let __nv = __old.wrapping_add(((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len); total = __nv; __nv };
                }
            }
        }
        if (((*(req)).data_len) < ((*(req)).byteoffset)) {
            { {
}
_printk(((b"\x013%s: req data length %u is less than byteoffset %u\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8), (*(req)).data_len, (*(req)).byteoffset) };
            break '__lbl_error;
        }
        if (((*(req)).ivlen) > ((((32 as i32)) as u32))) {
            { {
}
_printk(((b"\x013%s: ivlen is not correct: %u\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8), (*(req)).ivlen) };
            break '__lbl_error;
        }
        if (((*(req)).encklen) > ((((64 as i32)) as u32))) {
            { {
}
_printk(((b"\x013%s: Klen is not correct: %u\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8), (*(req)).encklen) };
            break '__lbl_error;
        }
        {
            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: u32 = (0 as u32); total = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).entries))) { break '__kf_loop_2; }
                if (((!(!(((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr).is_null()))) && ((((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len) != 0)) {
                    { {
}
_printk(((b"\x013%s: NULL req dst vbuf[%d] with length %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8), i, ((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len) };
                    break '__lbl_error;
                }
                if ((((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len) >= ((((!((0 as u32)))).wrapping_sub(total)))) {
                    { {
}
_printk(((b"\x013%s: Int overflow on total req dst vbuf len\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
                { let __old = total; let __nv = __old.wrapping_add(((*((((&raw mut ((*(req)).vbuf).dst)) as *mut buf_info)).wrapping_offset((i) as isize))).len); total = __nv; __nv };
            }
        }
        if ((total) != ((*(req)).data_len)) {
            { {
}
_printk(((b"\x013%s: Total (i=%d) dst(%d) buf size != data_len (%d)\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8), i, total, (*(req)).data_len) };
            break '__lbl_error;
        }
        {
            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: u32 = (0 as u32); total = __v; __v } };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).entries))) { break '__kf_loop_3; }
                if (((!(!(((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).vaddr).is_null()))) && ((((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) != 0)) {
                    { {
}
_printk(((b"\x013%s: NULL req src vbuf[%d] with length %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8), i, ((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) };
                    break '__lbl_error;
                }
                if ((((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len) > ((((!((0 as u32)))).wrapping_sub(total)))) {
                    { {
}
_printk(((b"\x013%s: Int overflow on total req src vbuf len\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
                { let __old = total; let __nv = __old.wrapping_add(((*((((&raw mut ((*(req)).vbuf).src)) as *mut buf_info)).wrapping_offset((i) as isize))).len); total = __nv; __nv };
            }
        }
        if ((total) != ((*(req)).data_len)) {
            { {
}
_printk(((b"\x013%s: Total src(%d) buf size != data_len (%d)\n\0".as_ptr()) as *const u8), ((b"qcedev_check_offload_cipher_params\0".as_ptr()) as *const u8), total, (*(req)).data_len) };
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut err: i32 = 0 as i32;
    let mut handle: *mut qcedev_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_handle);
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut qcedev_areq: *mut qcedev_async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
    let mut pstat: *mut qcedev_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_stat);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut sg_src: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut sg_src__1: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut sg_src__2: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut vaddr: u64 = 0 as u64;
    let mut map_buf: qcedev_map_buf_req = core::mem::zeroed::<qcedev_map_buf_req>();
    let mut i: i32 = 0 as i32;
    let mut unmap_buf: qcedev_unmap_buf_req = core::mem::zeroed::<qcedev_unmap_buf_req>();
    let mut i__3: i32 = 0 as i32;
    '__lbl_exit_free_qcedev_areq: {
        err = (0 as i32);
        qcedev_areq = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((936u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((936u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qcedev_async_req);
        if (!(!(qcedev_areq).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        handle = (((*(file)).private_data) as *mut qcedev_handle);
        podev = (*(handle)).cntl;
        (*(qcedev_areq)).handle = handle;
        if ((((podev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control)))) || ((((*(podev)).magic) != ((((1447249220 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013%s: invalid handle %pK\n\0".as_ptr()) as *const u8), ((b"qcedev_ioctl\0".as_ptr()) as *const u8), podev) };
            err = ((2 as i32)).wrapping_neg();
            break '__lbl_exit_free_qcedev_areq;
        }
        if ((((((cmd) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) != ((((135 as i32)) as u32))) {
            err = ((25 as i32)).wrapping_neg();
            break '__lbl_exit_free_qcedev_areq;
        }
        init_completion((((&raw mut (*(qcedev_areq)).complete)) as *mut completion));
        pstat = (((&raw mut (_qcedev_stat))) as *mut qcedev_stat);
        let __kf_sw_s_1: usize = match ((cmd) as i128) {
            3265300225 => 0,
            3265300226 => 1,
            3260581644 => 2,
            3242231555 => 3,
            3242231561 => 4,
            3242231556 => 5,
            3242231557 => 6,
            3242231558 => 7,
            3242755850 => 8,
            3225716491 => 9,
            _ => 10,
        };
        '__kf_sw_1: {
            if __kf_sw_s_1 <= 1 {
                {
                    err = ((copy_from_user((((((&raw mut (*(qcedev_areq)).cipher_op_req)) as *mut qcedev_cipher_op_req)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (672u64))) as i32);
                }
                if (err) != 0 {
                    err = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                (*(qcedev_areq)).op_type = (0 as u32);
                if (qcedev_check_cipher_params((((&raw mut (*(qcedev_areq)).cipher_op_req)) as *mut qcedev_cipher_op_req), podev)) != 0 {
                    err = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                err = qcedev_vbuf_ablk_cipher(qcedev_areq, handle);
                if (err) != 0 {
                    break '__lbl_exit_free_qcedev_areq;
                }
                {
                    err = ((copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (*(qcedev_areq)).cipher_op_req)) as *mut qcedev_cipher_op_req)) as *const core::ffi::c_void), (672u64))) as i32);
                }
                if (err) != 0 {
                    err = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 2 {
                {
                    err = ((copy_from_user(((((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (600u64))) as i32);
                }
                if (err) != 0 {
                    err = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                (*(qcedev_areq)).op_type = (((2 as i32)) as u32);
                if (qcedev_check_offload_cipher_params(((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req), podev)) != 0 {
                    err = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)).err)) as *mut u32, (0 as u32));
                err = qcedev_smmu_ablk_offload_cipher(qcedev_areq, handle);
                if (err) != 0 {
                    break '__lbl_exit_free_qcedev_areq;
                }
                {
                    err = ((copy_to_user(((arg) as *mut core::ffi::c_void), ((((qcedev_async_req::__fld_ptr_offload_cipher_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_offload_cipher_op_req)) as *const core::ffi::c_void), (600u64))) as i32);
                }
                if (err) != 0 {
                    err = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 3 {
                {
                    {
                        err = ((copy_from_user(((((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (320u64))) as i32);
                    }
                    if (err) != 0 {
                        err = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    mutex_lock((((&raw mut (hash_access_lock))) as *mut mutex));
                    if (qcedev_check_sha_params(((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req), podev)) != 0 {
                        mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                        err = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    (*(qcedev_areq)).op_type = (((1 as i32)) as u32);
                    err = qcedev_hash_init(qcedev_areq, handle, (((&raw mut (sg_src))) as *mut scatterlist));
                    if (err) != 0 {
                        mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                    {
                        err = ((copy_to_user(((arg) as *mut core::ffi::c_void), ((((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)) as *const core::ffi::c_void), (320u64))) as i32);
                    }
                    if (err) != 0 {
                        err = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    ((*(handle)).sha_ctxt).init_done = ((1 as i32)) != 0;
                }
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 4 {
                if (!(((*(podev)).ce_support).cmac)) {
                    err = ((25 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
            }
            if __kf_sw_s_1 <= 5 {
                {
                    {
                        err = ((copy_from_user(((((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (320u64))) as i32);
                    }
                    if (err) != 0 {
                        err = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    mutex_lock((((&raw mut (hash_access_lock))) as *mut mutex));
                    if (qcedev_check_sha_params(((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req), podev)) != 0 {
                        mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                        err = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    (*(qcedev_areq)).op_type = (((1 as i32)) as u32);
                    if ((core::ptr::read_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).alg)) as *const u32)) == ((((4 as i32)) as u32))) {
                        err = qcedev_hash_cmac(qcedev_areq, handle, (((&raw mut (sg_src__1))) as *mut scatterlist));
                        if (err) != 0 {
                            mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                            break '__lbl_exit_free_qcedev_areq;
                        }
                    } else {
                        if (!(((*(handle)).sha_ctxt).init_done)) {
                            { {
}
_printk(((b"\x013%s Init was not called\n\0".as_ptr()) as *const u8), ((b"qcedev_ioctl\0".as_ptr()) as *const u8)) };
                            mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                            err = ((22 as i32)).wrapping_neg();
                            break '__lbl_exit_free_qcedev_areq;
                        }
                        err = qcedev_hash_update(qcedev_areq, handle, (((&raw mut (sg_src__1))) as *mut scatterlist));
                        if (err) != 0 {
                            mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                            break '__lbl_exit_free_qcedev_areq;
                        }
                    }
                    if ((((*(handle)).sha_ctxt).diglen) > ((((32 as i32)) as u32))) {
                        { {
}
_printk(((b"\x013Invalid sha_ctxt.diglen %d\n\0".as_ptr()) as *const u8), ((*(handle)).sha_ctxt).diglen) };
                        mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                        err = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    memcpy((((((((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(handle)).sha_ctxt).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*(handle)).sha_ctxt).diglen) as u64));
                    mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                    {
                        err = ((copy_to_user(((arg) as *mut core::ffi::c_void), ((((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)) as *const core::ffi::c_void), (320u64))) as i32);
                    }
                    if (err) != 0 {
                        err = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                }
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 6 {
                if (!(((*(handle)).sha_ctxt).init_done)) {
                    { {
}
_printk(((b"\x013%s Init was not called\n\0".as_ptr()) as *const u8), ((b"qcedev_ioctl\0".as_ptr()) as *const u8)) };
                    err = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                {
                    err = ((copy_from_user(((((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (320u64))) as i32);
                }
                if (err) != 0 {
                    err = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                mutex_lock((((&raw mut (hash_access_lock))) as *mut mutex));
                if (qcedev_check_sha_params(((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req), podev)) != 0 {
                    mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                    err = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                (*(qcedev_areq)).op_type = (((1 as i32)) as u32);
                err = qcedev_hash_final(qcedev_areq, handle);
                if (err) != 0 {
                    mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                    break '__lbl_exit_free_qcedev_areq;
                }
                if ((((*(handle)).sha_ctxt).diglen) > ((((32 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013Invalid sha_ctxt.diglen %d\n\0".as_ptr()) as *const u8), ((*(handle)).sha_ctxt).diglen) };
                    mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                    err = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).diglen)) as *mut u32, ((*(handle)).sha_ctxt).diglen);
                memcpy((((((((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(handle)).sha_ctxt).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*(handle)).sha_ctxt).diglen) as u64));
                mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                {
                    err = ((copy_to_user(((arg) as *mut core::ffi::c_void), ((((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)) as *const core::ffi::c_void), (320u64))) as i32);
                }
                if (err) != 0 {
                    err = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit_free_qcedev_areq;
                }
                ((*(handle)).sha_ctxt).init_done = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 7 {
                {
                    {
                        err = ((copy_from_user(((((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (320u64))) as i32);
                    }
                    if (err) != 0 {
                        err = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    mutex_lock((((&raw mut (hash_access_lock))) as *mut mutex));
                    if (qcedev_check_sha_params(((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req), podev)) != 0 {
                        mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                        err = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    (*(qcedev_areq)).op_type = (((1 as i32)) as u32);
                    qcedev_hash_init(qcedev_areq, handle, (((&raw mut (sg_src__2))) as *mut scatterlist));
                    err = qcedev_hash_update(qcedev_areq, handle, (((&raw mut (sg_src__2))) as *mut scatterlist));
                    if (err) != 0 {
                        mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    err = qcedev_hash_final(qcedev_areq, handle);
                    if (err) != 0 {
                        mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    if ((((*(handle)).sha_ctxt).diglen) > ((((32 as i32)) as u32))) {
                        { {
}
_printk(((b"\x013Invalid sha_ctxt.diglen %d\n\0".as_ptr()) as *const u8), ((*(handle)).sha_ctxt).diglen) };
                        mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                        err = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    core::ptr::write_unaligned(((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).diglen)) as *mut u32, ((*(handle)).sha_ctxt).diglen);
                    memcpy((((((((((&raw mut (*((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(handle)).sha_ctxt).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*(handle)).sha_ctxt).diglen) as u64));
                    mutex_unlock((((&raw mut (hash_access_lock))) as *mut mutex));
                    {
                        err = ((copy_to_user(((arg) as *mut core::ffi::c_void), ((((qcedev_async_req::__fld_ptr_sha_op_req(((qcedev_areq) as *mut qcedev_async_req))) as *mut qcedev_sha_op_req)) as *const core::ffi::c_void), (320u64))) as i32);
                    }
                    if (err) != 0 {
                        err = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                }
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 8 {
                {
                    vaddr = (0 as u64);
                    map_buf = { let mut __init: qcedev_map_buf_req = core::mem::zeroed();
__init.fd[0] = (0 as i32);
__init };
                    i = (0 as i32);
                    {
                        err = ((copy_from_user((((((&raw mut (map_buf))) as *mut qcedev_map_buf_req)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (328u64))) as i32);
                    }
                    if (err) != 0 {
                        err = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    if (((((map_buf).num_fds) as u64)) > ((16 as u64))) {
                        { {
}
_printk(((b"\x013%s: err: num_fds = %d exceeds max value\n\0".as_ptr()) as *const u8), ((b"qcedev_ioctl\0".as_ptr()) as *const u8), (map_buf).num_fds) };
                        err = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((map_buf).num_fds))) { break '__kf_loop_2; }
                            err = qcedev_check_and_map_buffer(((handle) as *mut core::ffi::c_void), (*((((&raw mut (map_buf).fd)) as *mut i32)).wrapping_offset((i) as isize)), (*((((&raw mut (map_buf).fd_offset)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (map_buf).fd_size)) as *mut u32)).wrapping_offset((i) as isize)), (((&raw mut (vaddr))) as *mut u64));
                            if (err) != 0 {
                                { {
}
_printk(((b"\x013%s: err: failed to map fd(%d) - %d\n\0".as_ptr()) as *const u8), ((b"qcedev_ioctl\0".as_ptr()) as *const u8), (*((((&raw mut (map_buf).fd)) as *mut i32)).wrapping_offset((i) as isize)), err) };
                                break '__lbl_exit_free_qcedev_areq;
                            }
                            (*((((&raw mut (map_buf).buf_vaddr)) as *mut u64)).wrapping_offset((i) as isize)) = vaddr;
                            { {
}
_printk(((b"\x016%s: info: vaddr = %llx\n, fd = %d\0".as_ptr()) as *const u8), ((b"qcedev_ioctl\0".as_ptr()) as *const u8), vaddr, (*((((&raw mut (map_buf).fd)) as *mut i32)).wrapping_offset((i) as isize))) };
                        }
                    }
                    {
                        err = ((copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (map_buf))) as *mut qcedev_map_buf_req)) as *const core::ffi::c_void), (328u64))) as i32);
                    }
                    if (err) != 0 {
                        err = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    break '__kf_sw_1;
                }
            }
            if __kf_sw_s_1 <= 9 {
                {
                    unmap_buf = { let mut __init: qcedev_unmap_buf_req = core::mem::zeroed();
__init.fd[0] = (0 as i32);
__init };
                    i__3 = (0 as i32);
                    {
                        err = ((copy_from_user((((((&raw mut (unmap_buf))) as *mut qcedev_unmap_buf_req)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (68u64))) as i32);
                    }
                    if (err) != 0 {
                        err = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    if (((((unmap_buf).num_fds) as u64)) > ((16 as u64))) {
                        { {
}
_printk(((b"\x013%s: err: num_fds = %d exceeds max value\n\0".as_ptr()) as *const u8), ((b"qcedev_ioctl\0".as_ptr()) as *const u8), (unmap_buf).num_fds) };
                        err = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_free_qcedev_areq;
                    }
                    {
                        i__3 = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i__3; let __nv = (__old).wrapping_add(1); i__3 = __nv; __old }; }
                            if !(((((i__3) as u32)) < ((unmap_buf).num_fds))) { break '__kf_loop_3; }
                            err = qcedev_check_and_unmap_buffer(((handle) as *mut core::ffi::c_void), (*((((&raw mut (unmap_buf).fd)) as *mut i32)).wrapping_offset((i__3) as isize)));
                            if (err) != 0 {
                                { {
}
_printk(((b"\x013%s: err: failed to unmap fd(%d) - %d\n\0".as_ptr()) as *const u8), ((b"qcedev_ioctl\0".as_ptr()) as *const u8), (*((((&raw mut (unmap_buf).fd)) as *mut i32)).wrapping_offset((i__3) as isize)), err) };
                                break '__lbl_exit_free_qcedev_areq;
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
            }
            if __kf_sw_s_1 <= 10 {
                err = ((25 as i32)).wrapping_neg();
                break '__lbl_exit_free_qcedev_areq;
            }
        }
    } // label: exit_free_qcedev_areq
    kfree(((qcedev_areq) as *const core::ffi::c_void));
    return ((err) as i64);
    0 as i64
}

// source line 2556
unsafe extern "C" fn qcedev_probe_device(mut pdev: *mut platform_device) -> i32 {
    let mut handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut platform_support: *mut msm_ce_hw_support = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ce_hw_support);
    '__lbl_exit_unreg_chrdev_region: {
        '__lbl_exit_destroy_class: {
            '__lbl_exit_destroy_device: {
                '__lbl_exit_del_cdev: {
                    '__lbl_exit_unregister_bus_scale: {
                        '__lbl_exit_scale_busbandwidth: {
                            '__lbl_exit_qce_close: {
                                '__lbl_exit_mem_new_client: {
                                    handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                    rc = (0 as i32);
                                    podev = (((((((&raw mut (qce_dev))) as *mut qcedev_control)).wrapping_offset(((0 as i32)) as isize))) as *mut qcedev_control);
                                    rc = alloc_chrdev_region((((&raw mut (qcedev_device_no))) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"qce\0".as_ptr()) as *const u8));
                                    if ((rc) < ((0 as i32))) {
                                        { {
}
_printk(((b"\x013alloc_chrdev_region failed %d\n\0".as_ptr()) as *const u8), rc) };
                                        return rc;
                                    }
                                    driver_class = class_create(((b"qce\0".as_ptr()) as *const u8));
                                    if __kforge_is_err(((driver_class) as *const core::ffi::c_void)) {
                                        rc = ((12 as i32)).wrapping_neg();
                                        { {
}
_printk(((b"\x013class_create failed %d\n\0".as_ptr()) as *const u8), rc) };
                                        break '__lbl_exit_unreg_chrdev_region;
                                    }
                                    class_dev = device_create(((driver_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), qcedev_device_no, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"qce\0".as_ptr()) as *const u8));
                                    if __kforge_is_err(((class_dev) as *const core::ffi::c_void)) {
                                        { {
}
_printk(((b"\x013class_device_create failed %d\n\0".as_ptr()) as *const u8), rc) };
                                        rc = ((12 as i32)).wrapping_neg();
                                        break '__lbl_exit_destroy_class;
                                    }
                                    cdev_init((((&raw mut (*(podev)).cdev)) as *mut cdev), (((&raw const (qcedev_fops))) as *const file_operations));
                                    ((*(podev)).cdev).owner = (((&raw mut (__this_module))) as *mut module);
                                    rc = cdev_add((((&raw mut (*(podev)).cdev)) as *mut cdev), ((((qcedev_device_no) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32)), (((1 as i32)) as u32));
                                    if ((rc) < ((0 as i32))) {
                                        { {
}
_printk(((b"\x013cdev_add failed %d\n\0".as_ptr()) as *const u8), rc) };
                                        break '__lbl_exit_destroy_device;
                                    }
                                    (*(podev)).minor = (0 as i32);
                                    (*(podev)).high_bw_req_count = (0 as u32);
                                    INIT_LIST_HEAD((((&raw mut (*(podev)).ready_commands)) as *mut list_head));
                                    (*(podev)).active_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_async_req);
                                    INIT_LIST_HEAD((((&raw mut (*(podev)).context_banks)) as *mut list_head));
                                    {
                                        spinlock_check((((&raw mut (*(podev)).lock)) as *mut spinlock));
                                        (*((((&raw mut (*(podev)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                    }
                                    tasklet_init((((&raw mut (*(podev)).done_tasklet)) as *mut tasklet_struct), Some(req_done), ((podev) as u64));
                                    (*(podev)).icc_path = of_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"data_path\0".as_ptr()) as *const u8));
                                    if __kforge_is_err((((*(podev)).icc_path) as *const core::ffi::c_void)) {
                                        rc = ((__kforge_ptr_err((((*(podev)).icc_path) as *const core::ffi::c_void))) as i32);
                                        { {
}
_printk(((b"\x013%s Failed to get icc path with error %d\n\0".as_ptr()) as *const u8), ((b"qcedev_probe_device\0".as_ptr()) as *const u8), rc) };
                                        break '__lbl_exit_del_cdev;
                                    }
                                    if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,icc_avg_bw\0".as_ptr()) as *const u8), (((&raw mut (*(podev)).icc_avg_bw)) as *mut u32))) != 0 {
                                        { {
}
_printk(((b"\x014%s: No icc avg BW set, using default\n\0".as_ptr()) as *const u8), ((b"qcedev_probe_device\0".as_ptr()) as *const u8)) };
                                        (*(podev)).icc_avg_bw = (((384 as i32)) as u32);
                                    }
                                    if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,icc_peak_bw\0".as_ptr()) as *const u8), (((&raw mut (*(podev)).icc_peak_bw)) as *mut u32))) != 0 {
                                        { {
}
_printk(((b"\x014%s: No icc peak BW set, using default\n\0".as_ptr()) as *const u8), ((b"qcedev_probe_device\0".as_ptr()) as *const u8)) };
                                        (*(podev)).icc_peak_bw = (((384 as i32)) as u32);
                                    }
                                    rc = icc_set_bw((*(podev)).icc_path, (*(podev)).icc_avg_bw, (*(podev)).icc_peak_bw);
                                    if (rc) != 0 {
                                        { {
}
_printk(((b"\x013%s Unable to set high bandwidth\n\0".as_ptr()) as *const u8), ((b"qcedev_probe_device\0".as_ptr()) as *const u8)) };
                                        break '__lbl_exit_unregister_bus_scale;
                                    }
                                    handle = qce_open(pdev, (((&raw mut (rc))) as *mut i32));
                                    if ((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                                        rc = ((19 as i32)).wrapping_neg();
                                        break '__lbl_exit_scale_busbandwidth;
                                    }
                                    (*(podev)).qce = handle;
                                    rc = qce_set_irqs((*(podev)).qce, ((0 as i32)) != 0);
                                    if (rc) != 0 {
                                        { {
}
_printk(((b"\x013%s: could not disable bam irqs, ret = %d\0".as_ptr()) as *const u8), ((b"qcedev_probe_device\0".as_ptr()) as *const u8), rc) };
                                        break '__lbl_exit_scale_busbandwidth;
                                    }
                                    rc = icc_set_bw((*(podev)).icc_path, (0 as u32), (0 as u32));
                                    if (rc) != 0 {
                                        { {
}
_printk(((b"\x013%s Unable to set to low bandwidth\n\0".as_ptr()) as *const u8), ((b"qcedev_probe_device\0".as_ptr()) as *const u8)) };
                                        break '__lbl_exit_qce_close;
                                    }
                                    (*(podev)).pdev = pdev;
                                    platform_set_drvdata(pdev, ((podev) as *mut core::ffi::c_void));
                                    qce_hw_support((*(podev)).qce, (((&raw mut (*(podev)).ce_support)) as *mut ce_hw_support));
                                    if ((*(podev)).ce_support).bam {
                                        ((*(podev)).platform_support).ce_shared = (0 as u32);
                                        ((*(podev)).platform_support).shared_ce_resource = (0 as u32);
                                        ((*(podev)).platform_support).hw_key_support = ((((*(podev)).ce_support).hw_key) as u32);
                                        ((*(podev)).platform_support).sha_hmac = (((1 as i32)) as u32);
                                    } else {
                                        platform_support = ((((*(pdev)).dev).platform_data) as *mut msm_ce_hw_support);
                                        ((*(podev)).platform_support).ce_shared = (*(platform_support)).ce_shared;
                                        ((*(podev)).platform_support).shared_ce_resource = (*(platform_support)).shared_ce_resource;
                                        ((*(podev)).platform_support).hw_key_support = (*(platform_support)).hw_key_support;
                                        ((*(podev)).platform_support).sha_hmac = (*(platform_support)).sha_hmac;
                                    }
                                    (*(podev)).mem_client = qcedev_mem_new_client((0 as u32));
                                    if (!(!((*(podev)).mem_client).is_null())) {
                                        { {
}
_printk(((b"\x013%s: err: qcedev_mem_new_client failed\n\0".as_ptr()) as *const u8), ((b"qcedev_probe_device\0".as_ptr()) as *const u8)) };
                                        break '__lbl_exit_qce_close;
                                    }
                                    rc = of_platform_populate(((*(pdev)).dev).of_node, (((&raw const (qcedev_match))) as *const of_device_id), (core::ptr::null_mut::<core::ffi::c_void>() as *const of_dev_auxdata), (((&raw mut (*(pdev)).dev)) as *mut device));
                                    if (rc) != 0 {
                                        { {
}
_printk(((b"\x013%s: err: of_platform_populate failed: %d\n\0".as_ptr()) as *const u8), ((b"qcedev_probe_device\0".as_ptr()) as *const u8), rc) };
                                        break '__lbl_exit_mem_new_client;
                                    }
                                    return (0 as i32);
                                } // label: exit_mem_new_client
                                if !((*(podev)).mem_client).is_null() {
                                    qcedev_mem_delete_client((*(podev)).mem_client);
                                }
                                (*(podev)).mem_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_mem_client);
                            } // label: exit_qce_close
                            if !(handle).is_null() {
                                qce_close(handle);
                            }
                        } // label: exit_scale_busbandwidth
                        icc_set_bw((*(podev)).icc_path, (0 as u32), (0 as u32));
                    } // label: exit_unregister_bus_scale
                    if !((*(podev)).icc_path).is_null() {
                        icc_put((*(podev)).icc_path);
                    }
                } // label: exit_del_cdev
                cdev_del((((&raw mut (*(podev)).cdev)) as *mut cdev));
            } // label: exit_destroy_device
            device_destroy(((driver_class) as *const class), qcedev_device_no);
        } // label: exit_destroy_class
        class_destroy(((driver_class) as *const class));
    } // label: exit_unreg_chrdev_region
    unregister_chrdev_region(qcedev_device_no, (((1 as i32)) as u32));
    (*(podev)).icc_path = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (*(podev)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    (*(podev)).qce = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return rc;
    0 as i32
}

// source line 2730
unsafe extern "C" fn qcedev_probe(mut pdev: *mut platform_device) -> i32 {
    if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,qcedev\0".as_ptr()) as *const u8))) != 0 {
        return qcedev_probe_device(pdev);
    } else {
        if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,qcedev,context-bank\0".as_ptr()) as *const u8))) != 0 {
            return qcedev_parse_context_bank(pdev);
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 2741
unsafe extern "C" fn qcedev_remove(mut pdev: *mut platform_device) {
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut ret: i32 = (0 as i32);
    podev = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut qcedev_control);
    if (!(!(podev).is_null())) {
        return;
    }
    qcedev_ce_high_bw_req(podev, ((1 as i32)) != 0);
    if !((*(podev)).qce).is_null() {
        qce_close((*(podev)).qce);
        (*(podev)).qce = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if !((*(podev)).icc_path).is_null() {
        ret = icc_set_bw((*(podev)).icc_path, (0 as u32), (0 as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: icc_set_bw failed, ret = %d\0".as_ptr()) as *const u8), ((b"qcedev_remove\0".as_ptr()) as *const u8), ret) };
        }
        icc_put((*(podev)).icc_path);
    }
    tasklet_kill((((&raw mut (*(podev)).done_tasklet)) as *mut tasklet_struct));
    cdev_del((((&raw mut (*(podev)).cdev)) as *mut cdev));
    device_destroy(((driver_class) as *const class), qcedev_device_no);
    class_destroy(((driver_class) as *const class));
    unregister_chrdev_region(qcedev_device_no, (((1 as i32)) as u32));
}

// source line 2774
unsafe extern "C" fn qcedev_suspend(mut pdev: *mut platform_device, mut state: pm_message) -> i32 {
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut ret: i32 = 0 as i32;
    '__lbl_suspend_exit: {
        podev = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut qcedev_control);
        if (!(!(podev).is_null())) {
            return (0 as i32);
        }
        mutex_lock((((&raw mut (qcedev_sent_bw_req))) as *mut mutex));
        if ((*(podev)).high_bw_req_count) != 0 {
            ret = qce_set_irqs((*(podev)).qce, ((0 as i32)) != 0);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: could not disable bam irqs, ret = %d\0".as_ptr()) as *const u8), ((b"qcedev_suspend\0".as_ptr()) as *const u8), ret) };
                break '__lbl_suspend_exit;
            }
            ret = qcedev_control_clocks(podev, ((0 as i32)) != 0);
            if (ret) != 0 {
                break '__lbl_suspend_exit;
            }
        }
    } // label: suspend_exit
    mutex_unlock((((&raw mut (qcedev_sent_bw_req))) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 2802
unsafe extern "C" fn qcedev_resume(mut pdev: *mut platform_device) -> i32 {
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut ret: i32 = 0 as i32;
    '__lbl_resume_exit: {
        podev = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut qcedev_control);
        if (!(!(podev).is_null())) {
            return (0 as i32);
        }
        mutex_lock((((&raw mut (qcedev_sent_bw_req))) as *mut mutex));
        if ((*(podev)).high_bw_req_count) != 0 {
            ret = qcedev_control_clocks(podev, ((1 as i32)) != 0);
            if (ret) != 0 {
                break '__lbl_resume_exit;
            }
            ret = qce_set_irqs((*(podev)).qce, ((1 as i32)) != 0);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: could not enable bam irqs, ret = %d\0".as_ptr()) as *const u8), ((b"qcedev_resume\0".as_ptr()) as *const u8), ret) };
                qcedev_control_clocks(podev, ((0 as i32)) != 0);
            }
        }
    } // label: resume_exit
    mutex_unlock((((&raw mut (qcedev_sent_bw_req))) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 2841
unsafe extern "C" fn _disp_stats(mut id: i32) -> i32 {
    let mut pstat: *mut qcedev_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_stat);
    let mut len: i32 = (0 as i32);
    pstat = (((&raw mut (_qcedev_stat))) as *mut qcedev_stat);
    len = scnprintf((((&raw mut (_debug_read_buf))) as *mut u8), (((1023 as i32)) as u64), ((b"\nQTI QCE dev driver %d Statistics:\n\0".as_ptr()) as *const u8), ((id).wrapping_add((1 as i32))));
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((1024 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   Encryption operation success       : %d\n\0".as_ptr()) as *const u8), (*(pstat)).qcedev_enc_success)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((1024 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   Encryption operation fail   : %d\n\0".as_ptr()) as *const u8), (*(pstat)).qcedev_enc_fail)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((1024 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   Decryption operation success     : %d\n\0".as_ptr()) as *const u8), (*(pstat)).qcedev_dec_success)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((1024 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   Encryption operation fail          : %d\n\0".as_ptr()) as *const u8), (*(pstat)).qcedev_dec_fail)); len = __nv; __nv };
    return len;
}

// source line 2868
unsafe extern "C" fn _debug_stats_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut rc: i64 = ((((22 as i32)).wrapping_neg()) as i64);
    let mut qcedev: i32 = (*((((*(file)).private_data) as *mut i32)));
    let mut len: i32 = _disp_stats(qcedev);
    if ((((len) as u64)) <= (count)) {
        rc = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), ((len) as u64), ppos, (((((((&raw mut (_debug_read_buf))) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((len) as u64));
    }
    return rc;
}

// source line 2883
unsafe extern "C" fn _debug_stats_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    memset((((((((&raw mut (_qcedev_stat))) as *mut qcedev_stat)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    return ((count) as i64);
}

// source line 2896
unsafe extern "C" fn _qcedev_debug_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut name: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_err: {
        _debug_dent = debugfs_create_dir(((b"qcedev\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err(((_debug_dent) as *const core::ffi::c_void)) {
            (0 as i32);
            return ((__kforge_ptr_err(((_debug_dent) as *const core::ffi::c_void))) as i32);
        }
        snprintf((((&raw mut (name))) as *mut u8), (((15 as i32)) as u64), ((b"stats-%d\0".as_ptr()) as *const u8), (1 as i32));
        _debug_qcedev = (0 as i32);
        dent = debugfs_create_file_full((((((&raw mut (name))) as *mut u8)) as *const u8), (((420 as i32)) as u16), _debug_dent, (((((&raw mut (_debug_qcedev))) as *mut i32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_debug_stats_ops))) as *const file_operations));
        if ((dent) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry))) {
            (0 as i32);
            rc = ((__kforge_ptr_err(((dent) as *const core::ffi::c_void))) as i32);
            break '__lbl_err;
        }
        return (0 as i32);
    } // label: err
    debugfs_remove(_debug_dent);
    return rc;
    0 as i32
}

// source line 2925
#[unsafe(no_mangle)]
unsafe extern "C" fn qcedev_init() -> i32 {
    _qcedev_debug_init();
    return __platform_driver_register((((&raw mut (qcedev_plat_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"qcedev_mod_dlkm\0".as_ptr()) as *const u8));
}

// source line 2931
#[unsafe(no_mangle)]
unsafe extern "C" fn qcedev_exit() {
    debugfs_remove(_debug_dent);
    platform_driver_unregister((((&raw mut (qcedev_plat_driver))) as *mut platform_driver));
}

