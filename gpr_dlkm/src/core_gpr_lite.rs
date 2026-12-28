// ===========================================================================
// LAYER 1: Module Core Logic — gpr_lite
// Source: qcom/opensource/audio-kernel/ipc/gpr-lite.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut q6: gpr_q6 = unsafe { core::mem::zeroed() };
    pub static mut gpr_priv: *mut gpr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr);
    pub static gpr_ssr_ops: snd_event_ops = unsafe { { let mut __init: snd_event_ops = core::mem::zeroed();
__init.disable = Some(gpr_ssr_disable);
__init } };
    pub static mut adsp_service_nb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(gpr_notifier_service_cb);
__init.priority = (0 as i32);
__init } };
    pub static mut modem_service_nb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(gpr_notifier_service_cb);
__init.priority = (0 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut gprbus: bus_type = unsafe { { let mut __init: bus_type = core::mem::zeroed();
__init.name = ((b"gprbus\0".as_ptr()) as *const u8);
__init.r#match = Some(gpr_device_match);
__init.probe = Some(gpr_device_probe);
__init.uevent = Some(gpr_uevent);
__init.remove = Some(gpr_device_remove);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static gpr_of_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 103u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 114u8;
__init } };
    pub static mut gpr_driver: rpmsg_driver = unsafe { { let mut __init: rpmsg_driver = core::mem::zeroed();
__init.probe = Some(gpr_probe);
__init.remove = Some(gpr_remove);
__init.callback = Some(gpr_callback);
__init.drv.name = ((b"qcom,gpr\0".as_ptr()) as *const u8);
__init.drv.of_match_table = (((&raw const (gpr_of_match))) as *const of_device_id);
__init } };
}
use __globals::q6;
use __globals::gpr_priv;
use __globals::gpr_ssr_ops;
use __globals::adsp_service_nb;
use __globals::modem_service_nb;
pub use __globals::gprbus;
use __globals::gpr_of_match;
use __globals::gpr_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_gpr_dlkm__of__gpr_of_match\n.set __mod_device_table__kmod_gpr_dlkm__of__gpr_of_match, gpr_of_match\n.type __mod_device_table__kmod_gpr_dlkm__of__gpr_of_match, %object\n.size __mod_device_table__kmod_gpr_dlkm__of__gpr_of_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, gpr_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, gpr_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gpr_get_q6_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gpr_get_q6_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gpr_get_modem_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gpr_get_modem_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gpr_send_pkt: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gpr_send_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gpr_set_modem_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gpr_set_modem_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gpr_set_q6_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gpr_set_q6_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gprbus: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gprbus ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___gpr_driver_register: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __gpr_driver_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gpr_driver_unregister: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gpr_driver_unregister ; .previous");

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpr_get_q6_state() -> u32 {
    return ((atomic_read((((((&raw mut (q6).q6_state)) as *mut atomic_t)) as *const atomic_t))) as u32);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpr_get_modem_state() -> u32 {
    return ((atomic_read((((((&raw mut (q6).modem_state)) as *mut atomic_t)) as *const atomic_t))) as u32);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpr_subsys_notif_register(mut client_name: *mut u8, mut domain: i32, mut nb: *mut notifier_block) {
    let mut ret: i32 = audio_notifier_register(client_name, domain, nb);
    if ((ret) < ((0 as i32))) {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_subsys_notif_register\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(gpr_priv)).dev) as *const device), ((b"%s: Audio notifier register failed for domain %d ret = %d\n\0".as_ptr()) as *const u8), ((b"gpr_subsys_notif_register\0".as_ptr()) as *const u8), domain, ret);
 };
        }
    }
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpr_subsys_notif_deregister(mut client_name: *mut u8) {
    let mut ret: i32 = audio_notifier_deregister(client_name);
    if ((ret) < ((0 as i32))) {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_subsys_notif_deregister\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(gpr_priv)).dev) as *const device), ((b"%s: Audio notifier de-register failed for client %s\n\0".as_ptr()) as *const u8), ((b"gpr_subsys_notif_deregister\0".as_ptr()) as *const u8), client_name);
 };
        }
    }
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpr_send_pkt(mut adev: *mut gpr_device, mut pkt: *mut gpr_pkt) -> i32 {
    let mut gpr: *mut gpr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr);
    let mut hdr: *mut gpr_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_hdr);
    let mut flags: u64 = 0 as u64;
    let mut pkt_size: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if ((gpr_get_q6_state()) == ((0 as u32))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_send_pkt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: q6 state is down\n\0".as_ptr()) as *const u8), ((b"gpr_send_pkt\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(adev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_send_pkt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: enter pointer adev[%pK] \n\0".as_ptr()) as *const u8), ((b"gpr_send_pkt\0".as_ptr()) as *const u8), adev) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(((*(adev)).dev).parent).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_send_pkt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: enter pointer adev->dev.parent[%pK] \n\0".as_ptr()) as *const u8), ((b"gpr_send_pkt\0".as_ptr()) as *const u8), ((*(adev)).dev).parent) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    gpr = ((dev_get_drvdata(((((*(adev)).dev).parent) as *const device))) as *mut gpr);
    if (!(!(gpr).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_send_pkt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Failed to get gpr dev pointer : gpr[%pK] \n\0".as_ptr()) as *const u8), ((b"gpr_send_pkt\0".as_ptr()) as *const u8), gpr) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(adev)).domain_id) as i32)) == ((2 as i32)))) && (((gpr_get_q6_state()) != ((((2 as i32)) as u32))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_send_pkt\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(gpr)).dev) as *const device), ((b"%s: Still Dsp is not Up\n\0".as_ptr()) as *const u8), ((b"gpr_send_pkt\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((102 as i32)).wrapping_neg();
    } else {
        if (((((((*(adev)).domain_id) as i32)) == ((1 as i32)))) && (((gpr_get_modem_state()) == ((0 as u32))))) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_send_pkt\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(gpr)).dev) as *const device), ((b"%s: Still Modem is not Up\n\0".as_ptr()) as *const u8), ((b"gpr_send_pkt\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((102 as i32)).wrapping_neg();
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(adev)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    hdr = (((&raw mut (*(pkt)).hdr)) as *mut gpr_hdr);
    core::ptr::write_unaligned(((&raw mut (*(hdr)).dst_domain_id)) as *mut u8, (((*(adev)).domain_id) as u8));
    pkt_size = ((((core::ptr::read_unaligned(((&raw mut (*(hdr)).header)) as *const u32)) & ((4294967040 as u32)))) >> (((8 as i32)) as u32));
    {  };
    ret = rpmsg_trysend((*(gpr)).ch, ((pkt) as *const core::ffi::c_void), ((pkt_size) as i32));
    spin_unlock_irqrestore((((&raw mut (*(adev)).lock)) as *mut spinlock), flags);
    return (((if (ret) != 0 { ((ret) as u32) } else { pkt_size })) as i32);
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpr_set_modem_state(mut state: u32) {
    atomic_set((((&raw mut (q6).modem_state)) as *mut atomic_t), ((state) as i32));
}

// source line 162
unsafe extern "C" fn gpr_modem_down(mut opcode: u64) {
    gpr_set_modem_state((0 as u32));
}

// source line 168
unsafe extern "C" fn gpr_modem_up() {
}

// source line 177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpr_set_q6_state(mut state: u32) -> i32 {
    {  };
    if ((((state) < ((0 as u32)))) || (((state) > ((((2 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    atomic_set((((&raw mut (q6).q6_state)) as *mut atomic_t), ((state) as i32));
    return (0 as i32);
}

// source line 187
unsafe extern "C" fn gpr_ssr_disable(mut dev: *mut device, mut data: *mut core::ffi::c_void) {
    gpr_set_q6_state((0 as u32));
}

// source line 196
unsafe extern "C" fn gpr_adsp_down(mut opcode: u64) {
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_adsp_down\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_info((((*(gpr_priv)).dev) as *const device), ((b"%s: Q6 is Down\n\0".as_ptr()) as *const u8), ((b"gpr_adsp_down\0".as_ptr()) as *const u8));
 };
        }
    }
    gpr_set_q6_state((0 as u32));
    snd_event_notify((*(gpr_priv)).dev, (0 as u32));
}

// source line 203
unsafe extern "C" fn gpr_adsp_up() {
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_adsp_up\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_info((((*(gpr_priv)).dev) as *const device), ((b"%s: Q6 is Up\n\0".as_ptr()) as *const u8), ((b"gpr_adsp_up\0".as_ptr()) as *const u8));
 };
        }
    }
    gpr_set_q6_state((((2 as i32)) as u32));
    snd_event_notify((*(gpr_priv)).dev, (((1 as i32)) as u32));
}

// source line 210
unsafe extern "C" fn gpr_notifier_service_cb(mut this: *mut notifier_block, mut opcode: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cb_data: *mut audio_notifier_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_notifier_cb_data);
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        cb_data = ((data) as *mut audio_notifier_cb_data);
        if ((cb_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_notifier_cb_data))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_notifier_service_cb\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(gpr_priv)).dev) as *const device), ((b"%s: Callback data is NULL!\n\0".as_ptr()) as *const u8), ((b"gpr_notifier_service_cb\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__lbl_done;
        }
        {  };
        match ((opcode) as i128) {
            0 => '__kf_sw_1: {
                spin_lock((((&raw mut (*(gpr_priv)).gpr_lock)) as *mut spinlock));
                if (*(gpr_priv)).is_initial_boot {
                    spin_unlock((((&raw mut (*(gpr_priv)).gpr_lock)) as *mut spinlock));
                    break '__kf_sw_1;
                }
                spin_unlock((((&raw mut (*(gpr_priv)).gpr_lock)) as *mut spinlock));
                if (((*(cb_data)).domain) == ((1 as i32))) {
                    gpr_modem_down(opcode);
                } else {
                    gpr_adsp_down(opcode);
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if (((*(cb_data)).domain) == ((1 as i32))) {
                    gpr_modem_up();
                } else {
                    gpr_adsp_up();
                }
                spin_lock((((&raw mut (*(gpr_priv)).gpr_lock)) as *mut spinlock));
                (*(gpr_priv)).is_initial_boot = ((0 as i32)) != 0;
                spin_unlock((((&raw mut (*(gpr_priv)).gpr_lock)) as *mut spinlock));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: done
    return (1 as i32);
    0 as i32
}

// source line 269
unsafe extern "C" fn gpr_dev_release(mut dev: *mut device) {
    let mut adev: *mut gpr_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_device) };
    kfree(((adev) as *const core::ffi::c_void));
}

