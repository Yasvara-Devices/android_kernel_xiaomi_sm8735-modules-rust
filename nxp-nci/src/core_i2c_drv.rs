// ===========================================================================
// LAYER 1: Module Core Logic — i2c_drv
// Source: nxp/opensource/driver/nfc/i2c_drv.c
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
    pub static nfc_i2c_dev_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.read = Some(nfc_i2c_dev_read);
__init.write = Some(nfc_i2c_dev_write);
__init.open = Some(nfc_dev_open);
__init.flush = Some(nfc_dev_flush);
__init.release = Some(nfc_dev_close);
__init.unlocked_ioctl = Some(nfc_dev_ioctl);
__init } };
    pub static nfc_i2c_dev_id: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 115u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 45u8;
__init[0].name[3] = 105u8;
__init[0].name[4] = 50u8;
__init[0].name[5] = 99u8;
__init[0].driver_data = (0 as u64);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static nfc_i2c_dev_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 110u8;
__init[0].compatible[7] = 45u8;
__init[0].compatible[8] = 110u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 105u8;
__init } };
    pub static nfc_i2c_dev_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(nfc_i2c_dev_suspend);
__init.resume = Some(nfc_i2c_dev_resume);
__init.freeze = Some(nfc_i2c_dev_suspend);
__init.thaw = Some(nfc_i2c_dev_resume);
__init.poweroff = Some(nfc_i2c_dev_suspend);
__init.restore = Some(nfc_i2c_dev_resume);
__init } };
    pub static mut nfc_i2c_dev_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.id_table = (((&raw const (nfc_i2c_dev_id))) as *const i2c_device_id);
