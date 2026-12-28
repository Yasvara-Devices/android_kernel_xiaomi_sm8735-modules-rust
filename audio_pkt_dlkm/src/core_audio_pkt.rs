// ===========================================================================
// LAYER 1: Module Core Logic — audio_pkt
// Source: qcom/opensource/audio-kernel/ipc/audio-pkt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut audio_pkt_ilctxt: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut audio_pkt_debug_mask: i32 = 0 as i32;
    pub static mut audio_pkt_backup_buffers: sk_buff_head = unsafe { core::mem::zeroed() };
    pub static mut audio_pkt_skb_backup_work: work_struct = unsafe { core::mem::zeroed() };
    pub static __param_str_debug_mask: [u8; 11] = [100u8, 101u8, 98u8, 117u8, 103u8, 95u8, 109u8, 97u8, 115u8, 107u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_debug_mask: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_debug_mask))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.perm = (((436 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (audio_pkt_debug_mask))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static mut ap_priv: *mut audio_pkt_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_pkt_priv);
    pub static audio_pkt_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(audio_pkt_open);
__init.release = Some(audio_pkt_release);
__init.read = Some(audio_pkt_read);
__init.write = Some(audio_pkt_write);
__init.poll = Some(audio_pkt_poll);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static audio_pkt_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 97u8;
__init[0].compatible[6] = 117u8;
__init[0].compatible[7] = 100u8;
__init[0].compatible[8] = 105u8;
__init[0].compatible[9] = 111u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 112u8;
__init[0].compatible[12] = 107u8;
__init[0].compatible[13] = 116u8;
__init } };
    pub static mut audio_pkt_driver: gpr_driver = unsafe { { let mut __init: gpr_driver = core::mem::zeroed();
__init.probe = Some(audio_pkt_probe);
__init.remove = Some(audio_pkt_remove);
__init.callback = Some(audio_pkt_srvc_callback);
__init.driver.name = ((b"audio-pkt\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (audio_pkt_match_table))) as *const of_device_id);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static audio_pkt_platform_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 97u8;
__init[0].compatible[6] = 117u8;
__init[0].compatible[7] = 100u8;
__init[0].compatible[8] = 105u8;
__init[0].compatible[9] = 111u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 112u8;
__init[0].compatible[12] = 107u8;
__init[0].compatible[13] = 116u8;
__init[0].compatible[14] = 45u8;
__init[0].compatible[15] = 99u8;
__init[0].compatible[16] = 111u8;
__init[0].compatible[17] = 114u8;
__init[0].compatible[18] = 101u8;
__init[0].compatible[19] = 45u8;
__init[0].compatible[20] = 112u8;
__init[0].compatible[21] = 108u8;
__init[0].compatible[22] = 97u8;
__init[0].compatible[23] = 116u8;
__init[0].compatible[24] = 102u8;
__init[0].compatible[25] = 111u8;
__init[0].compatible[26] = 114u8;
__init[0].compatible[27] = 109u8;
__init } };
    pub static mut audio_pkt_core_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(audio_pkt_platform_driver_probe);
__init.remove = Some(audio_pkt_platform_driver_remove);
__init.driver.name = ((b"audio-pkt\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (audio_pkt_platform_match_table))) as *const of_device_id);
__init } };
}
use __globals::audio_pkt_ilctxt;
use __globals::audio_pkt_debug_mask;
use __globals::audio_pkt_backup_buffers;
use __globals::audio_pkt_skb_backup_work;
use __globals::__param_str_debug_mask;
use __globals::__param_debug_mask;
use __globals::ap_priv;
use __globals::audio_pkt_fops;
use __globals::audio_pkt_match_table;
use __globals::audio_pkt_driver;
use __globals::audio_pkt_platform_match_table;
use __globals::audio_pkt_core_platform_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_audio_pkt_dlkm__of__audio_pkt_match_table\n.set __mod_device_table__kmod_audio_pkt_dlkm__of__audio_pkt_match_table, audio_pkt_match_table\n.type __mod_device_table__kmod_audio_pkt_dlkm__of__audio_pkt_match_table, %object\n.size __mod_device_table__kmod_audio_pkt_dlkm__of__audio_pkt_match_table, 400");
core::arch::global_asm!(".globl __mod_device_table__kmod_audio_pkt_dlkm__of__audio_pkt_platform_match_table\n.set __mod_device_table__kmod_audio_pkt_dlkm__of__audio_pkt_platform_match_table, audio_pkt_platform_match_table\n.type __mod_device_table__kmod_audio_pkt_dlkm__of__audio_pkt_platform_match_table, %object\n.size __mod_device_table__kmod_audio_pkt_dlkm__of__audio_pkt_platform_match_table, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, audio_pkt_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, audio_pkt_exit");

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_pkt_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut audpkt_dev: *mut audio_pkt_device = (*(ap_priv)).ap_dev;
    {
        if (((audio_pkt_debug_mask) & ((1 as i32)))) != 0 {
            ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: %s: for %s \n\0".as_ptr()) as *const u8), ((b"audio_pkt_open\0".as_ptr()) as *const u8), ((b"audio_pkt_open\0".as_ptr()) as *const u8), (((&raw mut (*(audpkt_dev)).ch_name)) as *mut u8));
        }
    }
    (*(file)).private_data = ((ap_priv) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_pkt_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut __loc_ap_priv: *mut audio_pkt_priv = (((*(file)).private_data) as *mut audio_pkt_priv);
    let mut audpkt_dev: *mut audio_pkt_device = (*(__loc_ap_priv)).ap_dev;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut flags: u64 = 0 as u64;
    if (!(!(audpkt_dev).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_pkt_release\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_release\0".as_ptr()) as *const u8)) };
}
 };
            ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_release\0".as_ptr()) as *const u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((audio_pkt_debug_mask) & ((1 as i32)))) != 0 {
            ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: %s: for %s \n\0".as_ptr()) as *const u8), ((b"audio_pkt_release\0".as_ptr()) as *const u8), ((b"audio_pkt_release\0".as_ptr()) as *const u8), (((&raw mut (*(audpkt_dev)).ch_name)) as *mut u8));
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_1: while (!((skb_queue_empty((((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
        skb = skb_dequeue((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head));
        kfree_skb(skb);
    }
    __wake_up((((&raw mut (*(audpkt_dev)).readq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    spin_unlock_irqrestore((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock), flags);
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    spf_core_apm_close_all();
    msm_audio_ion_crash_handler();
    return (0 as i32);
}

// source line 224
unsafe extern "C" fn audio_pkt_internal_release(mut adev: *mut platform_device) -> i32 {
    let mut __loc_ap_priv: *mut audio_pkt_priv = ((platform_get_drvdata(((adev) as *const platform_device))) as *mut audio_pkt_priv);
    let mut audpkt_dev: *mut audio_pkt_device = (*(__loc_ap_priv)).ap_dev;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut flags: u64 = 0 as u64;
    if (!(!(audpkt_dev).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_pkt_internal_release\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_internal_release\0".as_ptr()) as *const u8)) };
}
 };
            ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_internal_release\0".as_ptr()) as *const u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((audio_pkt_debug_mask) & ((1 as i32)))) != 0 {
            ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: %s: for %s\n\0".as_ptr()) as *const u8), ((b"audio_pkt_internal_release\0".as_ptr()) as *const u8), ((b"audio_pkt_internal_release\0".as_ptr()) as *const u8), (((&raw mut (*(audpkt_dev)).ch_name)) as *mut u8));
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_1: while (!((skb_queue_empty((((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
        skb = skb_dequeue((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head));
        kfree_skb(skb);
    }
    spin_unlock_irqrestore((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock), flags);
    __wake_up((((&raw mut (*(audpkt_dev)).readq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_pkt_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut __loc_ap_priv: *mut audio_pkt_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_pkt_priv);
    let mut audpkt_dev: *mut audio_pkt_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_pkt_device);
    let mut flags: u64 = 0 as u64;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut r#use: i32 = 0 as i32;
    let mut temp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__2: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __UNIQUE_ID_x__598: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__599: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                __loc_ap_priv = (((*(file)).private_data) as *mut audio_pkt_priv);
                audpkt_dev = (*(__loc_ap_priv)).ap_dev;
                if (!(!(audpkt_dev).is_null())) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_pkt_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_read\0".as_ptr()) as *const u8)) };
}
 };
                        ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_read\0".as_ptr()) as *const u8));
                    }
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                mutex_lock((((&raw mut (*(__loc_ap_priv)).lock)) as *mut mutex));
                if (((((1 as i32)) as u32)) != ((*(__loc_ap_priv)).status)) {
                    mutex_unlock((((&raw mut (*(__loc_ap_priv)).lock)) as *mut mutex));
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_pkt_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: dev is in reset\n\0".as_ptr()) as *const u8), ((b"audio_pkt_read\0".as_ptr()) as *const u8)) };
}
 };
                        ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: dev is in reset\n\0".as_ptr()) as *const u8), ((b"audio_pkt_read\0".as_ptr()) as *const u8));
                    }
                    return ((((102 as i32)).wrapping_neg()) as i64);
                }
                mutex_unlock((((&raw mut (*(__loc_ap_priv)).lock)) as *mut mutex));
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                if (skb_queue_empty((((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0 {
                    spin_unlock_irqrestore((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock), flags);
                    if ((((*(file)).f_flags) & ((((2048 as i32)) as u32)))) != 0 {
                        return ((((11 as i32)).wrapping_neg()) as i64);
                    }
                    if ({ let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((!((skb_queue_empty((((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__2: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__2 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(audpkt_dev)).readq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (!((skb_queue_empty((((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__2 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (!((skb_queue_empty((((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(audpkt_dev)).readq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__2 }) as i32);
}
__ret }) != 0 {
                        return ((((512 as i32)).wrapping_neg()) as i64);
                    }
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                }
                skb = skb_dequeue((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head));
                spin_unlock_irqrestore((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock), flags);
                if (!(!(skb).is_null())) {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                r#use = (({ let mut __UNIQUE_ID_x__598: u64 = count;
let mut __UNIQUE_ID_y__599: u64 = (((*(skb)).len) as u64);
(if ((__UNIQUE_ID_x__598) < (__UNIQUE_ID_y__599)) { __UNIQUE_ID_x__598 } else { __UNIQUE_ID_y__599 }) }) as i32);
                if (copy_to_user(((buf) as *mut core::ffi::c_void), (((*(skb)).data) as *const core::ffi::c_void), ((r#use) as u64))) != 0 {
                    r#use = ((14 as i32)).wrapping_neg();
                }
                temp = (((*(skb)).data) as *mut u32);
                kfree_skb(skb);
                return ((r#use) as i64);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i64
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audpkt_chk_and_update_physical_addr(mut gpr_pkt: *mut audio_gpr_pkt) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pa_len: u64 = (0 as u64);
    let mut paddr: u64 = 0 as u64;
    if ((((((((*(gpr_pkt)).audpkt_mem_map).mmap_header).property_flag) as u64)) & ((4 as u64)))) != 0 {
        ret = msm_audio_get_phy_addr((((((*(gpr_pkt)).audpkt_mem_map).mmap_payload).shm_addr_lsw) as i32), (((&raw mut (paddr))) as *mut u64), (((&raw mut (pa_len))) as *mut u64));
        if ((ret) < ((0 as i32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audpkt_chk_and_update_physical_addr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: %s Get phy. address failed, ret %d\n\0".as_ptr()) as *const u8), ((b"audpkt_chk_and_update_physical_addr\0".as_ptr()) as *const u8), ((b"audpkt_chk_and_update_physical_addr\0".as_ptr()) as *const u8), ret) };
}
 };
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: %s Get phy. address failed, ret %d\n\0".as_ptr()) as *const u8), ((b"audpkt_chk_and_update_physical_addr\0".as_ptr()) as *const u8), ((b"audpkt_chk_and_update_physical_addr\0".as_ptr()) as *const u8), ret);
            }
            return ret;
        }
        {
            if (((audio_pkt_debug_mask) & ((1 as i32)))) != 0 {
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: %s physical address %pK\0".as_ptr()) as *const u8), ((b"audpkt_chk_and_update_physical_addr\0".as_ptr()) as *const u8), ((b"audpkt_chk_and_update_physical_addr\0".as_ptr()) as *const u8), ((paddr) as *mut core::ffi::c_void));
            }
        }
        (((*(gpr_pkt)).audpkt_mem_map).mmap_payload).shm_addr_lsw = ((paddr) as u32);
        (((*(gpr_pkt)).audpkt_mem_map).mmap_payload).shm_addr_msw = ((((paddr) >> (((32 as i32)) as u32))) as u32);
    }
    return ret;
}

// source line 355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_pkt_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut __loc_ap_priv: *mut audio_pkt_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_pkt_priv);
    let mut audpkt_dev: *mut audio_pkt_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_pkt_device);
    let mut audpkt_hdr: *mut gpr_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_hdr);
    let mut kbuf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    '__lbl_free_kbuf: {
        __loc_ap_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_pkt_priv);
        audpkt_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_pkt_device);
        audpkt_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_hdr);
        if ((((((file) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut file)))) || ((((*(file)).private_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) || (((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_pkt_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: invalid parameters\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8)) };
}
 };
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: invalid parameters\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8));
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        __loc_ap_priv = (((*(file)).private_data) as *mut audio_pkt_priv);
        audpkt_dev = (*(__loc_ap_priv)).ap_dev;
        if (!(!(audpkt_dev).is_null())) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_pkt_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8)) };
}
 };
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8));
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(__loc_ap_priv)).lock)) as *mut mutex));
        if (((((1 as i32)) as u32)) != ((*(__loc_ap_priv)).status)) {
            mutex_unlock((((&raw mut (*(__loc_ap_priv)).lock)) as *mut mutex));
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"audio_pkt_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: dev is in reset\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8)) };
}
 };
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: dev is in reset\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8));
            }
            return ((((102 as i32)).wrapping_neg()) as i64);
        }
        mutex_unlock((((&raw mut (*(__loc_ap_priv)).lock)) as *mut mutex));
        if ((count) < ((24u64))) {
            {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"audio_pkt_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: Invalid count %zu\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), count) };
}
 };
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: Invalid count %zu\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), count);
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        kbuf = memdup_user(((buf) as *const core::ffi::c_void), count);
        if __kforge_is_err(((kbuf) as *const core::ffi::c_void)) {
            return __kforge_ptr_err(((kbuf) as *const core::ffi::c_void));
        }
        audpkt_hdr = ((kbuf) as *mut gpr_hdr);
        if ((((count) > ((((4096 as i32)) as u64)))) || (((count) < (((((((core::ptr::read_unaligned(((&raw mut (*(audpkt_hdr)).header)) as *const u32)) & ((4294967040 as u32)))) >> (((8 as i32)) as u32))) as u64))))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_free_kbuf;
        }
        if ((core::ptr::read_unaligned(((&raw mut (*(audpkt_hdr)).opcode)) as *const u32)) == ((((16781324 as i32)) as u32))) {
            if ((count) < ((44u64))) {
                {
                    { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"audio_pkt_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: Invalid count %zu\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), count) };
}
 };
                    ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: Invalid count %zu\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), count);
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_free_kbuf;
            }
            ret = audpkt_chk_and_update_physical_addr(((audpkt_hdr) as *mut audio_gpr_pkt));
            if ((ret) < ((0 as i32))) {
                {
                    { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"audio_pkt_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: Update Physical Address Failed -%d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), ret) };
}
 };
                    ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: Update Physical Address Failed -%d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), ret);
                }
                break '__lbl_free_kbuf;
            }
        }
        if (mutex_lock_interruptible((((&raw mut (*(audpkt_dev)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_free_kbuf;
        }
        if ((count) < ((24u64))) {
            {
                { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"audio_pkt_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: Invalid count %zu\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), count) };
}
 };
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: Invalid count %zu\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), count);
            }
            ret = ((22 as i32)).wrapping_neg();
            mutex_unlock((((&raw mut (*(audpkt_dev)).lock)) as *mut mutex));
            break '__lbl_free_kbuf;
        }
        ret = gpr_send_pkt((*(__loc_ap_priv)).adev, ((kbuf) as *mut gpr_pkt));
        if ((ret) < ((0 as i32))) {
            {
                { static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"audio_pkt_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: APR Send Packet Failed ret -%d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), ret) };
}
 };
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: APR Send Packet Failed ret -%d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_write\0".as_ptr()) as *const u8), ret);
            }
            if ((ret) == (((104 as i32)).wrapping_neg())) {
                ret = ((102 as i32)).wrapping_neg();
            }
        }
        mutex_unlock((((&raw mut (*(audpkt_dev)).lock)) as *mut mutex));
    } // label: free_kbuf
    kfree(((kbuf) as *const core::ffi::c_void));
    return (((if ((ret) < ((0 as i32))) { ((ret) as u64) } else { count })) as i64);
    0 as i64
}

// source line 447
unsafe extern "C" fn audio_pkt_poll(mut file: *mut file, mut wait: *mut poll_table_struct) -> u32 {
    let mut __loc_ap_priv: *mut audio_pkt_priv = (((*(file)).private_data) as *mut audio_pkt_priv);
    let mut audpkt_dev: *mut audio_pkt_device = (*(__loc_ap_priv)).ap_dev;
    let mut mask: u32 = (0 as u32);
    let mut flags: u64 = 0 as u64;
    if (!(!(audpkt_dev).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_pkt_poll\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_poll\0".as_ptr()) as *const u8)) };
}
 };
            ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: invalid device handle\n\0".as_ptr()) as *const u8), ((b"audio_pkt_poll\0".as_ptr()) as *const u8));
        }
        return (((8 as i32)) as u32);
    }
    poll_wait(file, (((&raw mut (*(audpkt_dev)).readq)) as *mut wait_queue_head), wait);
    mutex_lock((((&raw mut (*(audpkt_dev)).lock)) as *mut mutex));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!((skb_queue_empty((((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
        { let __old = mask; let __nv = (__old | ((((65 as i32)) as u32))); mask = __nv; __nv };
    }
    spin_unlock_irqrestore((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock), flags);
    mutex_unlock((((&raw mut (*(audpkt_dev)).lock)) as *mut mutex));
    return mask;
}

// source line 480
unsafe extern "C" fn audio_pkt_alloc_backup(mut work: *mut work_struct) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    {
        if (((audio_pkt_debug_mask) & ((1 as i32)))) != 0 {
            ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: %s: size of backup buffers queue %d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_alloc_backup\0".as_ptr()) as *const u8), ((b"audio_pkt_alloc_backup\0".as_ptr()) as *const u8), skb_queue_len((((((&raw mut (audio_pkt_backup_buffers))) as *mut sk_buff_head)) as *const sk_buff_head)));
        }
    }
    '__kf_loop_1: while ((skb_queue_len((((((&raw mut (audio_pkt_backup_buffers))) as *mut sk_buff_head)) as *const sk_buff_head))) < ((((10 as i32)) as u32))) {
        skb = alloc_skb((((4096 as i32)) as u32), (2080 as u32));
        if (!(!(skb).is_null())) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_pkt_alloc_backup\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: %s: failed, size of bkp buffers queue %d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_alloc_backup\0".as_ptr()) as *const u8), ((b"audio_pkt_alloc_backup\0".as_ptr()) as *const u8), skb_queue_len((((((&raw mut (audio_pkt_backup_buffers))) as *mut sk_buff_head)) as *const sk_buff_head))) };
}
 };
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: %s: failed, size of bkp buffers queue %d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_alloc_backup\0".as_ptr()) as *const u8), ((b"audio_pkt_alloc_backup\0".as_ptr()) as *const u8), skb_queue_len((((((&raw mut (audio_pkt_backup_buffers))) as *mut sk_buff_head)) as *const sk_buff_head)));
            }
            break '__kf_loop_1;
        }
        skb_queue_tail((((&raw mut (audio_pkt_backup_buffers))) as *mut sk_buff_head), skb);
    }
}

// source line 497
unsafe extern "C" fn audio_pkt_get_backup() -> *mut sk_buff {
    let mut buf: *mut sk_buff = skb_dequeue((((&raw mut (audio_pkt_backup_buffers))) as *mut sk_buff_head));
    queue_work(system_unbound_wq, (((&raw mut (audio_pkt_skb_backup_work))) as *mut work_struct));
    return buf;
}

// source line 511
unsafe extern "C" fn audio_pkt_srvc_callback(mut adev: *mut gpr_device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut __loc_ap_priv: *mut audio_pkt_priv = ((dev_get_drvdata((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device))) as *mut audio_pkt_priv);
    let mut audpkt_dev: *mut audio_pkt_device = (*(__loc_ap_priv)).ap_dev;
    let mut flags: u64 = 0 as u64;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hdr: *mut gpr_hdr = ((data) as *mut gpr_hdr);
    let mut hdr_size: u16 = 0 as u16;
    let mut pkt_size: u16 = 0 as u16;
    let mut basic_rsp: *mut spf_cmd_basic_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spf_cmd_basic_rsp);
    hdr_size = ((((((((core::ptr::read_unaligned(((&raw mut (*(hdr)).header)) as *const u32)) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) << (((2 as i32)) as u32))) as u16);
    pkt_size = ((((((core::ptr::read_unaligned(((&raw mut (*(hdr)).header)) as *const u32)) & ((4294967040 as u32)))) >> (((8 as i32)) as u32))) as u16);
    {
        if (((audio_pkt_debug_mask) & ((1 as i32)))) != 0 {
            ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: %s: header %d packet %d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_srvc_callback\0".as_ptr()) as *const u8), ((b"audio_pkt_srvc_callback\0".as_ptr()) as *const u8), ((hdr_size) as i32), ((pkt_size) as i32));
        }
    }
    if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).opcode)) as *const u32)) == ((((33558533 as i32)) as u32))) {
        basic_rsp = (((((hdr) as *mut u8)).wrapping_offset((((((((core::ptr::read_unaligned(((&raw mut (*(hdr)).header)) as *const u32)) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) << (((2 as i32)) as u32))) as isize)) as *mut spf_cmd_basic_rsp);
        if (((((((((((*(basic_rsp)).opcode) == ((((16781312 as i32)) as u32)))) || ((((*(basic_rsp)).opcode) == ((((16781316 as i32)) as u32)))))) || ((((*(basic_rsp)).opcode) == ((((16781318 as i32)) as u32)))))) || ((((*(basic_rsp)).opcode) == ((((16781315 as i32)) as u32)))))) || ((((*(basic_rsp)).opcode) == ((((16781314 as i32)) as u32))))) {
            {
                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: audio-pkt callback opcode:0x%x token:0x%x\n\0".as_ptr()) as *const u8), ((b"audio_pkt_srvc_callback\0".as_ptr()) as *const u8), (*(basic_rsp)).opcode, core::ptr::read_unaligned(((&raw mut (*(hdr)).token)) as *const u32));
            }
        }
    }
    skb = alloc_skb(((pkt_size) as u32), (2080 as u32));
    if (!(!(skb).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device), ((b"%s: alloc_skb failed pkt_size %d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_srvc_callback\0".as_ptr()) as *const u8), ((pkt_size) as i32));
 };
        skb = audio_pkt_get_backup();
        if (!(!(skb).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device), ((b"%s: get backup skb buffers failed\n\0".as_ptr()) as *const u8), ((b"audio_pkt_srvc_callback\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
    }
    skb_put_data(skb, ((data) as *const core::ffi::c_void), ((pkt_size) as u32));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    skb_queue_tail((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head), skb);
    spin_unlock_irqrestore((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock), flags);
    __wake_up((((&raw mut (*(audpkt_dev)).readq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 574
unsafe extern "C" fn audio_pkt_probe(mut adev: *mut gpr_device) -> i32 {
    if !(ap_priv).is_null() {
        mutex_lock((((&raw mut (*(ap_priv)).lock)) as *mut mutex));
        (*(ap_priv)).adev = adev;
        (*(ap_priv)).status = (((1 as i32)) as u32);
        mutex_unlock((((&raw mut (*(ap_priv)).lock)) as *mut mutex));
        dev_set_drvdata((((&raw mut (*(adev)).dev)) as *mut device), ((ap_priv) as *mut core::ffi::c_void));
        {  };
    } else {
        { {
}
_dev_err((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device), ((b"%s: Driver[%s] Probe Failed\n\0".as_ptr()) as *const u8), ((b"audio_pkt_probe\0".as_ptr()) as *const u8), (((&raw mut (*(adev)).name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 609
unsafe extern "C" fn audio_pkt_remove(mut adev: *mut gpr_device) -> i32 {
    if !(ap_priv).is_null() {
        mutex_lock((((&raw mut (*(ap_priv)).lock)) as *mut mutex));
        (*(ap_priv)).adev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_device);
        (*(ap_priv)).status = (((2 as i32)) as u32);
        mutex_unlock((((&raw mut (*(ap_priv)).lock)) as *mut mutex));
        {  };
        dev_set_drvdata((((&raw mut (*(adev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        { {
}
_dev_err((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device), ((b"%s: Driver[%s] Remove Failed\n\0".as_ptr()) as *const u8), ((b"audio_pkt_remove\0".as_ptr()) as *const u8), (((&raw mut (*(adev)).name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 646
unsafe extern "C" fn audio_pkt_plaform_driver_register_gpr(mut pdev: *mut platform_device, mut audpkt_dev: *mut audio_pkt_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        ret = (0 as i32);
        ap_priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (56u64), (3264 as u32))) as *mut audio_pkt_priv);
        if (!(!(ap_priv).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(ap_priv)).status = (0 as u32);
        {
            __mutex_init((((&raw mut (*(ap_priv)).lock)) as *mut mutex), ((b"&ap_priv->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*(ap_priv)).ap_dev = audpkt_dev;
        ret = __gpr_driver_register((((&raw mut (audio_pkt_driver))) as *mut gpr_driver), (((&raw mut (__this_module))) as *mut module));
        if ((ret) < ((0 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: registering to gpr driver failed, err = %d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_plaform_driver_register_gpr\0".as_ptr()) as *const u8), ret);
 };
            mutex_destroy((((&raw mut (*(ap_priv)).lock)) as *mut mutex));
            break '__lbl_err;
        }
        (*(ap_priv)).dev = (*(audpkt_dev)).dev;
    } // label: err
    return ret;
    0 as i32
}

// source line 682
unsafe extern "C" fn audio_pkt_platform_driver_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut audpkt_dev: *mut audio_pkt_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_pkt_device);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_done: {
        '__lbl_err_chrdev: {
            '__lbl_err_class: {
                '__lbl_err_device: {
                    '__lbl_free_dev: {
                        audpkt_dev = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (248u64), (3264 as u32))) as *mut audio_pkt_device);
                        if (!(!(audpkt_dev).is_null())) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        ret = alloc_chrdev_region((((&raw mut (*(audpkt_dev)).audio_pkt_major)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"aud_pasthru_adsp\0".as_ptr()) as *const u8));
                        if ((ret) < ((0 as i32))) {
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: alloc_chrdev_region failed ret:%d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8), ret) };
}
 };
                                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: alloc_chrdev_region failed ret:%d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8), ret);
                            }
                            break '__lbl_err_chrdev;
                        }
                        (*(audpkt_dev)).audio_pkt_class = class_create(((b"aud_pasthru_adsp\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((*(audpkt_dev)).audio_pkt_class) as *const core::ffi::c_void)) {
                            ret = ((__kforge_ptr_err((((*(audpkt_dev)).audio_pkt_class) as *const core::ffi::c_void))) as i32);
                            {
                                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: class_create failed ret:%ld\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(audpkt_dev)).audio_pkt_class) as *const core::ffi::c_void))) };
}
 };
                                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: class_create failed ret:%ld\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(audpkt_dev)).audio_pkt_class) as *const core::ffi::c_void)));
                            }
                            break '__lbl_err_class;
                        }
                        (*(audpkt_dev)).dev = device_create((((*(audpkt_dev)).audio_pkt_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(audpkt_dev)).audio_pkt_major, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"aud_pasthru_adsp\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((*(audpkt_dev)).dev) as *const core::ffi::c_void)) {
                            ret = ((__kforge_ptr_err((((*(audpkt_dev)).dev) as *const core::ffi::c_void))) as i32);
                            {
                                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: device_create failed ret:%ld\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(audpkt_dev)).dev) as *const core::ffi::c_void))) };
}
 };
                                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: device_create failed ret:%ld\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(audpkt_dev)).dev) as *const core::ffi::c_void)));
                            }
                            break '__lbl_err_device;
                        }
                        sized_strscpy((((&raw mut (*(audpkt_dev)).dev_name)) as *mut u8), ((b"aud_pasthru_adsp\0".as_ptr()) as *const u8), (((20 as i32)) as u64));
                        sized_strscpy((((&raw mut (*(audpkt_dev)).ch_name)) as *mut u8), ((b"adsp_apps\0".as_ptr()) as *const u8), (((20 as i32)) as u64));
                        dev_set_name((*(audpkt_dev)).dev, (((((&raw mut (*(audpkt_dev)).dev_name)) as *mut u8)) as *const u8));
                        {
                            __mutex_init((((&raw mut (*(audpkt_dev)).lock)) as *mut mutex), ((b"&audpkt_dev->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        {
                            spinlock_check((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock));
                            (*((((&raw mut (*(audpkt_dev)).queue_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                        }
                        skb_queue_head_init((((&raw mut (*(audpkt_dev)).queue)) as *mut sk_buff_head));
                        {
                            __init_waitqueue_head((((&raw mut (*(audpkt_dev)).readq)) as *mut wait_queue_head), ((b"&audpkt_dev->readq\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
                        }
                        skb_queue_head_init((((&raw mut (audio_pkt_backup_buffers))) as *mut sk_buff_head));
                        {
                            {
                                __init_work((((&raw mut (audio_pkt_skb_backup_work))) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (audio_pkt_skb_backup_work))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (audio_pkt_skb_backup_work))) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (audio_pkt_skb_backup_work))) as *mut work_struct))).func = Some(audio_pkt_alloc_backup);
                            }
                        }
                        queue_work(system_unbound_wq, (((&raw mut (audio_pkt_skb_backup_work))) as *mut work_struct));
                        cdev_init((((&raw mut (*(audpkt_dev)).cdev)) as *mut cdev), (((&raw const (audio_pkt_fops))) as *const file_operations));
                        ((*(audpkt_dev)).cdev).owner = (((&raw mut (__this_module))) as *mut module);
                        ret = cdev_add((((&raw mut (*(audpkt_dev)).cdev)) as *mut cdev), (*(audpkt_dev)).audio_pkt_major, (((1 as i32)) as u32));
                        if (ret) != 0 {
                            {
                                { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s]: cdev_add failed for %s ret:%d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8), (((&raw mut (*(audpkt_dev)).dev_name)) as *mut u8), ret) };
}
 };
                                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: cdev_add failed for %s ret:%d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8), (((&raw mut (*(audpkt_dev)).dev_name)) as *mut u8), ret);
                            }
                            break '__lbl_free_dev;
                        }
                        ret = audio_pkt_plaform_driver_register_gpr(pdev, audpkt_dev);
                        if ((ret) < ((0 as i32))) {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Failed to register with gpr, err = %d\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8), ret);
 };
                            break '__lbl_free_dev;
                        }
                        platform_set_drvdata(pdev, ((ap_priv) as *mut core::ffi::c_void));
                        audio_pkt_ilctxt = ipc_log_context_create((2 as i32), (((((&raw mut (*(audpkt_dev)).dev_name)) as *mut u8)) as *const u8), (0 as u32));
                        {
                            if (((audio_pkt_debug_mask) & ((1 as i32)))) != 0 {
                                ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: Audio Packet Port Driver Initialized\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_probe\0".as_ptr()) as *const u8));
                            }
                        }
                        break '__lbl_done;
                    } // label: free_dev
                    device_destroy((((*(audpkt_dev)).audio_pkt_class) as *const class), (*(audpkt_dev)).audio_pkt_major);
                } // label: err_device
                class_destroy((((*(audpkt_dev)).audio_pkt_class) as *const class));
            } // label: err_class
            unregister_chrdev_region((((*(audpkt_dev)).audio_pkt_major) >> (((20 as i32)) as u32)), (((1 as i32)) as u32));
        } // label: err_chrdev
    } // label: done
    return ret;
    0 as i32
}