// source line 276
unsafe extern "C" fn gpr_callback(mut rpdev: *mut rpmsg_device, mut buf: *mut core::ffi::c_void, mut len: i32, mut r#priv: *mut core::ffi::c_void, mut addr: u32) -> i32 {
    let mut gpr: *mut gpr = ((dev_get_drvdata((((((&raw mut (*(rpdev)).dev)) as *mut device)) as *const device))) as *mut gpr);
    let mut hdr_size: u16 = 0 as u16;
    let mut pkt_size: u16 = 0 as u16;
    let mut svc_id: u16 = 0 as u16;
    let mut svc: *mut gpr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_device);
    let mut adrv: *mut gpr_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_driver);
    let mut hdr: *mut gpr_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_hdr);
    let mut flags: u64 = 0 as u64;
    if ((((len) as u64)) < ((24u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(gpr)).dev) as *const device), ((b"GPR: Improper gpr pkt received:%p %d\n\0".as_ptr()) as *const u8), buf, len);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    hdr = ((buf) as *mut gpr_hdr);
    hdr_size = ((((((((core::ptr::read_unaligned(((&raw mut (*(hdr)).header)) as *const u32)) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) << (((2 as i32)) as u32))) as u16);
    if ((((hdr_size) as u64)) < ((24u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(gpr)).dev) as *const device), ((b"GPR: Wrong hdr size:%d\n\0".as_ptr()) as *const u8), ((hdr_size) as i32));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pkt_size = ((((((core::ptr::read_unaligned(((&raw mut (*(hdr)).header)) as *const u32)) & ((4294967040 as u32)))) >> (((8 as i32)) as u32))) as u16);
    {  };
    if ((((((pkt_size) as u64)) < ((24u64)))) || (((((pkt_size) as i32)) != (len)))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(gpr)).dev) as *const device), ((b"GPR: Wrong packet size\n\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).opcode)) as *const u32)) == ((((50335744 as i32)) as u32))) {
        {  };
        pm_wakeup_ws_event((*(gpr_priv)).wsource, (((200 as i32)) as u32), ((1 as i32)) != 0);
    }
    svc_id = ((core::ptr::read_unaligned(((&raw mut (*(hdr)).dst_port)) as *const u32)) as u16);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(gpr)).svcs_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    svc = ((idr_find((((((&raw mut (*(gpr)).svcs_idr)) as *mut idr)) as *const idr), ((svc_id) as u64))) as *mut gpr_device);
    if ((!(svc).is_null()) && (!(((*(svc)).dev).driver).is_null())) {
        adrv = { {
}
(((((((((*(svc)).dev).driver) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_driver) };
    } else {
        svc = ((idr_find((((((&raw mut (*(gpr)).svcs_idr)) as *mut idr)) as *const idr), (((23 as i32)) as u64))) as *mut gpr_device);
        if ((!(svc).is_null()) && (!(((*(svc)).dev).driver).is_null())) {
            adrv = { {
}
(((((((((*(svc)).dev).driver) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_driver) };
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(gpr)).svcs_lock)) as *mut spinlock), flags);
    if (!(!(adrv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(gpr)).dev) as *const device), ((b"GPR: service is not registered\n\0".as_ptr()) as *const u8));
 };
            }
        }
        if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).opcode)) as *const u32)) == ((((50335744 as i32)) as u32))) {
            __pm_relax((*(gpr_priv)).wsource);
        }
        return ((22 as i32)).wrapping_neg();
    }
    (((*(adrv)).callback).unwrap_unchecked())(svc, buf);
    return (0 as i32);
}

