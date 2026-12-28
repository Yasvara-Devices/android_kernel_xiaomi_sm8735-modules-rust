// ===========================================================================
// LAYER 1: Module Core Logic — spf_core
// Source: qcom/opensource/audio-kernel/dsp/spf-core.c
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
    pub static mut spf_core_priv: *mut spf_core_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spf_core_private);
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static spf_core_device_id: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 102u8;
__init[0].compatible[8] = 95u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 111u8;
__init[0].compatible[11] = 114u8;
__init[0].compatible[12] = 101u8;
__init } };
    pub static mut qcom_spf_core_driver: gpr_driver = unsafe { { let mut __init: gpr_driver = core::mem::zeroed();
__init.probe = Some(spf_core_probe);
__init.remove = Some(spf_core_exit);
__init.callback = Some(spf_core_callback);
__init.driver.name = ((b"qcom-spf_core\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (spf_core_device_id))) as *const of_device_id);
__init } };
    pub static spf_core_of_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 102u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 111u8;
__init[0].compatible[11] = 114u8;
__init[0].compatible[12] = 101u8;
__init[0].compatible[13] = 45u8;
__init[0].compatible[14] = 112u8;
__init[0].compatible[15] = 108u8;
__init[0].compatible[16] = 97u8;
__init[0].compatible[17] = 116u8;
__init[0].compatible[18] = 102u8;
__init[0].compatible[19] = 111u8;
__init[0].compatible[20] = 114u8;
__init[0].compatible[21] = 109u8;
__init } };
    pub static mut spf_core_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(spf_core_platform_driver_probe);
__init.remove = Some(spf_core_platform_driver_remove);
__init.driver.name = ((b"spf-core-platform\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (spf_core_of_match))) as *const of_device_id);
__init } };
}
use __globals::spf_core_priv;
use __globals::spf_core_device_id;
use __globals::qcom_spf_core_driver;
use __globals::spf_core_of_match;
use __globals::spf_core_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_spf_core_dlkm__of__spf_core_device_id\n.set __mod_device_table__kmod_spf_core_dlkm__of__spf_core_device_id, spf_core_device_id\n.type __mod_device_table__kmod_spf_core_dlkm__of__spf_core_device_id, %object\n.size __mod_device_table__kmod_spf_core_dlkm__of__spf_core_device_id, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, spf_core_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, spf_core_driver_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_spf_core_is_apm_ready: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad spf_core_is_apm_ready ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_spf_core_apm_close_all: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad spf_core_apm_close_all ; .previous");