// source line 777
unsafe extern "C" fn audio_pkt_platform_driver_remove(mut adev: *mut platform_device) {
    let mut __loc_ap_priv: *mut audio_pkt_priv = ((platform_get_drvdata(((adev) as *const platform_device))) as *mut audio_pkt_priv);
    let mut audpkt_dev: *mut audio_pkt_device = (*(__loc_ap_priv)).ap_dev;
    gpr_driver_unregister((((&raw mut (audio_pkt_driver))) as *mut gpr_driver));
    audio_pkt_internal_release(adev);
    if !(audpkt_dev).is_null() {
        cdev_del((((&raw mut (*(audpkt_dev)).cdev)) as *mut cdev));
        device_destroy((((*(audpkt_dev)).audio_pkt_class) as *const class), (*(audpkt_dev)).audio_pkt_major);
        class_destroy((((*(audpkt_dev)).audio_pkt_class) as *const class));
        unregister_chrdev_region((((*(audpkt_dev)).audio_pkt_major) >> (((20 as i32)) as u32)), (((1 as i32)) as u32));
    }
    mutex_destroy((((&raw mut (*(__loc_ap_priv)).lock)) as *mut mutex));
    cancel_work_sync((((&raw mut (audio_pkt_skb_backup_work))) as *mut work_struct));
    skb_queue_purge((((&raw mut (audio_pkt_backup_buffers))) as *mut sk_buff_head));
    {
        if (((audio_pkt_debug_mask) & ((1 as i32)))) != 0 {
            ipc_log_string(audio_pkt_ilctxt, ((b"[%s]: Audio Packet Port Driver Removed\n\0".as_ptr()) as *const u8), ((b"audio_pkt_platform_driver_remove\0".as_ptr()) as *const u8));
        }
    }
    ipc_log_context_destroy(audio_pkt_ilctxt);
}

// source line 820
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn audio_pkt_init() -> i32 {
    return __platform_driver_register((((&raw mut (audio_pkt_core_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"audio_pkt_dlkm\0".as_ptr()) as *const u8));
}

// source line 825
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn audio_pkt_exit() {
    platform_driver_unregister((((&raw mut (audio_pkt_core_platform_driver))) as *mut platform_driver));
}