// source line 348
unsafe extern "C" fn gpr_device_match(mut dev: *mut device, mut drv: *const device_driver) -> i32 {
    let mut adev: *mut gpr_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_device) };
    let mut adrv: *const gpr_driver = { {
}
(((((((drv) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *const gpr_driver) };
    let mut id: *const gpr_device_id = (*(adrv)).id_table;
    if (of_driver_match_device(dev, drv)) != 0 {
        return (1 as i32);
    }
    if (!(!(id).is_null())) {
        return (0 as i32);
    }
    '__kf_loop_1: while (((((*(id)).domain_id) != ((0 as u32)))) || ((((*(id)).svc_id) != ((0 as u32))))) {
        if (((((*(id)).domain_id) == ((((*(adev)).domain_id) as u32)))) && ((((*(id)).svc_id) == ((((*(adev)).svc_id) as u32))))) {
            return (1 as i32);
        }
        { let __old = id; let __nv = (__old).wrapping_offset(1); id = __nv; __old };
    }
    return (0 as i32);
}

// source line 371
unsafe extern "C" fn gpr_device_probe(mut dev: *mut device) -> i32 {
    let mut adev: *mut gpr_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_device) };
    let mut adrv: *mut gpr_driver = { {
}
((((((((*(dev)).driver) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_driver) };
    return (((*(adrv)).probe).unwrap_unchecked())(adev);
}

// source line 379
unsafe extern "C" fn gpr_device_remove(mut dev: *mut device) {
    let mut adev: *mut gpr_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_device) };
    let mut adrv: *mut gpr_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_driver);
    let mut gpr: *mut gpr = ((dev_get_drvdata(((((*(adev)).dev).parent) as *const device))) as *mut gpr);
    if !((*(dev)).driver).is_null() {
        adrv = { {
}
((((((((*(dev)).driver) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_driver) };
        if ((*(adrv)).remove).is_some() {
            (((*(adrv)).remove).unwrap_unchecked())(adev);
        }
        spin_lock((((&raw mut (*(gpr)).svcs_lock)) as *mut spinlock));
        idr_remove((((&raw mut (*(gpr)).svcs_idr)) as *mut idr), (((*(adev)).svc_id) as u64));
        spin_unlock((((&raw mut (*(gpr)).svcs_lock)) as *mut spinlock));
    }
    return;
}

// source line 397
unsafe extern "C" fn gpr_uevent(mut dev: *const device, mut env: *mut kobj_uevent_env) -> i32 {
    let mut adev: *mut gpr_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_device) };
    let mut ret: i32 = of_device_uevent_modalias(dev, env);
    if ((ret) != (((19 as i32)).wrapping_neg())) {
        return ret;
    }
    return add_uevent_var(env, ((b"MODALIAS=gpr:%s\0".as_ptr()) as *const u8), (((&raw mut (*(adev)).name)) as *mut u8));
}

// source line 418
unsafe extern "C" fn gpr_add_device(mut dev: *mut device, mut np: *mut device_node, mut id: *const gpr_device_id) -> i32 {
    let mut gpr: *mut gpr = ((dev_get_drvdata(((dev) as *const device))) as *mut gpr);
    let mut adev: *mut gpr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_device);
    let mut ret: i32 = 0 as i32;
    adev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((888u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((888u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gpr_device);
    if (!(!(adev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        spinlock_check((((&raw mut (*(adev)).lock)) as *mut spinlock));
        (*((((&raw mut (*(adev)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(adev)).svc_id = (((*(id)).svc_id) as u16);
    (*(adev)).domain_id = (((*(id)).domain_id) as u16);
    (*(adev)).version = (*(id)).svc_version;
    if !(np).is_null() {
        sized_strscpy((((&raw mut (*(adev)).name)) as *mut u8), (*(np)).name, (((32 as i32)) as u64));
    } else {
        sized_strscpy((((&raw mut (*(adev)).name)) as *mut u8), (((&raw const (*(id)).name)) as *const u8), (((32 as i32)) as u64));
    }
    dev_set_name((((&raw mut (*(adev)).dev)) as *mut device), ((b"gprsvc:%s:%x:%x\0".as_ptr()) as *const u8), (((&raw mut (*(adev)).name)) as *mut u8), (*(id)).domain_id, (*(id)).svc_id);
    ((*(adev)).dev).bus = (((((&raw mut (gprbus))) as *mut bus_type)) as *const bus_type);
    ((*(adev)).dev).parent = dev;
    ((*(adev)).dev).of_node = np;
    ((*(adev)).dev).release = Some(gpr_dev_release);
    ((*(adev)).dev).driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_driver);
    spin_lock((((&raw mut (*(gpr)).svcs_lock)) as *mut spinlock));
    idr_alloc((((&raw mut (*(gpr)).svcs_idr)) as *mut idr), ((adev) as *mut core::ffi::c_void), (((*(id)).svc_id) as i32), (((((*(id)).svc_id).wrapping_add((((1 as i32)) as u32)))) as i32), (2080 as u32));
    spin_unlock((((&raw mut (*(gpr)).svcs_lock)) as *mut spinlock));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_add_device\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_info(((dev) as *const device), ((b"Adding GPR dev: %s\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(adev)).dev)) as *mut device)) as *const device)));
 };
        }
    }
    ret = device_register((((&raw mut (*(adev)).dev)) as *mut device));
    if (ret) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_add_device\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"device_register failed: %d\n\0".as_ptr()) as *const u8), ret);
 };
            }
        }
        put_device((((&raw mut (*(adev)).dev)) as *mut device));
    }
    return ret;
}

// source line 464
unsafe extern "C" fn of_register_gpr_devices(mut dev: *mut device) {
    let mut gpr: *mut gpr = ((dev_get_drvdata(((dev) as *const device))) as *mut gpr);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        node = of_get_next_child((((*(dev)).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child((((*(dev)).of_node) as *const device_node), node); node = __v; __v }; }
            if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            let mut id: gpr_device_id = { let mut __init: gpr_device_id = core::mem::zeroed();
__init.name[0] = (0 as u8);
__init };
            if (of_property_read_u32(((node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (id).svc_id)) as *mut u32))) != 0 {
                continue '__kf_loop_1;
            }
            (id).domain_id = (((*(gpr)).dest_domain_id) as u32);
            if (gpr_add_device(dev, node, (((((&raw mut (id))) as *mut gpr_device_id)) as *const gpr_device_id))) != 0 {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"of_register_gpr_devices\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"Failed to add gpr %d svc\n\0".as_ptr()) as *const u8), (id).svc_id);
 };
                }
            }
        }
    }
}

// source line 482
unsafe extern "C" fn gpr_notifier_register(mut work: *mut work_struct) {
    if (((2 as i32)) == ((*(gpr_priv)).dest_domain_id)) {
        gpr_subsys_notif_register(((b"gpr_adsp\0".as_ptr()) as *mut u8), (0 as i32), (((&raw mut (adsp_service_nb))) as *mut notifier_block));
    } else {
        if (((1 as i32)) == ((*(gpr_priv)).dest_domain_id)) {
            gpr_subsys_notif_register(((b"gpr_modem\0".as_ptr()) as *mut u8), (1 as i32), (((&raw mut (modem_service_nb))) as *mut notifier_block));
        }
    }
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gpr_notifier_register\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_info((((*(gpr_priv)).dev) as *const device), ((b"%s: registered via subsys_notif_register for domain id(%d)\0".as_ptr()) as *const u8), ((b"gpr_notifier_register\0".as_ptr()) as *const u8), (*(gpr_priv)).dest_domain_id);
 };
        }
    }
    return;
}

// source line 500
unsafe extern "C" fn gpr_probe(mut rpdev: *mut rpmsg_device) -> i32 {
    let mut dev: *mut device = (((&raw mut (*(rpdev)).dev)) as *mut device);
    let mut ret: i32 = 0 as i32;
    if (!(audio_notifier_probe_status())) {
        { {
}
_printk(((b"\x013%s: Audio notify probe not completed, defer audio gpr probe\n\0".as_ptr()) as *const u8), ((b"gpr_probe\0".as_ptr()) as *const u8)) };
        return ((517 as i32)).wrapping_neg();
    }
    gpr_priv = ((devm_kzalloc(dev, (104u64), (3264 as u32))) as *mut gpr);
    if (!(!(gpr_priv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        spinlock_check((((&raw mut (*(gpr_priv)).gpr_lock)) as *mut spinlock));
        (*((((&raw mut (*(gpr_priv)).gpr_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (q6).lock)) as *mut mutex), ((b"&q6.lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    spin_lock((((&raw mut (*(gpr_priv)).gpr_lock)) as *mut spinlock));
    (*(gpr_priv)).is_initial_boot = ((1 as i32)) != 0;
    spin_unlock((((&raw mut (*(gpr_priv)).gpr_lock)) as *mut spinlock));
    dev_set_drvdata(dev, ((gpr_priv) as *mut core::ffi::c_void));
    (*(gpr_priv)).ch = (*(rpdev)).ept;
    (*(gpr_priv)).dev = dev;
    {
        spinlock_check((((&raw mut (*(gpr_priv)).svcs_lock)) as *mut spinlock));
        (*((((&raw mut (*(gpr_priv)).svcs_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    idr_init((((&raw mut (*(gpr_priv)).svcs_idr)) as *mut idr));
    ret = snd_event_client_register((((&raw mut (*(rpdev)).dev)) as *mut device), (((&raw const (gpr_ssr_ops))) as *const snd_event_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: Registration with SND event fwk failed ret = %d\n\0".as_ptr()) as *const u8), ((b"gpr_probe\0".as_ptr()) as *const u8), ret);
 };
        ret = (0 as i32);
    }
    ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((((&raw mut (*(gpr_priv)).dest_domain_id)) as *mut i32)) as *mut u32));
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"GPR Domain ID not specified in DT\n\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    of_register_gpr_devices(dev);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(gpr_priv)).notifier_reg_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(gpr_priv)).notifier_reg_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(gpr_priv)).notifier_reg_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(gpr_priv)).notifier_reg_work)) as *mut work_struct))).func = Some(gpr_notifier_register);
        }
    }
    if (((((2 as i32)) == ((*(gpr_priv)).dest_domain_id))) || ((((1 as i32)) == ((*(gpr_priv)).dest_domain_id)))) {
        schedule_work((((&raw mut (*(gpr_priv)).notifier_reg_work)) as *mut work_struct));
    } else {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: invalid dest_domain_id %d\n\0".as_ptr()) as *const u8), ((b"gpr_probe\0".as_ptr()) as *const u8), (*(gpr_priv)).dest_domain_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(gpr_priv)).wsource = wakeup_source_register((*(gpr_priv)).dev, ((b"audio-gpr\0".as_ptr()) as *const u8));
    { {
}
_dev_info(((dev) as *const device), ((b"%s: gpr-lite probe success\n\0".as_ptr()) as *const u8), ((b"gpr_probe\0".as_ptr()) as *const u8));
 };
    return (0 as i32);
}

// source line 561
unsafe extern "C" fn gpr_remove_device(mut dev: *mut device, mut null: *mut core::ffi::c_void) -> i32 {
    let mut adev: *mut gpr_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpr_device) };
    device_unregister((((&raw mut (*(adev)).dev)) as *mut device));
    return (0 as i32);
}

// source line 568
unsafe extern "C" fn gpr_remove(mut rpdev: *mut rpmsg_device) {
    let mut dev: *mut device = (((&raw mut (*(rpdev)).dev)) as *mut device);
    wakeup_source_unregister((*(gpr_priv)).wsource);
    snd_event_client_deregister((((&raw mut (*(rpdev)).dev)) as *mut device));
    { {
}
_dev_info(((dev) as *const device), ((b"%s: deregistering via subsys_notif_register for domain_id(%d)\0".as_ptr()) as *const u8), ((b"gpr_remove\0".as_ptr()) as *const u8), (*(gpr_priv)).dest_domain_id);
 };
    if (((2 as i32)) == ((*(gpr_priv)).dest_domain_id)) {
        gpr_subsys_notif_deregister(((b"gpr_adsp\0".as_ptr()) as *mut u8));
    } else {
        if (((1 as i32)) == ((*(gpr_priv)).dest_domain_id)) {
            gpr_subsys_notif_deregister(((b"gpr_modem\0".as_ptr()) as *mut u8));
        }
    }
    device_for_each_child((((&raw mut (*(rpdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), Some(gpr_remove_device));
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __gpr_driver_register(mut drv: *mut gpr_driver, mut owner: *mut module) -> i32 {
    ((*(drv)).driver).bus = (((((&raw mut (gprbus))) as *mut bus_type)) as *const bus_type);
    ((*(drv)).driver).owner = owner;
    return driver_register((((&raw mut (*(drv)).driver)) as *mut device_driver));
}

// source line 610
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpr_driver_unregister(mut drv: *mut gpr_driver) {
    driver_unregister((((&raw mut (*(drv)).driver)) as *mut device_driver));
}

// source line 632
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn gpr_init() -> i32 {
    let mut ret: i32 = bus_register((((((&raw mut (gprbus))) as *mut bus_type)) as *const bus_type));
    if (!((ret) != 0)) {
        ret = __register_rpmsg_driver((((&raw mut (gpr_driver))) as *mut rpmsg_driver), (((&raw mut (__this_module))) as *mut module));
    } else {
        bus_unregister((((((&raw mut (gprbus))) as *mut bus_type)) as *const bus_type));
    }
    return ret;
}

// source line 645
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn gpr_exit() {
    bus_unregister((((((&raw mut (gprbus))) as *mut bus_type)) as *const bus_type));
    unregister_rpmsg_driver((((&raw mut (gpr_driver))) as *mut rpmsg_driver));
}