__init.probe = Some(nfc_i2c_dev_probe);
__init.remove = Some(nfc_i2c_dev_remove);
__init.driver.name = ((b"qcom,sn-nci\0".as_ptr()) as *const u8);
__init.driver.pm = (((&raw const (nfc_i2c_dev_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (nfc_i2c_dev_match_table))) as *const of_device_id);
__init.driver.probe_type = (((1 as i32)) as u32);
__init } };
}
use __globals::nfc_i2c_dev_fops;
use __globals::nfc_i2c_dev_id;
use __globals::nfc_i2c_dev_match_table;
use __globals::nfc_i2c_dev_pm_ops;
use __globals::nfc_i2c_dev_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_nxp_nci__of__nfc_i2c_dev_match_table\n.set __mod_device_table__kmod_nxp_nci__of__nfc_i2c_dev_match_table, nfc_i2c_dev_match_table\n.type __mod_device_table__kmod_nxp_nci__of__nfc_i2c_dev_match_table, %object\n.size __mod_device_table__kmod_nxp_nci__of__nfc_i2c_dev_match_table, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, nfc_i2c_dev_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, nfc_i2c_dev_exit");

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn i2c_disable_irq(mut dev: *mut nfc_dev) -> i32 {
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(dev)).i2c_dev).irq_enabled_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((*(dev)).i2c_dev).irq_enabled {
        disable_irq_nosync((((*(((*(dev)).i2c_dev).client)).irq) as u32));
        ((*(dev)).i2c_dev).irq_enabled = ((0 as i32)) != 0;
    }
    spin_unlock_irqrestore((((&raw mut ((*(dev)).i2c_dev).irq_enabled_lock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn i2c_enable_irq(mut dev: *mut nfc_dev) -> i32 {
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(dev)).i2c_dev).irq_enabled_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!(((*(dev)).i2c_dev).irq_enabled)) {
        ((*(dev)).i2c_dev).irq_enabled = ((1 as i32)) != 0;
        enable_irq((((*(((*(dev)).i2c_dev).client)).irq) as u32));
    }
    spin_unlock_irqrestore((((&raw mut ((*(dev)).i2c_dev).irq_enabled_lock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 96
unsafe extern "C" fn i2c_irq_handler(mut irq: i32, mut dev_id: *mut core::ffi::c_void) -> u32 {
    let mut nfc_dev: *mut nfc_dev = ((dev_id) as *mut nfc_dev);
    let mut i2c_dev: *mut i2c_dev = (((&raw mut (*(nfc_dev)).i2c_dev)) as *mut i2c_dev);
    if device_may_wakeup((((&raw mut (*((*(i2c_dev)).client)).dev)) as *mut device)) {
        pm_wakeup_event((((&raw mut (*((*(i2c_dev)).client)).dev)) as *mut device), (((100 as i32)) as u32));
    }
    i2c_disable_irq(nfc_dev);
    __wake_up((((&raw mut (*(nfc_dev)).read_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (((1 as i32)) as u32);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn i2c_read(mut nfc_dev: *mut nfc_dev, mut buf: *mut u8, mut count: u64, mut timeout: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i2c_dev: *mut i2c_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_dev);
    let mut nfc_gpio: *mut platform_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_gpio);
    let mut i: u16 = 0 as u16;
    let mut disp_len: u16 = 0 as u16;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __ret__4: i32 = 0 as i32;
    let mut __wq_entry__5: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__6: i64 = 0 as i64;
    let mut __int__7: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                i2c_dev = (((&raw mut (*(nfc_dev)).i2c_dev)) as *mut i2c_dev);
                nfc_gpio = (((&raw mut ((*(nfc_dev)).configs).gpio)) as *mut platform_gpio);
                i = (0 as u16);
                disp_len = (((if ((count) > ((((4 as i32)) as u64))) { (((4 as i32)) as u64) } else { count })) as u16);
                (0 as i32);
                if ((timeout) > ((2000 as i32))) {
                    timeout = (2000 as i32);
                }
                if ((count) > ((((258 as i32)) as u64))) {
                    count = (((258 as i32)) as u64);
                }
                if (!((gpio_get_value((*(nfc_gpio)).irq)) != 0)) {
                    '__kf_loop_1: while ((1 as i32)) != 0 {
                        ret = (0 as i32);
                        if (!((*(i2c_dev)).irq_enabled)) {
                            (*(i2c_dev)).irq_enabled = ((1 as i32)) != 0;
                            enable_irq((((*((*(i2c_dev)).client)).irq) as u32));
                        }
                        if (!((gpio_get_value((*(nfc_gpio)).irq)) != 0)) {
                            if (timeout) != 0 {
                                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies(((timeout) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (!((*(i2c_dev)).irq_enabled));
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
__ret__1 = ((msecs_to_jiffies(((timeout) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (*(nfc_dev)).read_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (!((*(i2c_dev)).irq_enabled));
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
        if ({ let mut __cond__3: bool = (!((*(i2c_dev)).irq_enabled));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(nfc_dev)).read_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                                if ((ret) <= ((0 as i32))) {
                                    { {
}
_printk(((b"\x013NxpDrv: %s: timeout error\n\0".as_ptr()) as *const u8), ((b"i2c_read\0".as_ptr()) as *const u8)) };
                                    __kforge_lbl = 1; continue '__kforge_sm;
                                }
                            } else {
                                ret = { let mut __ret__4: i32 = (0 as i32);
{
    {
    }
}
if (!((!((*(i2c_dev)).irq_enabled)))) {
    __ret__4 = (({ let mut __wq_entry__5: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__6: i64 = 0 as i64;
let mut __int__7: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__6 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry__5))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int__7 = prepare_to_wait_event((((&raw mut (*(nfc_dev)).read_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__5))) as *mut wait_queue_entry), (1 as i32));
        if (!((*(i2c_dev)).irq_enabled)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__7) != 0)) {
            __ret__6 = __int__7;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (!((*(i2c_dev)).irq_enabled)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(nfc_dev)).read_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__5))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__6 }) as i32);
}
__ret__4 };
                                if (ret) != 0 {
                                    { {
}
_printk(((b"\x013NxpDrv: %s: err wakeup of wq\n\0".as_ptr()) as *const u8), ((b"i2c_read\0".as_ptr()) as *const u8)) };
                                    __kforge_lbl = 1; continue '__kforge_sm;
                                }
                            }
                        }
                        i2c_disable_irq(nfc_dev);
                        if (gpio_get_value((*(nfc_gpio)).irq)) != 0 {
                            break '__kf_loop_1;
                        }
                        if (!((*(nfc_dev)).secure_zone)) {
                            if (!((gpio_get_value((*(nfc_gpio)).ven)) != 0)) {
                                { {
}
_printk(((b"\x016NxpDrv: %s: releasing read\n\0".as_ptr()) as *const u8), ((b"i2c_read\0".as_ptr()) as *const u8)) };
                                ret = ((5 as i32)).wrapping_neg();
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                        }
                        if (*(nfc_dev)).release_read {
                            (0 as i32);
                            return (0 as i32);
                        }
                        { {
}
_printk(((b"\x014NxpDrv: %s: spurious interrupt detected\n\0".as_ptr()) as *const u8), ((b"i2c_read\0".as_ptr()) as *const u8)) };
                    }
                }
                memset(((buf) as *mut core::ffi::c_void), (0 as i32), count);
                ret = i2c_master_recv(((((*(nfc_dev)).i2c_dev).client) as *const i2c_client), buf, ((count) as i32));
                {
                    ipc_log_string((*(nfc_dev)).ipcl, ((b"%s of %zu bytes, ret %d\0".as_ptr()) as *const u8), ((b"i2c_read\0".as_ptr()) as *const u8), count, ret);
                }
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013NxpDrv: %s: returned %d\n\0".as_ptr()) as *const u8), ((b"i2c_read\0".as_ptr()) as *const u8), ret) };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                {
                    i = (0 as u16);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((disp_len) as i32)))) { break '__kf_loop_2; }
                        ipc_log_string((*(nfc_dev)).ipcl, ((b" %02x\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset((i) as isize))) as i32));
                    }
                }
                if (((((((((((*(nfc_dev)).cold_reset).rsp_pending) as i32)) != 0) && (!(((*(nfc_dev)).cold_reset).cmd_buf).is_null()))) && ((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((79 as i32)))))) && ((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*(((*(nfc_dev)).cold_reset).cmd_buf).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
                    read_cold_reset_rsp(nfc_dev, buf);
                    ((*(nfc_dev)).cold_reset).rsp_pending = ((0 as i32)) != 0;
                    __wake_up((((&raw mut ((*(nfc_dev)).cold_reset).read_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    return (0 as i32);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: err
            1 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn i2c_write(mut nfc_dev: *mut nfc_dev, mut buf: *const u8, mut count: u64, mut max_retry_cnt: i32) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut retry_cnt: i32 = 0 as i32;
    let mut i: u16 = (0 as u16);
    let mut disp_len: u16 = (((if ((count) > ((((4 as i32)) as u64))) { (((4 as i32)) as u64) } else { count })) as u16);
    let mut nfc_gpio: *mut platform_gpio = (((&raw mut ((*(nfc_dev)).configs).gpio)) as *mut platform_gpio);
    if ((count) > ((((4100 as i32)) as u64))) {
        count = (((4100 as i32)) as u64);
    }
    (0 as i32);
    {
        ipc_log_string((*(nfc_dev)).ipcl, ((b"%s sending %zu B\0".as_ptr()) as *const u8), ((b"i2c_write\0".as_ptr()) as *const u8), count);
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((disp_len) as i32)))) { break '__kf_loop_1; }
            ipc_log_string((*(nfc_dev)).ipcl, ((b" %02x\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset((i) as isize))) as i32));
        }
    }
    {
        retry_cnt = (1 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = retry_cnt; let __nv = (__old).wrapping_add(1); retry_cnt = __nv; __old }; }
            if !(((retry_cnt) <= ((5 as i32)))) { break '__kf_loop_2; }
            if (gpio_get_value((*(nfc_gpio)).irq)) != 0 {
                { {
}
_printk(((b"\x014NxpDrv: %s: irq high during write, wait\n\0".as_ptr()) as *const u8), ((b"i2c_write\0".as_ptr()) as *const u8)) };
                usleep_range((((3000 as i32)) as u64), (((3100 as i32)) as u64));
            } else {
                break '__kf_loop_2;
            }
            if ((((retry_cnt) == ((5 as i32)))) && ((gpio_get_value((*(nfc_gpio)).irq)) != 0)) {
                { {
}
_printk(((b"\x014NxpDrv: %s: allow after maximum wait\n\0".as_ptr()) as *const u8), ((b"i2c_write\0".as_ptr()) as *const u8)) };
            }
        }
    }
    {
        retry_cnt = (1 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = retry_cnt; let __nv = (__old).wrapping_add(1); retry_cnt = __nv; __old }; }
            if !(((retry_cnt) <= (max_retry_cnt))) { break '__kf_loop_3; }
            ret = i2c_master_send(((((*(nfc_dev)).i2c_dev).client) as *const i2c_client), buf, ((count) as i32));
            {
                ipc_log_string((*(nfc_dev)).ipcl, ((b"%s ret %d\0".as_ptr()) as *const u8), ((b"i2c_write\0".as_ptr()) as *const u8), ret);
            }
            if ((ret) <= ((0 as i32))) {
                { {
}
_printk(((b"\x014NxpDrv: %s: write failed ret(%d), maybe in standby\n\0".as_ptr()) as *const u8), ((b"i2c_write\0".as_ptr()) as *const u8), ret) };
                usleep_range((((3000 as i32)) as u64), (((3100 as i32)) as u64));
            } else {
                if ((((ret) as u64)) != (count)) {
                    { {
}
_printk(((b"\x013NxpDrv: %s: failed to write %d\n\0".as_ptr()) as *const u8), ((b"i2c_write\0".as_ptr()) as *const u8), ret) };
                    ret = ((5 as i32)).wrapping_neg();
                } else {
                    if ((((ret) as u64)) == (count)) {
                        break '__kf_loop_3;
                    }
                }
            }
        }
    }
    return ret;
}

// source line 270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_i2c_dev_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut offset: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut nfc_dev: *mut nfc_dev = (((*(filp)).private_data) as *mut nfc_dev);
    if (!(!(nfc_dev).is_null())) {
        { {
}
_printk(((b"\x013NxpDrv: %s: device doesn't exist anymore\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_read\0".as_ptr()) as *const u8)) };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (*(nfc_dev)).read_mutex)) as *mut mutex));
    if ((count) > ((((258 as i32)) as u64))) {
        count = (((258 as i32)) as u64);
    }
    if ((((*(filp)).f_flags) & ((((2048 as i32)) as u32)))) != 0 {
        ret = i2c_master_recv(((((*(nfc_dev)).i2c_dev).client) as *const i2c_client), (*(nfc_dev)).read_kbuf, ((count) as i32));
        (0 as i32);
    } else {
        ret = i2c_read(nfc_dev, (*(nfc_dev)).read_kbuf, count, (0 as i32));
    }
    if ((ret) > ((0 as i32))) {
        if (copy_to_user(((buf) as *mut core::ffi::c_void), (((*(nfc_dev)).read_kbuf) as *const core::ffi::c_void), ((ret) as u64))) != 0 {
            { {
}
_printk(((b"\x014NxpDrv: %s: failed to copy to user space\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_read\0".as_ptr()) as *const u8)) };
            ret = ((14 as i32)).wrapping_neg();
        }
    }
    mutex_unlock((((&raw mut (*(nfc_dev)).read_mutex)) as *mut mutex));
    return ((ret) as i64);
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_i2c_dev_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut offset: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut nfc_dev: *mut nfc_dev = (((*(filp)).private_data) as *mut nfc_dev);
    if ((count) > ((((4100 as i32)) as u64))) {
        count = (((4100 as i32)) as u64);
    }
    if (!(!(nfc_dev).is_null())) {
        { {
}
_printk(((b"\x013NxpDrv: %s: device doesn't exist anymore\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_write\0".as_ptr()) as *const u8)) };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (*(nfc_dev)).write_mutex)) as *mut mutex));
    if (copy_from_user((((*(nfc_dev)).write_kbuf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        { {
}
_printk(((b"\x013NxpDrv: %s: failed to copy from user space\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_write\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(nfc_dev)).write_mutex)) as *mut mutex));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = i2c_write(nfc_dev, (((*(nfc_dev)).write_kbuf) as *const u8), count, (1 as i32));
    mutex_unlock((((&raw mut (*(nfc_dev)).write_mutex)) as *mut mutex));
    return ((ret) as i64);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_i2c_dev_probe(mut client: *mut i2c_client) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut nfc_dev: *mut nfc_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nfc_dev);
    let mut i2c_dev: *mut i2c_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_dev);
    let mut nfc_configs: *mut platform_configs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_configs);
    let mut nfc_gpio: *mut platform_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_gpio);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__7: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        '__lbl_err_free_nfc_dev: {
            '__lbl_err_free_read_kbuf: {
                '__lbl_err_free_gpio: {
                    '__lbl_err_mutex_destroy: {
                        '__lbl_err_nfc_misc_unregister: {
                            '__lbl_err_ldo_config_failed: {
                                ret = (0 as i32);
                                nfc_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nfc_dev);
                                i2c_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_dev);
                                nfc_configs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_configs);
                                nfc_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_gpio);
                                (0 as i32);
                                nfc_dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((440u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((440u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut nfc_dev);
                                if ((nfc_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut nfc_dev))) {
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err;
                                }
                                nfc_configs = (((&raw mut (*(nfc_dev)).configs)) as *mut platform_configs);
                                nfc_gpio = (((&raw mut (*(nfc_configs)).gpio)) as *mut platform_gpio);
                                ret = nfc_parse_dt((((&raw mut (*(client)).dev)) as *mut device), nfc_configs, (0 as u8));
                                if (ret) != 0 {
                                    { {
}
_printk(((b"\x013NxpDrv: %s: failed to parse dt\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_probe\0".as_ptr()) as *const u8)) };
                                    break '__lbl_err_free_nfc_dev;
                                }
                                if (!(i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32)))) {
                                    { {
}
_printk(((b"\x013NxpDrv: %s: need I2C_FUNC_I2C\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_probe\0".as_ptr()) as *const u8)) };
                                    ret = ((19 as i32)).wrapping_neg();
                                    break '__lbl_err_free_nfc_dev;
                                }
                                (*(nfc_dev)).read_kbuf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((258 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((258 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                                if (!(!((*(nfc_dev)).read_kbuf).is_null())) {
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_free_nfc_dev;
                                }
                                (*(nfc_dev)).write_kbuf = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((((4100 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((((4100 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u8);
                                if (!(!((*(nfc_dev)).write_kbuf).is_null())) {
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_free_read_kbuf;
                                }
                                (*(nfc_dev)).interface = (0 as u8);
                                (*(nfc_dev)).nfc_state = (((2 as i32)) as u8);
                                ((*(nfc_dev)).i2c_dev).client = client;
                                i2c_dev = (((&raw mut (*(nfc_dev)).i2c_dev)) as *mut i2c_dev);
                                (*(nfc_dev)).nfc_read = Some(i2c_read);
                                (*(nfc_dev)).nfc_write = Some(i2c_write);
                                (*(nfc_dev)).nfc_enable_intr = Some(i2c_enable_irq);
                                (*(nfc_dev)).nfc_disable_intr = Some(i2c_disable_irq);
                                ret = configure_gpio((*(nfc_gpio)).irq, (4 as i32));
                                if ((ret) <= ((0 as i32))) {
                                    { {
}
_printk(((b"\x013NxpDrv: %s: unable to request nfc irq gpio [%d]\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_probe\0".as_ptr()) as *const u8), (*(nfc_gpio)).irq) };
                                    break '__lbl_err_free_gpio;
                                }
                                (*(client)).irq = ret;
                                {
                                    __init_waitqueue_head((((&raw mut (*(nfc_dev)).read_wq)) as *mut wait_queue_head), ((b"&nfc_dev->read_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                }
                                {
                                    __mutex_init((((&raw mut (*(nfc_dev)).read_mutex)) as *mut mutex), ((b"&nfc_dev->read_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
                                }
                                {
                                    __mutex_init((((&raw mut (*(nfc_dev)).write_mutex)) as *mut mutex), ((b"&nfc_dev->write_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__6))) as *mut lock_class_key));
                                }
                                {
                                    __mutex_init((((&raw mut (*(nfc_dev)).dev_ref_mutex)) as *mut mutex), ((b"&nfc_dev->dev_ref_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__7))) as *mut lock_class_key));
                                }
                                {
                                    spinlock_check((((&raw mut (*(i2c_dev)).irq_enabled_lock)) as *mut spinlock));
                                    (*((((&raw mut (*(i2c_dev)).irq_enabled_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                }
                                ret = nfc_misc_register(nfc_dev, (((&raw const (nfc_i2c_dev_fops))) as *const file_operations), (1 as i32), ((b"nq-nci\0".as_ptr()) as *mut u8), ((b"qti-nfc\0".as_ptr()) as *const u8));
                                if (ret) != 0 {
                                    { {
}
_printk(((b"\x013NxpDrv: %s: nfc_misc_register failed\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_probe\0".as_ptr()) as *const u8)) };
                                    break '__lbl_err_mutex_destroy;
                                }
                                { {
}
_printk(((b"\x016NxpDrv: %s: requesting IRQ %d\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_probe\0".as_ptr()) as *const u8), (*(client)).irq) };
                                (*(i2c_dev)).irq_enabled = ((1 as i32)) != 0;
                                ret = request_irq((((*(client)).irq) as u32), Some(i2c_irq_handler), (((4 as i32)) as u64), (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8), ((nfc_dev) as *mut core::ffi::c_void));
                                if (ret) != 0 {
                                    { {
}
_printk(((b"\x013NxpDrv: %s: request_irq failed\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_probe\0".as_ptr()) as *const u8)) };
                                    break '__lbl_err_nfc_misc_unregister;
                                }
                                i2c_disable_irq(nfc_dev);
                                ret = nfc_ldo_config((((&raw mut (*(client)).dev)) as *mut device), nfc_dev);
                                if (ret) != 0 {
                                    { {
}
_printk(((b"\x013NxpDrv: LDO config failed\n\0".as_ptr()) as *const u8)) };
                                    break '__lbl_err_ldo_config_failed;
                                }
                                (*(nfc_dev)).secure_zone = ((0 as i32)) != 0;
                                nfc_post_init(nfc_dev);
                                device_init_wakeup((((&raw mut (*(client)).dev)) as *mut device), ((1 as i32)) != 0);
                                i2c_set_clientdata(client, ((nfc_dev) as *mut core::ffi::c_void));
                                (*(i2c_dev)).irq_wake_up = ((0 as i32)) != 0;
                                (*(nfc_dev)).is_ese_session_active = ((0 as i32)) != 0;
                                { {
}
_printk(((b"\x016NxpDrv: %s: probing nfc i2c success\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_probe\0".as_ptr()) as *const u8)) };
                                return (0 as i32);
                            } // label: err_ldo_config_failed
                            free_irq((((*(client)).irq) as u32), ((nfc_dev) as *mut core::ffi::c_void));
                        } // label: err_nfc_misc_unregister
                        nfc_misc_unregister(nfc_dev, (1 as i32));
                    } // label: err_mutex_destroy
                    mutex_destroy((((&raw mut (*(nfc_dev)).dev_ref_mutex)) as *mut mutex));
                    mutex_destroy((((&raw mut (*(nfc_dev)).read_mutex)) as *mut mutex));
                    mutex_destroy((((&raw mut (*(nfc_dev)).write_mutex)) as *mut mutex));
                } // label: err_free_gpio
                gpio_free_all(nfc_dev);
                kfree((((*(nfc_dev)).write_kbuf) as *const core::ffi::c_void));
            } // label: err_free_read_kbuf
            kfree((((*(nfc_dev)).read_kbuf) as *const core::ffi::c_void));
        } // label: err_free_nfc_dev
        kfree(((nfc_dev) as *const core::ffi::c_void));
    } // label: err
    { {
}
_printk(((b"\x013NxpDrv: %s: probing not successful, check hardware\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_probe\0".as_ptr()) as *const u8)) };
    return ret;
    0 as i32
}

// source line 474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_i2c_dev_remove(mut client: *mut i2c_client) {
    let mut nfc_dev: *mut nfc_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nfc_dev);
    { {
}
_printk(((b"\x016NxpDrv: %s: remove device\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_remove\0".as_ptr()) as *const u8)) };
    nfc_dev = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut nfc_dev);
    if (!(!(nfc_dev).is_null())) {
        { {
}
_printk(((b"\x013NxpDrv: %s: device doesn't exist anymore\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_remove\0".as_ptr()) as *const u8)) };
    }
    if (((*(nfc_dev)).dev_ref_count) > ((0 as u32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: device already in use\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_remove\0".as_ptr()) as *const u8)) };
    }
    gpio_set_value((((*(nfc_dev)).configs).gpio).ven, (0 as i32));
    usleep_range((((10000 as i32)) as u64), (((10100 as i32)) as u64));
    if !((*(nfc_dev)).reg).is_null() {
        nfc_ldo_unvote(nfc_dev);
        regulator_put((*(nfc_dev)).reg);
    }
    device_init_wakeup((((&raw mut (*(client)).dev)) as *mut device), ((0 as i32)) != 0);
    free_irq((((*(client)).irq) as u32), ((nfc_dev) as *mut core::ffi::c_void));
    nfc_misc_unregister(nfc_dev, (1 as i32));
    mutex_destroy((((&raw mut (*(nfc_dev)).dev_ref_mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (*(nfc_dev)).read_mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (*(nfc_dev)).write_mutex)) as *mut mutex));
    gpio_free_all(nfc_dev);
    kfree((((*(nfc_dev)).read_kbuf) as *const core::ffi::c_void));
    kfree((((*(nfc_dev)).write_kbuf) as *const core::ffi::c_void));
    kfree(((nfc_dev) as *const core::ffi::c_void));
}

// source line 519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_i2c_dev_suspend(mut device: *mut device) -> i32 {
    let mut client: *mut i2c_client = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
    let mut nfc_dev: *mut nfc_dev = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut nfc_dev);
    let mut i2c_dev: *mut i2c_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_dev);
    if (!(!(nfc_dev).is_null())) {
        { {
}
_printk(((b"\x013NxpDrv: %s: device doesn't exist anymore\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_suspend\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    i2c_dev = (((&raw mut (*(nfc_dev)).i2c_dev)) as *mut i2c_dev);
    {
        ipc_log_string((*(nfc_dev)).ipcl, ((b"%s: irq_enabled = %d\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_suspend\0".as_ptr()) as *const u8), (((*(i2c_dev)).irq_enabled) as i32));
    }
    if (((((device_may_wakeup((((&raw mut (*(client)).dev)) as *mut device))) as i32)) != 0) && (((((*(i2c_dev)).irq_enabled) as i32)) != 0)) {
        if (!((enable_irq_wake((((*(client)).irq) as u32))) != 0)) {
            (*(i2c_dev)).irq_wake_up = ((1 as i32)) != 0;
        }
    }
    (0 as i32);
    return (0 as i32);
}

// source line 541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_i2c_dev_resume(mut device: *mut device) -> i32 {
    let mut client: *mut i2c_client = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
    let mut nfc_dev: *mut nfc_dev = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut nfc_dev);
    let mut i2c_dev: *mut i2c_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_dev);
    if (!(!(nfc_dev).is_null())) {
        { {
}
_printk(((b"\x013NxpDrv: %s: device doesn't exist anymore\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_resume\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    i2c_dev = (((&raw mut (*(nfc_dev)).i2c_dev)) as *mut i2c_dev);
    {
        ipc_log_string((*(nfc_dev)).ipcl, ((b"%s: irq_wake_up = %d\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_resume\0".as_ptr()) as *const u8), (((*(i2c_dev)).irq_wake_up) as i32));
    }
    if (((((device_may_wakeup((((&raw mut (*(client)).dev)) as *mut device))) as i32)) != 0) && (((((*(i2c_dev)).irq_wake_up) as i32)) != 0)) {
        if (!((disable_irq_wake((((*(client)).irq) as u32))) != 0)) {
            (*(i2c_dev)).irq_wake_up = ((0 as i32)) != 0;
        }
    }
    (0 as i32);
    return (0 as i32);
}

// source line 590
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn nfc_i2c_dev_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016NxpDrv: %s: Loading NXP NFC I2C driver\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_init\0".as_ptr()) as *const u8)) };
    ret = i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (nfc_i2c_dev_driver))) as *mut i2c_driver));
    if ((ret) != ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: NFC I2C add driver error ret %d\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_init\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 603
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn nfc_i2c_dev_exit() {
    { {
}
_printk(((b"\x016NxpDrv: %s: Unloading NXP NFC I2C driver\n\0".as_ptr()) as *const u8), ((b"nfc_i2c_dev_exit\0".as_ptr()) as *const u8)) };
    i2c_del_driver((((&raw mut (nfc_i2c_dev_driver))) as *mut i2c_driver));
}