// source line 73
unsafe extern "C" fn spf_core_callback(mut adev: *mut gpr_device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut core: *mut spf_core = ((dev_get_drvdata((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device))) as *mut spf_core);
    let mut spf_status_rsp: *mut apm_cmd_rsp_get_spf_status_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut apm_cmd_rsp_get_spf_status_t);
    let mut basic_rsp: *mut spf_cmd_basic_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spf_cmd_basic_rsp);
    let mut hdr: *mut gpr_hdr = ((data) as *mut gpr_hdr);
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"spf_core_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_info((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device), ((b"%s: Payload %x\0".as_ptr()) as *const u8), ((b"spf_core_callback\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(hdr)).opcode)) as *const u32));
 };
        }
    }
    match ((core::ptr::read_unaligned(((&raw mut (*(hdr)).opcode)) as *const u32)) as i128) {
        33558533 => '__kf_sw_1: {
            basic_rsp = (((((data) as *mut u8)).wrapping_offset((((((((core::ptr::read_unaligned(((&raw mut (*(((data) as *mut gpr_hdr))).header)) as *const u32)) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) << (((2 as i32)) as u32))) as isize)) as *mut spf_cmd_basic_rsp);
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"spf_core_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_info((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device), ((b"%s: op %x status %d\0".as_ptr()) as *const u8), ((b"spf_core_callback\0".as_ptr()) as *const u8), (*(basic_rsp)).opcode, (*(basic_rsp)).status);
 };
                }
            }
            if (((*(basic_rsp)).opcode) == ((((16781331 as i32)) as u32))) {
                (*(core)).status = (*(basic_rsp)).status;
            } else {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"spf_core_callback\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device), ((b"%s: Failed response received\0".as_ptr()) as *const u8), ((b"spf_core_callback\0".as_ptr()) as *const u8));
 };
                    }
                }
            }
            (*(core)).resp_received = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        33558535 => '__kf_sw_1: {
            spf_status_rsp = (((((data) as *mut u8)).wrapping_offset((((((((core::ptr::read_unaligned(((&raw mut (*(((data) as *mut gpr_hdr))).header)) as *const u32)) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) << (((2 as i32)) as u32))) as isize)) as *mut apm_cmd_rsp_get_spf_status_t);
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"spf_core_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_info((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device), ((b"%s: sucess response received\0".as_ptr()) as *const u8), ((b"spf_core_callback\0".as_ptr()) as *const u8));
 };
                }
            }
            (*(core)).status = (((*(spf_status_rsp)).status) as i32);
            (*(core)).resp_received = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"spf_core_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device), ((b"Message ID from apm: 0x%x\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(hdr)).opcode)) as *const u32));
 };
                }
            }
            break '__kf_sw_1;
        },
    }
    if (*(core)).resp_received {
        __wake_up((((&raw mut (*(core)).wait)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 117
unsafe extern "C" fn __spf_core_is_apm_ready(mut core: *mut spf_core) -> bool {
    let mut adev: *mut gpr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_device);
    let mut pkt: gpr_pkt = core::mem::zeroed::<gpr_pkt>();
    let mut rc: i32 = 0 as i32;
    let mut ret: bool = false;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                adev = (*(core)).adev;
                ret = ((0 as i32)) != 0;
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).header)) as *mut u32, (((6240 as u64)) as u32));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).dst_port)) as *mut u32, (((1 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).src_port)) as *mut u32, (((3 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).dst_domain_id)) as *mut u8, (((2 as i32)) as u8));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).src_domain_id)) as *mut u8, (((3 as i32)) as u8));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).opcode)) as *mut u32, (((16781345 as i32)) as u32));
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__spf_core_is_apm_ready\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(spf_core_priv)).dev) as *const device), ((b"%s: send_command ret\n\0".as_ptr()) as *const u8), ((b"__spf_core_is_apm_ready\0".as_ptr()) as *const u8));
 };
                    }
                }
                rc = gpr_send_pkt(adev, (((&raw mut (pkt))) as *mut gpr_pkt));
                if ((rc) < ((0 as i32))) {
                    ret = ((0 as i32)) != 0;
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                rc = (({ let mut __ret: i64 = ((msecs_to_jiffies((((1000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (*(core)).resp_received;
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
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(core)).wait)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = (*(core)).resp_received;
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (*(core)).resp_received;
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(core)).wait)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                {  };
                if ((((rc) > ((0 as i32)))) && (((((*(core)).resp_received) as i32)) != 0)) {
                    ret = ((*(core)).status) != 0;
                } else {
                    {
                        if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"__spf_core_is_apm_ready\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(spf_core_priv)).dev) as *const device), ((b"%s: command timedout, ret\n\0".as_ptr()) as *const u8), ((b"__spf_core_is_apm_ready\0".as_ptr()) as *const u8));
 };
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: done
            1 => {
                (*(core)).resp_received = ((0 as i32)) != 0;
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spf_core_is_apm_ready(mut timeout_ms: i32) -> bool {
    let mut timeout: u64 = 0 as u64;
    let mut ret: bool = false;
    let mut core: *mut spf_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spf_core);
    '__lbl_done: {
        ret = ((0 as i32)) != 0;
        if (!(!(spf_core_priv).is_null())) {
            return ret;
        }
        mutex_lock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
        core = (*(spf_core_priv)).spf_core_drv;
        if (!(!(core).is_null())) {
            break '__lbl_done;
        }
        timeout = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(((timeout_ms) as u32))));
        mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
        {
            '__kf_loop_1: loop {
                if __spf_core_is_apm_ready(core) {
                    ret = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
                if (!((timeout_ms) != 0)) {
                    break '__kf_loop_1;
                }
                usleep_range((((50000 as i32)) as u64), (((50050 as i32)) as u64));
                if (!(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub(timeout))) as i64)) < ((0 as i64))))))) {
                    ret = ((0 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    } // label: done
    mutex_unlock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
    return ret;
    false
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spf_core_apm_close_all() {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut spf_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spf_core);
    let mut pkt: gpr_pkt = core::mem::zeroed::<gpr_pkt>();
    let mut adev: *mut gpr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_device);
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__2: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__3: bool = false;
    let mut __cond__4: bool = false;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                adev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_device);
                if (!(!(spf_core_priv).is_null())) {
                    return;
                }
                mutex_lock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
                core = (*(spf_core_priv)).spf_core_drv;
                if (!(!(core).is_null())) {
                    mutex_unlock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
                    return;
                }
                mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                adev = (*(core)).adev;
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).header)) as *mut u32, (((6240 as u64)) as u32));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).dst_port)) as *mut u32, (((1 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).src_port)) as *mut u32, (((3 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).dst_domain_id)) as *mut u8, (((2 as i32)) as u8));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).src_domain_id)) as *mut u8, (((3 as i32)) as u8));
                core::ptr::write_unaligned(((&raw mut ((pkt).hdr).opcode)) as *mut u32, (((16781331 as i32)) as u32));
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_info((((*(spf_core_priv)).dev) as *const device), ((b"%s: send_command \n\0".as_ptr()) as *const u8), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8));
 };
                    }
                }
                rc = gpr_send_pkt(adev, (((&raw mut (pkt))) as *mut gpr_pkt));
                if ((rc) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(spf_core_priv)).dev) as *const device), ((b"%s: send_pkt_failed %d\n\0".as_ptr()) as *const u8), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                rc = (({ let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (*(core)).resp_received;
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__2: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__3: bool = false;
let mut __cond__4: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__2 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(core)).wait)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__3: bool = (*(core)).resp_received;
if (((((__cond__3) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__2 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__2 = schedule_timeout(__ret__2);
        if ({ let mut __cond__4: bool = (*(core)).resp_received;
if (((((__cond__4) as i32)) != 0) && ((!((__ret__2) != 0)))) {
    __ret__2 = (((1 as i32)) as i64);
}
(((((((__cond__4) as i32)) != 0) || ((!((__ret__2) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(core)).wait)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__2 };
}
__ret }) as i32);
                {
                    if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_info((((*(spf_core_priv)).dev) as *const device), ((b"%s: wait event unblocked \n\0".as_ptr()) as *const u8), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8));
 };
                    }
                }
                if ((((rc) > ((0 as i32)))) && (((((*(core)).resp_received) as i32)) != 0)) {
                    if (((*(core)).status) != ((0 as i32))) {
                        if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(spf_core_priv)).dev) as *const device), ((b"%s, cmd failed status %d\0".as_ptr()) as *const u8), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8), (*(core)).status);
 };
                        }
                    }
                } else {
                    {
                        if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(spf_core_priv)).dev) as *const device), ((b"%s: command timedout, ret\n\0".as_ptr()) as *const u8), ((b"spf_core_apm_close_all\0".as_ptr()) as *const u8));
 };
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: done
            1 => {
                (*(core)).resp_received = ((0 as i32)) != 0;
                mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                mutex_unlock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
                return;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 280
unsafe extern "C" fn spf_core_probe(mut adev: *mut gpr_device) -> i32 {
    let mut core: *mut spf_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spf_core);
    { {
}
_printk(((b"\x013%s\0".as_ptr()) as *const u8), ((b"spf_core_probe\0".as_ptr()) as *const u8)) };
    if (!(!(spf_core_priv).is_null())) {
        { {
}
_printk(((b"\x013%s: spf_core platform probe not yet done\n\0".as_ptr()) as *const u8), ((b"spf_core_probe\0".as_ptr()) as *const u8)) };
        return ((517 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
    core = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut spf_core);
    if (!(!(core).is_null())) {
        mutex_unlock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
        return ((12 as i32)).wrapping_neg();
    }
    dev_set_drvdata((((&raw mut (*(adev)).dev)) as *mut device), ((core) as *mut core::ffi::c_void));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(core)).lock)) as *mut mutex), ((b"&core->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(core)).adev = adev;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(core)).wait)) as *mut wait_queue_head), ((b"&core->wait\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(spf_core_priv)).spf_core_drv = core;
    if (*(spf_core_priv)).is_initial_boot {
        schedule_work((((&raw mut (*(spf_core_priv)).add_chld_dev_work)) as *mut work_struct));
    }
    mutex_unlock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 308
unsafe extern "C" fn spf_core_exit(mut adev: *mut gpr_device) -> i32 {
    let mut core: *mut spf_core = ((dev_get_drvdata((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device))) as *mut spf_core);
    if (!(!(spf_core_priv).is_null())) {
        { {
}
_printk(((b"\x013%s: spf_core platform probe not yet done\n\0".as_ptr()) as *const u8), ((b"spf_core_exit\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
    (*(spf_core_priv)).spf_core_drv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spf_core);
    kfree(((core) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 338
unsafe extern "C" fn spf_core_add_child_devices(mut work: *mut work_struct) {
    let mut ret: i32 = 0 as i32;
    { {
}
_printk(((b"\x013%s:enumarate machine driver\n\0".as_ptr()) as *const u8), ((b"spf_core_add_child_devices\0".as_ptr()) as *const u8)) };
    if spf_core_is_apm_ready((300000 as i32)) {
        { {
}
_dev_err((((*(spf_core_priv)).dev) as *const device), ((b"%s: apm is up\n\0".as_ptr()) as *const u8), ((b"spf_core_add_child_devices\0".as_ptr()) as *const u8));
 };
    } else {
        { {
}
_dev_err((((*(spf_core_priv)).dev) as *const device), ((b"%s: apm is not up\n\0".as_ptr()) as *const u8), ((b"spf_core_add_child_devices\0".as_ptr()) as *const u8));
 };
        return;
    }
    ret = of_platform_populate((*((*(spf_core_priv)).dev)).of_node, (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id), (core::ptr::null_mut::<core::ffi::c_void>() as *const of_dev_auxdata), (*(spf_core_priv)).dev);
    if (ret) != 0 {
        { {
}
_dev_err((((*(spf_core_priv)).dev) as *const device), ((b"%s: failed to add child nodes, ret=%d\n\0".as_ptr()) as *const u8), ((b"spf_core_add_child_devices\0".as_ptr()) as *const u8), ret);
 };
    }
    (*(spf_core_priv)).is_initial_boot = ((0 as i32)) != 0;
}

// source line 362
unsafe extern "C" fn spf_core_platform_driver_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x013%s\0".as_ptr()) as *const u8), ((b"spf_core_platform_driver_probe\0".as_ptr()) as *const u8)) };
    spf_core_priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (80u64), (3264 as u32))) as *mut spf_core_private);
    if (!(!(spf_core_priv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(spf_core_priv)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(spf_core_priv)).lock)) as *mut mutex), ((b"&spf_core_priv->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(spf_core_priv)).add_chld_dev_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(spf_core_priv)).add_chld_dev_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(spf_core_priv)).add_chld_dev_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(spf_core_priv)).add_chld_dev_work)) as *mut work_struct))).func = Some(spf_core_add_child_devices);
        }
    }
    (*(spf_core_priv)).is_initial_boot = ((1 as i32)) != 0;
    ret = __gpr_driver_register((((&raw mut (qcom_spf_core_driver))) as *mut gpr_driver), (((&raw mut (__this_module))) as *mut module));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: gpr driver register failed = %d\n\0".as_ptr()) as *const u8), ((b"spf_core_platform_driver_probe\0".as_ptr()) as *const u8), ret) };
        ret = (0 as i32);
    }
    digital_cdc_rsc_mgr_init();
    return ret;
}

// source line 398
unsafe extern "C" fn spf_core_platform_driver_remove(mut pdev: *mut platform_device) {
    gpr_driver_unregister((((&raw mut (qcom_spf_core_driver))) as *mut gpr_driver));
    spf_core_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spf_core_private);
    digital_cdc_rsc_mgr_exit();
}

// source line 157
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn spf_core_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (spf_core_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"spf_core_dlkm\0".as_ptr()) as *const u8));
}

// source line 165
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn spf_core_driver_exit() {
    platform_driver_unregister((((&raw mut (spf_core_driver))) as *mut platform_driver));
}

