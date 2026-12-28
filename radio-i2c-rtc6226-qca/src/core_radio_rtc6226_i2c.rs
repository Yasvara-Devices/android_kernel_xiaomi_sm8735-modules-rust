// ===========================================================================
// LAYER 1: Module Core Logic — radio_rtc6226_i2c
// Source: qcom/opensource/bt-kernel/rtc6226/radio-rtc6226-i2c.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static rtc6226_i2c_dt_ids: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 114u8;
__init[0].compatible[1] = 116u8;
__init[0].compatible[2] = 99u8;
__init[0].compatible[3] = 54u8;
__init[0].compatible[4] = 50u8;
__init[0].compatible[5] = 50u8;
__init[0].compatible[6] = 54u8;
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static rtc6226_i2c_id: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 114u8;
__init[0].name[1] = 116u8;
__init[0].name[2] = 99u8;
__init[0].name[3] = 54u8;
__init[0].name[4] = 50u8;
__init[0].name[5] = 50u8;
__init[0].name[6] = 54u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static radio_nr: i32 = ((1 as i32)).wrapping_neg();
    pub static rds_buf: u32 = (((100 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut my_tasklet: tasklet_struct = unsafe { core::mem::zeroed() };
    pub static rtc6226_i2c_pm: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(rtc6226_i2c_suspend);
__init.resume = Some(rtc6226_i2c_resume);
__init.freeze = Some(rtc6226_i2c_suspend);
__init.thaw = Some(rtc6226_i2c_resume);
__init.poweroff = Some(rtc6226_i2c_suspend);
__init.restore = Some(rtc6226_i2c_resume);
__init } };
    #[unsafe(no_mangle)]
    pub static mut rtc6226_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.driver.name = ((b"rtc6226\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (rtc6226_i2c_dt_ids))) as *const of_device_id);
__init.driver.pm = (((&raw const (rtc6226_i2c_pm))) as *const dev_pm_ops);
__init.probe = Some(rtc6226_i2c_probe);
__init.remove = Some(rtc6226_i2c_remove);
__init.id_table = (((&raw const (rtc6226_i2c_id))) as *const i2c_device_id);
__init } };
}
use __globals::rtc6226_i2c_dt_ids;
use __globals::rtc6226_i2c_id;
use __globals::radio_nr;
use __globals::rds_buf;
pub use __globals::my_tasklet;
use __globals::rtc6226_i2c_pm;
pub use __globals::rtc6226_i2c_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_radio_i2c_rtc6226_qca__i2c__rtc6226_i2c_id\n.set __mod_device_table__kmod_radio_i2c_rtc6226_qca__i2c__rtc6226_i2c_id, rtc6226_i2c_id\n.type __mod_device_table__kmod_radio_i2c_rtc6226_qca__i2c__rtc6226_i2c_id, %object\n.size __mod_device_table__kmod_radio_i2c_rtc6226_qca__i2c__rtc6226_i2c_id, 64");

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_get_register(mut radio: *mut rtc6226_device, mut regnr: i32) -> i32 {
    let mut reg: [u8; 1] = core::mem::zeroed::<[u8; 1]>();
    let mut buf: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut msgs: [i2c_msg; 2] = { let mut __init: [i2c_msg; 2] = core::mem::zeroed();
__init[0].addr = (*((*(radio)).client)).addr;
__init[0].flags = (0 as u16);
__init[0].len = (((1 as i32)) as u16);
__init[0].buf = (((&raw mut (reg))) as *mut u8);
__init[1].addr = (*((*(radio)).client)).addr;
__init[1].flags = (((1 as i32)) as u16);
__init[1].len = (((2u64)) as u16);
__init[1].buf = (((&raw mut (buf))) as *mut u8);
__init };
    (*((((&raw mut (reg))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((regnr) as u8);
    if ((i2c_transfer((*((*(radio)).client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), (2 as i32))) != ((2 as i32))) {
        return ((5 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset((regnr) as isize)) = (((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16);
    return (0 as i32);
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_set_register(mut radio: *mut rtc6226_device, mut regnr: i32) -> i32 {
    let mut buf: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut msgs: [i2c_msg; 1] = { let mut __init: [i2c_msg; 1] = core::mem::zeroed();
__init[0].addr = (*((*(radio)).client)).addr;
__init[0].flags = (0 as u16);
__init[0].len = (((3 as u64)) as u16);
__init[0].buf = (((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void)) as *mut u8);
__init };
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((regnr) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset((((((((regnr) as u8)) as i32)) & ((255 as i32)))) as isize))) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset((((((((regnr) as u8)) as i32)) & ((255 as i32)))) as isize))) as i32)) & ((255 as i32)))) as u8);
    if ((i2c_transfer((*((*(radio)).client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), (1 as i32))) != ((1 as i32))) {
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_set_serial_registers(mut radio: *mut rtc6226_device, mut data: *mut u16, mut regnr: i32) -> i32 {
    let mut buf: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut msgs: [i2c_msg; 1] = { let mut __init: [i2c_msg; 1] = core::mem::zeroed();
__init[0].addr = (*((*(radio)).client)).addr;
__init[0].flags = (0 as u16);
__init[0].len = (((3 as u64)) as u16);
__init[0].buf = (((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void)) as *mut u8);
__init };
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((regnr) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((((*(data).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*(data).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))) as u8);
    if ((i2c_transfer((*((*(radio)).client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), (1 as i32))) != ((1 as i32))) {
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_get_all_registers(mut radio: *mut rtc6226_device) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut err: i32 = 0 as i32;
    let mut reg: [u8; 1] = { let mut __init: [u8; 1] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut msgs1: [i2c_msg; 1] = { let mut __init: [i2c_msg; 1] = core::mem::zeroed();
__init[0].addr = (*((*(radio)).client)).addr;
__init[0].flags = (0 as u16);
__init[0].len = (((1 as i32)) as u16);
__init[0].buf = (((&raw mut (reg))) as *mut u8);
__init };
    let mut msgs: [i2c_msg; 1] = { let mut __init: [i2c_msg; 1] = core::mem::zeroed();
__init[0].addr = (*((*(radio)).client)).addr;
__init[0].flags = (((1 as i32)) as u16);
__init[0].len = (((32u64)) as u16);
__init[0].buf = (((&raw mut (buf))) as *mut u8);
__init };
    if ((i2c_transfer((*((*(radio)).client)).adapter, (((&raw mut (msgs1))) as *mut i2c_msg), (1 as i32))) != ((1 as i32))) {
        return ((5 as i32)).wrapping_neg();
    }
    err = i2c_transfer((*((*(radio)).client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), (1 as i32));
    if ((err) < ((0 as i32))) {
        return ((5 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset((i) as isize)) = (((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as i32)))) as u16);
        }
    }
    return (0 as i32);
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_vidioc_querycap(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut capability: *mut v4l2_capability) -> i32 {
    (0 as i32);
    sized_strscpy((((&raw mut (*(capability)).driver)) as *mut u8), ((b"rtc6226-fmtuner\0".as_ptr()) as *const u8), (16 as u64));
    sized_strscpy((((&raw mut (*(capability)).card)) as *mut u8), ((b"Richwave rtc6226 FM Tuner\0".as_ptr()) as *const u8), (32 as u64));
    (*(capability)).device_caps = (((17106176 as i32)) as u32);
    (*(capability)).capabilities = (((*(capability)).device_caps) | ((2147483648 as u32)));
    return (0 as i32);
}

// source line 228
unsafe extern "C" fn rtc6226_i2c_interrupt_handler(mut radio: *mut rtc6226_device) {
    let mut regnr: u8 = 0 as u8;
    let mut retval: i32 = 0 as i32;
    let mut current_chan: u16 = 0 as u16;
    '__lbl_end: {
        retval = (0 as i32);
        (0 as i32);
        retval = rtc6226_get_register(radio, (10 as i32));
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: %s read fail to STATUS\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_interrupt_handler\0".as_ptr()) as *const u8)) };
            break '__lbl_end;
        }
        if ((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((10 as i32)) as isize))) as i32)) & ((16384 as i32)))) != 0 {
            (0 as i32);
            retval = rtc6226_get_register(radio, (11 as i32));
            if ((retval) < ((0 as i32))) {
                { {
}
_printk(((b"\x013rtc6226: %s read fail to RSSI\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_interrupt_handler\0".as_ptr()) as *const u8)) };
                break '__lbl_end;
            }
            (0 as i32);
            { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
            retval = rtc6226_set_register(radio, (5 as i32));
            current_chan = (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((32767 as i32)))) as u16);
            { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
            retval = rtc6226_set_register(radio, (3 as i32));
            if ((retval) < ((0 as i32))) {
                (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = current_chan;
            }
            rtc6226_reset_rds_data(radio);
            (0 as i32);
            if (((((*(radio)).seek_tune_status) as i32)) == ((2 as i32))) {
                rtc6226_rds_on(radio);
                (0 as i32);
                rtc6226_q_event(radio, (((2 as i32)) as u32));
                (0 as i32);
                rtc6226_q_event(radio, (((1 as i32)) as u32));
                (*(radio)).seek_tune_status = (0 as u8);
            } else {
                if (((((*(radio)).seek_tune_status) as i32)) == ((1 as i32))) {
                    (0 as i32);
                    rtc6226_q_event(radio, (((1 as i32)) as u32));
                    (*(radio)).seek_tune_status = (0 as u8);
                } else {
                    if (((((*(radio)).seek_tune_status) as i32)) == ((3 as i32))) {
                        (0 as i32);
                        complete((((&raw mut (*(radio)).completion)) as *mut completion));
                    }
                }
            }
            (0 as i32);
        } else {
            {
                regnr = (((1 as i32)) as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = regnr; let __nv = (__old).wrapping_add(1); regnr = __nv; __old }; }
                    if !(((((regnr) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
                    retval = rtc6226_get_register(radio, (((10 as i32)).wrapping_add(((regnr) as i32))));
                    if ((retval) < ((0 as i32))) {
                        break '__lbl_end;
                    }
                }
            }
            if (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((10 as i32)) as isize))) as i32)) & ((32768 as i32)))) == ((0 as i32))) {
                { {
}
_printk(((b"\x013rtc6226: %s No RDS group ready\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_interrupt_handler\0".as_ptr()) as *const u8)) };
                break '__lbl_end;
            } else {
                if (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32)) & ((4096 as i32)))) != ((0 as i32))) {
                    schedule_work((((&raw mut (*(radio)).rds_worker)) as *mut work_struct));
                }
            }
        }
    } // label: end
    (0 as i32);
}

// source line 311
unsafe extern "C" fn rtc6226_isr(mut irq: i32, mut dev_id: *mut core::ffi::c_void) -> u32 {
    let mut radio: *mut rtc6226_device = ((dev_id) as *mut rtc6226_device);
    queue_delayed_work((*(radio)).wqueue, (((&raw mut (*(radio)).work)) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
    return (((1 as i32)) as u32);
}

// source line 328
unsafe extern "C" fn rtc6226_handler(mut work: *mut work_struct) {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    radio = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rtc6226_device) };
    rtc6226_i2c_interrupt_handler(radio);
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_disable_irq(mut radio: *mut rtc6226_device) {
    let mut irq: i32 = (*(radio)).irq;
    disable_irq_wake(((irq) as u32));
    free_irq(((irq) as u32), ((radio) as *mut core::ffi::c_void));
    cancel_delayed_work_sync((((&raw mut (*(radio)).work)) as *mut delayed_work));
    { let mut _wq: *mut workqueue_struct = (*(radio)).wqueue;
__flush_workqueue(_wq);
 };
    cancel_work_sync((((&raw mut (*(radio)).rds_worker)) as *mut work_struct));
    { let mut _wq: *mut workqueue_struct = (*(radio)).wqueue_rds;
__flush_workqueue(_wq);
 };
    cancel_delayed_work_sync((((&raw mut (*(radio)).work_scan)) as *mut delayed_work));
    { let mut _wq: *mut workqueue_struct = (*(radio)).wqueue_scan;
__flush_workqueue(_wq);
 };
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_enable_irq(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut irq: i32 = 0 as i32;
    '__lbl_open_err_req_irq: {
        retval = gpio_direction_input((((*(radio)).int_gpio) as u32));
        if (retval) != 0 {
            { {
}
_printk(((b"\x013rtc6226: %s unable to set the gpio %d direction(%d)\n\0".as_ptr()) as *const u8), ((b"rtc6226_enable_irq\0".as_ptr()) as *const u8), (*(radio)).int_gpio, retval) };
            return retval;
        }
        (*(radio)).irq = gpio_to_irq((((*(radio)).int_gpio) as u32));
        irq = (*(radio)).irq;
        if (((*(radio)).irq) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: %s: gpio_to_irq returned %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_enable_irq\0".as_ptr()) as *const u8), (*(radio)).irq) };
            break '__lbl_open_err_req_irq;
        }
        (0 as i32);
        retval = request_any_context_irq((((*(radio)).irq) as u32), Some(rtc6226_isr), (((2 as i32)) as u64), ((b"rtc6226-fmtuner\0".as_ptr()) as *const u8), ((radio) as *mut core::ffi::c_void));
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: %s Couldn't acquire FM gpio %d, retval:%d\n\0".as_ptr()) as *const u8), ((b"rtc6226_enable_irq\0".as_ptr()) as *const u8), (*(radio)).irq, retval) };
            break '__lbl_open_err_req_irq;
        } else {
            (0 as i32);
        }
        retval = enable_irq_wake(((irq) as u32));
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: Could not wake FM interrupt\n\0".as_ptr()) as *const u8)) };
            free_irq(((irq) as u32), ((radio) as *mut core::ffi::c_void));
        }
        return retval;
    } // label: open_err_req_irq
    rtc6226_disable_irq(radio);
    return retval;
    0 as i32
}

// source line 398
unsafe extern "C" fn rtc6226_fm_vio_reg_cfg(mut radio: *mut rtc6226_device, mut on: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut vreg: *mut fm_power_vreg_data = (*(radio)).vioreg;
    if (!(!(vreg).is_null())) {
        { {
}
_printk(((b"\x013rtc6226: In %s, vio reg is NULL\n\0".as_ptr()) as *const u8), ((b"rtc6226_fm_vio_reg_cfg\0".as_ptr()) as *const u8)) };
        return rc;
    }
    if on {
        (0 as i32);
        rc = regulator_set_voltage((*(vreg)).reg, (((*(vreg)).low_vol_level) as i32), (((*(vreg)).high_vol_level) as i32));
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: set_vol(%s) fail %d\n\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            return rc;
        }
        rc = regulator_enable((*(vreg)).reg);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: reg enable(%s) failed.rc=%d\n\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            regulator_set_voltage((*(vreg)).reg, (0 as i32), (((*(vreg)).high_vol_level) as i32));
            return rc;
        }
        (*(vreg)).is_enabled = ((1 as i32)) != 0;
    } else {
        rc = regulator_disable((*(vreg)).reg);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: reg disable(%s) fail rc=%d\n\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            return rc;
        }
        (*(vreg)).is_enabled = ((0 as i32)) != 0;
        rc = regulator_set_voltage((*(vreg)).reg, (0 as i32), (((*(vreg)).high_vol_level) as i32));
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: set_vol(%s) fail %d\n\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            return rc;
        }
    }
    return rc;
}

// source line 447
unsafe extern "C" fn rtc6226_fm_vdd_reg_cfg(mut radio: *mut rtc6226_device, mut on: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut vreg: *mut fm_power_vreg_data = (*(radio)).vddreg;
    if (!(!(vreg).is_null())) {
        { {
}
_printk(((b"\x013rtc6226: In %s, vdd reg is NULL\n\0".as_ptr()) as *const u8), ((b"rtc6226_fm_vdd_reg_cfg\0".as_ptr()) as *const u8)) };
        return rc;
    }
    if on {
        (0 as i32);
        rc = regulator_set_voltage((*(vreg)).reg, (((*(vreg)).low_vol_level) as i32), (((*(vreg)).high_vol_level) as i32));
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: set_vol(%s) fail %d\n\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            return rc;
        }
        if ((*(vreg)).vdd_load) != 0 {
            rc = regulator_set_load((*(vreg)).reg, (*(vreg)).vdd_load);
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013rtc6226: %s Unable to set the load %d ,err=%d\n\0".as_ptr()) as *const u8), ((b"rtc6226_fm_vdd_reg_cfg\0".as_ptr()) as *const u8), (*(vreg)).vdd_load, rc) };
                return rc;
            }
        }
        rc = regulator_enable((*(vreg)).reg);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: reg enable(%s) failed.rc=%d\n\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            regulator_set_voltage((*(vreg)).reg, (0 as i32), (((*(vreg)).high_vol_level) as i32));
            return rc;
        }
        (*(vreg)).is_enabled = ((1 as i32)) != 0;
    } else {
        rc = regulator_disable((*(vreg)).reg);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: reg disable(%s) fail. rc=%d\n\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            return rc;
        }
        (*(vreg)).is_enabled = ((0 as i32)) != 0;
        rc = regulator_set_voltage((*(vreg)).reg, (0 as i32), (((*(vreg)).high_vol_level) as i32));
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: set_vol(%s) fail %d\n\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            return rc;
        }
        if ((*(vreg)).vdd_load) != 0 {
            rc = regulator_set_load((*(vreg)).reg, (0 as i32));
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013rtc6226: %s Unable to set the load 0 ,err=%d\n\0".as_ptr()) as *const u8), ((b"rtc6226_fm_vdd_reg_cfg\0".as_ptr()) as *const u8), rc) };
                return rc;
            }
        }
    }
    return rc;
}

// source line 513
unsafe extern "C" fn rtc6226_fm_power_cfg(mut radio: *mut rtc6226_device, mut powerflag: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if powerflag {
        rc = rtc6226_fm_vdd_reg_cfg(radio, powerflag);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: In %s, vdd reg cfg failed %x\n\0".as_ptr()) as *const u8), ((b"rtc6226_fm_power_cfg\0".as_ptr()) as *const u8), rc) };
            return rc;
        }
        rc = rtc6226_fm_vio_reg_cfg(radio, powerflag);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: In %s, vio reg cfg failed %x\n\0".as_ptr()) as *const u8), ((b"rtc6226_fm_power_cfg\0".as_ptr()) as *const u8), rc) };
            rtc6226_fm_vdd_reg_cfg(radio, ((0 as i32)) != 0);
            return rc;
        }
    } else {
        rc = rtc6226_fm_vdd_reg_cfg(radio, powerflag);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: In %s, vdd reg cfg failed %x\n\0".as_ptr()) as *const u8), ((b"rtc6226_fm_power_cfg\0".as_ptr()) as *const u8), rc) };
        }
        rc = rtc6226_fm_vio_reg_cfg(radio, powerflag);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: In %s, vio reg cfg failed %x\n\0".as_ptr()) as *const u8), ((b"rtc6226_fm_power_cfg\0".as_ptr()) as *const u8), rc) };
        }
    }
    return rc;
}

// source line 544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_fops_open(mut file: *mut file) -> i32 {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    let mut retval: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_open_err_setup: {
        '__lbl_open_err_req_irq: {
            radio = ((video_drvdata(file)) as *mut rtc6226_device);
            if ((atomic_inc_return((((&raw mut (*(radio)).users)) as *mut atomic_t))) != ((1 as i32))) {
                { {
}
_printk(((b"\x013rtc6226: Device already in use. Try again later\n\0".as_ptr()) as *const u8)) };
                atomic_dec((((&raw mut (*(radio)).users)) as *mut atomic_t));
                return ((16 as i32)).wrapping_neg();
            }
            {
                {
                    {
                        __init_work((((&raw mut (*((((&raw mut (*(radio)).work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut (*(radio)).work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(radio)).work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut (*(radio)).work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(rtc6226_handler);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut (*(radio)).work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
            {
                {
                    {
                        __init_work((((&raw mut (*((((&raw mut (*(radio)).work_scan)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut (*(radio)).work_scan)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(radio)).work_scan)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut (*(radio)).work_scan)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(rtc6226_scan);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut (*(radio)).work_scan)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
            {
                {
                    __init_work((((&raw mut (*(radio)).rds_worker)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(radio)).rds_worker)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(radio)).rds_worker)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(radio)).rds_worker)) as *mut work_struct))).func = Some(rtc6226_rds_handler);
                }
            }
            retval = rtc6226_fm_power_cfg(radio, ((1 as i32)) != 0);
            if (retval) != 0 {
                { {
}
_printk(((b"\x013rtc6226: %s: failed to supply voltage\n\0".as_ptr()) as *const u8), ((b"rtc6226_fops_open\0".as_ptr()) as *const u8)) };
                break '__lbl_open_err_setup;
            }
            retval = rtc6226_enable_irq(radio);
            msleep((((100 as i32)) as u32));
            if (retval) != 0 {
                { {
}
_printk(((b"\x013rtc6226: %s:enable irq failed\n\0".as_ptr()) as *const u8), ((b"rtc6226_fops_open\0".as_ptr()) as *const u8)) };
                break '__lbl_open_err_req_irq;
            }
            return retval;
        } // label: open_err_req_irq
        rtc6226_fm_power_cfg(radio, ((0 as i32)) != 0);
    } // label: open_err_setup
    atomic_dec((((&raw mut (*(radio)).users)) as *mut atomic_t));
    return retval;
    0 as i32
}

// source line 586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_fops_release(mut file: *mut file) -> i32 {
    let mut radio: *mut rtc6226_device = ((video_drvdata(file)) as *mut rtc6226_device);
    let mut retval: i32 = (0 as i32);
    (0 as i32);
    if (((*(radio)).mode) != ((0 as u32))) {
        rtc6226_power_down(radio);
        (*(radio)).mode = (0 as u32);
    }
    rtc6226_disable_irq(radio);
    atomic_dec((((&raw mut (*(radio)).users)) as *mut atomic_t));
    retval = rtc6226_fm_power_cfg(radio, ((0 as i32)) != 0);
    if ((retval) < ((0 as i32))) {
        { {
}
_printk(((b"\x013rtc6226: %s: failed to apply voltage\n\0".as_ptr()) as *const u8), ((b"rtc6226_fops_release\0".as_ptr()) as *const u8)) };
    }
    return retval;
}

// source line 604
unsafe extern "C" fn rtc6226_parse_dt(mut dev: *mut device, mut radio: *mut rtc6226_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_err_int_gpio: {
        rc = (0 as i32);
        np = (*(dev)).of_node;
        (*(radio)).int_gpio = of_get_named_gpio(((np) as *const device_node), ((b"fmint-gpio\0".as_ptr()) as *const u8), (0 as i32));
        if (((*(radio)).int_gpio) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: %s int-gpio not provided in device tree\n\0".as_ptr()) as *const u8), ((b"rtc6226_parse_dt\0".as_ptr()) as *const u8)) };
            rc = (*(radio)).int_gpio;
            break '__lbl_err_int_gpio;
        }
        rc = gpio_request((((*(radio)).int_gpio) as u32), ((b"fm_int\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013rtc6226: %s unable to request gpio %d (%d)\n\0".as_ptr()) as *const u8), ((b"rtc6226_parse_dt\0".as_ptr()) as *const u8), (*(radio)).int_gpio, rc) };
            break '__lbl_err_int_gpio;
        }
        rc = gpio_direction_output((((*(radio)).int_gpio) as u32), (0 as i32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013rtc6226: %s unable to set the gpio %d direction(%d)\n\0".as_ptr()) as *const u8), ((b"rtc6226_parse_dt\0".as_ptr()) as *const u8), (*(radio)).int_gpio, rc) };
            break '__lbl_err_int_gpio;
        }
        msleep((((100 as i32)) as u32));
        return rc;
    } // label: err_int_gpio
    gpio_free((((*(radio)).int_gpio) as u32));
    return rc;
    0 as i32
}

// source line 641
unsafe extern "C" fn rtc6226_pinctrl_init(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = 0 as i32;
    '__lbl_err_active_state: {
        '__lbl_err_suspend_state: {
            retval = (0 as i32);
            (*(radio)).fm_pinctrl = devm_pinctrl_get((((&raw mut (*((*(radio)).client)).dev)) as *mut device));
            if IS_ERR_OR_NULL((((*(radio)).fm_pinctrl) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013rtc6226: %s: target does not use pinctrl\n\0".as_ptr()) as *const u8), ((b"rtc6226_pinctrl_init\0".as_ptr()) as *const u8)) };
                retval = ((__kforge_ptr_err((((*(radio)).fm_pinctrl) as *const core::ffi::c_void))) as i32);
                return retval;
            }
            (*(radio)).gpio_state_active = pinctrl_lookup_state((*(radio)).fm_pinctrl, ((b"pmx_fm_active\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(radio)).gpio_state_active) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013rtc6226: %s: cannot get FM active state\n\0".as_ptr()) as *const u8), ((b"rtc6226_pinctrl_init\0".as_ptr()) as *const u8)) };
                retval = ((__kforge_ptr_err((((*(radio)).gpio_state_active) as *const core::ffi::c_void))) as i32);
                break '__lbl_err_active_state;
            }
            (*(radio)).gpio_state_suspend = pinctrl_lookup_state((*(radio)).fm_pinctrl, ((b"pmx_fm_suspend\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(radio)).gpio_state_suspend) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013rtc6226: %s: cannot get FM suspend state\n\0".as_ptr()) as *const u8), ((b"rtc6226_pinctrl_init\0".as_ptr()) as *const u8)) };
                retval = ((__kforge_ptr_err((((*(radio)).gpio_state_suspend) as *const core::ffi::c_void))) as i32);
                break '__lbl_err_suspend_state;
            }
            return retval;
        } // label: err_suspend_state
        (*(radio)).gpio_state_suspend = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    } // label: err_active_state
    (*(radio)).gpio_state_active = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    return retval;
    0 as i32
}

// source line 681
unsafe extern "C" fn rtc6226_dt_parse_vreg_info(mut dev: *mut device, mut vreg: *mut fm_power_vreg_data, mut vreg_name: *const u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut vol_suply: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut np: *mut device_node = (*(dev)).of_node;
    ret = of_property_read_u32_array(((np) as *const device_node), vreg_name, (((&raw mut (vol_suply))) as *mut u32), (((2 as i32)) as u64));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013rtc6226: Invalid property name\n\0".as_ptr()) as *const u8)) };
        ret = ((22 as i32)).wrapping_neg();
    } else {
        (*(vreg)).low_vol_level = (*((((&raw mut (vol_suply))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(vreg)).high_vol_level = (*((((&raw mut (vol_suply))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    }
    return ret;
}

// source line 702
unsafe extern "C" fn rtc6226_i2c_probe(mut client: *mut i2c_client) -> i32 {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    let mut v4l2_dev: *mut v4l2_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_device);
    let mut hdl: *mut v4l2_ctrl_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_ctrl_handler);
    let mut vddvreg: *mut regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    let mut viovreg: *mut regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    let mut retval: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut kfifo_alloc_rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __tmp: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut _res__6: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__7: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__8: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__9: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__10: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__11: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_vreg: {
        '__lbl_err_v4l2: {
            '__lbl_err: {
                '__lbl_err_rds: {
                    '__lbl_err_wqueue: {
                        '__lbl_err_wqueue_scan: {
                            '__lbl_err_all: {
                                vddvreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                                viovreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                                retval = (0 as i32);
                                i = (0 as i32);
                                kfifo_alloc_rc = (0 as i32);
                                (0 as i32);
                                if (!(i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32)))) {
                                    retval = ((19 as i32)).wrapping_neg();
                                    return retval;
                                }
                                viovreg = regulator_get((((&raw mut (*(client)).dev)) as *mut device), ((b"vio\0".as_ptr()) as *const u8));
                                if __kforge_is_err(((viovreg) as *const core::ffi::c_void)) {
                                    retval = ((__kforge_ptr_err(((viovreg) as *const core::ffi::c_void))) as i32);
                                    { {
}
_printk(((b"\x013rtc6226: %s: regulator_get(vio) failed. retval=%d\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8), retval) };
                                    return retval;
                                }
                                vddvreg = regulator_get((((&raw mut (*(client)).dev)) as *mut device), ((b"vdd\0".as_ptr()) as *const u8));
                                if __kforge_is_err(((vddvreg) as *const core::ffi::c_void)) {
                                    retval = ((__kforge_ptr_err(((vddvreg) as *const core::ffi::c_void))) as i32);
                                    { {
}
_printk(((b"\x013rtc6226: %s: regulator_get(vdd) failed. retval=%d\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8), retval) };
                                    regulator_put(viovreg);
                                    return retval;
                                }
                                radio = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((3328u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((3328u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rtc6226_device);
                                if (!(!(radio).is_null())) {
                                    retval = ((12 as i32)).wrapping_neg();
                                    regulator_put(viovreg);
                                    regulator_put(vddvreg);
                                    return retval;
                                }
                                v4l2_dev = (((&raw mut (*(radio)).v4l2_dev)) as *mut v4l2_device);
                                retval = v4l2_device_register((((&raw mut (*(client)).dev)) as *mut device), v4l2_dev);
                                if ((retval) < ((0 as i32))) {
                                    { {
}
_printk(((b"\x013rtc6226: %s couldn't register v4l2_device\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8)) };
                                    break '__lbl_err_vreg;
                                }
                                (0 as i32);
                                hdl = (((&raw mut (*(radio)).ctrl_handler)) as *mut v4l2_ctrl_handler);
                                atomic_set((((&raw mut (*(radio)).users)) as *mut atomic_t), (0 as i32));
                                (*(radio)).client = client;
                                {
                                    __mutex_init((((&raw mut (*(radio)).lock)) as *mut mutex), ((b"&radio->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                }
                                init_completion((((&raw mut (*(radio)).completion)) as *mut completion));
                                retval = rtc6226_parse_dt((((&raw mut (*(client)).dev)) as *mut device), radio);
                                if (retval) != 0 {
                                    { {
}
_printk(((b"\x013rtc6226: %s: Parsing DT failed(%d)\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8), retval) };
                                    break '__lbl_err_v4l2;
                                }
                                (*(radio)).vddreg = ((devm_kzalloc((((&raw mut (*(client)).dev)) as *mut device), (32u64), (3264 as u32))) as *mut fm_power_vreg_data);
                                if (!(!((*(radio)).vddreg).is_null())) {
                                    { {
}
_printk(((b"\x013rtc6226: %s: allocating memory for vdd vreg failed\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8)) };
                                    retval = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_v4l2;
                                }
                                (*((*(radio)).vddreg)).reg = vddvreg;
                                (*((*(radio)).vddreg)).name = ((b"vdd\0".as_ptr()) as *const u8);
                                (*((*(radio)).vddreg)).is_enabled = ((0 as i32)) != 0;
                                of_property_read_u32(((((*(client)).dev).of_node) as *const device_node), ((b"rtc6226,vdd-load\0".as_ptr()) as *const u8), (((((&raw mut (*((*(radio)).vddreg)).vdd_load)) as *mut i32)) as *mut u32));
                                { {
}
_printk(((b"\x013rtc6226: %s: rtc6226,vdd-load val %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8), (*((*(radio)).vddreg)).vdd_load) };
                                retval = rtc6226_dt_parse_vreg_info((((&raw mut (*(client)).dev)) as *mut device), (*(radio)).vddreg, ((b"rtc6226,vdd-supply-voltage\0".as_ptr()) as *const u8));
                                if ((retval) < ((0 as i32))) {
                                    { {
}
_printk(((b"\x013rtc6226: %s: parsing vdd-supply failed\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8)) };
                                    break '__lbl_err_v4l2;
                                }
                                (*(radio)).vioreg = ((devm_kzalloc((((&raw mut (*(client)).dev)) as *mut device), (32u64), (3264 as u32))) as *mut fm_power_vreg_data);
                                if (!(!((*(radio)).vioreg).is_null())) {
                                    { {
}
_printk(((b"\x013rtc6226: %s: allocating memory for vio vreg failed\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8)) };
                                    retval = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_v4l2;
                                }
                                (*((*(radio)).vioreg)).reg = viovreg;
                                (*((*(radio)).vioreg)).name = ((b"vio\0".as_ptr()) as *const u8);
                                (*((*(radio)).vioreg)).is_enabled = ((0 as i32)) != 0;
                                retval = rtc6226_dt_parse_vreg_info((((&raw mut (*(client)).dev)) as *mut device), (*(radio)).vioreg, ((b"rtc6226,vio-supply-voltage\0".as_ptr()) as *const u8));
                                if ((retval) < ((0 as i32))) {
                                    { {
}
_printk(((b"\x013rtc6226: %s: parsing vio-supply failed\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8)) };
                                    break '__lbl_err_v4l2;
                                }
                                retval = rtc6226_pinctrl_init(radio);
                                if (retval) != 0 {
                                    { {
}
_printk(((b"\x013rtc6226: %s: rtc6226_pinctrl_init returned %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8), retval) };
                                    if ((retval) == (((22 as i32)).wrapping_neg())) {
                                        retval = (0 as i32);
                                    }
                                } else {
                                    (0 as i32);
                                }
                                memcpy((((((&raw mut (*(radio)).videodev)) as *mut video_device)) as *mut core::ffi::c_void), (((((&raw mut (rtc6226_viddev_template))) as *mut video_device)) as *const core::ffi::c_void), (1232u64));
                                ((*(radio)).videodev).v4l2_dev = v4l2_dev;
                                ((*(radio)).videodev).ioctl_ops = (((&raw const (rtc6226_ioctl_ops))) as *const v4l2_ioctl_ops);
                                ((*(radio)).videodev).device_caps = (((17106176 as i32)) as u32);
                                video_set_drvdata((((&raw mut (*(radio)).videodev)) as *mut video_device), ((radio) as *mut core::ffi::c_void));
                                (*(radio)).buf_size = ((rds_buf).wrapping_mul((((3 as i32)) as u32)));
                                (*(radio)).buffer = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_noprof((((*(radio)).buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_noprof((((*(radio)).buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                                if (!(!((*(radio)).buffer).is_null())) {
                                    retval = ((5 as i32)).wrapping_neg();
                                    break '__lbl_err;
                                }
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_1: bool = true;
                                    '__kf_loop_1: loop {
                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((i) < ((13 as i32)))) { break '__kf_loop_1; }
                                        {
                                            spinlock_check((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
                                            (*((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                        }
                                        kfifo_alloc_rc = __kfifo_int_must_check_helper({ let mut __tmp: *mut kfifo = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset((i) as isize))) as *mut kfifo);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
__kfifo_alloc(__kfifo, (((256 as i32)) as u32), (1u64), (3264 as u32)) });
                                        if ((kfifo_alloc_rc) != ((0 as i32))) {
                                            { {
}
_printk(((b"\x013rtc6226: %s: failed allocating buffers %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_i2c_probe\0".as_ptr()) as *const u8), kfifo_alloc_rc) };
                                            retval = ((12 as i32)).wrapping_neg();
                                            break '__lbl_err_rds;
                                        }
                                    }
                                }
                                (*(radio)).wqueue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
                                (*(radio)).wqueue_scan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
                                (*(radio)).wqueue_rds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
                                (*(radio)).band = ((1 as i32)).wrapping_neg();
                                (*(radio)).wr_index = (0 as u32);
                                (*(radio)).rd_index = (0 as u32);
                                {
                                    __init_waitqueue_head((((&raw mut (*(radio)).event_queue)) as *mut wait_queue_head), ((b"&radio->event_queue\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
                                }
                                {
                                    __init_waitqueue_head((((&raw mut (*(radio)).read_queue)) as *mut wait_queue_head), ((b"&radio->read_queue\0".as_ptr()) as *const u8), (((&raw mut (__key__4))) as *mut lock_class_key));
                                }
                                {
                                    __init_waitqueue_head((((&raw mut (rtc6226_wq))) as *mut wait_queue_head), ((b"&rtc6226_wq\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
                                }
                                (*(radio)).wqueue = { { let mut _res__6: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__7: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__6 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"fmradio\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__6 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"fmradio\0".as_ptr()) as *mut u8));
}
_res__6 } };
                                if (!(!((*(radio)).wqueue).is_null())) {
                                    retval = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_rds;
                                }
                                (*(radio)).wqueue_scan = { { let mut _res__8: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__9: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__8 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"fmradioscan\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__8 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"fmradioscan\0".as_ptr()) as *mut u8));
}
_res__8 } };
                                if (!(!((*(radio)).wqueue_scan).is_null())) {
                                    retval = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_wqueue;
                                }
                                (*(radio)).wqueue_rds = { { let mut _res__10: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__11: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__10 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"fmradiords\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__10 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"fmradiords\0".as_ptr()) as *mut u8));
}
_res__10 } };
                                if (!(!((*(radio)).wqueue_rds).is_null())) {
                                    retval = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_wqueue_scan;
                                }
                                retval = video_register_device((((&raw mut (*(radio)).videodev)) as *mut video_device), (((2 as i32)) as u32), radio_nr);
                                if (retval) != 0 {
                                    { {
}
_dev_info((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Could not register video device\n\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_err_all;
                                }
                                i2c_set_clientdata(client, ((radio) as *mut core::ffi::c_void));
                                (0 as i32);
                                return (0 as i32);
                            } // label: err_all
                            destroy_workqueue((*(radio)).wqueue_rds);
                        } // label: err_wqueue_scan
                        destroy_workqueue((*(radio)).wqueue_scan);
                    } // label: err_wqueue
                    destroy_workqueue((*(radio)).wqueue);
                } // label: err_rds
                kfree((((*(radio)).buffer) as *const core::ffi::c_void));
            } // label: err
            video_device_release_empty((((&raw mut (*(radio)).videodev)) as *mut video_device));
        } // label: err_v4l2
        v4l2_device_unregister(v4l2_dev);
    } // label: err_vreg
    if ((((!(radio).is_null()) && (!((*(radio)).vioreg).is_null()))) && (!((*((*(radio)).vioreg)).reg).is_null())) {
        regulator_put((*((*(radio)).vioreg)).reg);
        devm_kfree((((&raw mut (*(client)).dev)) as *mut device), (((*(radio)).vioreg) as *const core::ffi::c_void));
    } else {
        regulator_put(viovreg);
    }
    if ((((!(radio).is_null()) && (!((*(radio)).vddreg).is_null()))) && (!((*((*(radio)).vddreg)).reg).is_null())) {
        regulator_put((*((*(radio)).vddreg)).reg);
        devm_kfree((((&raw mut (*(client)).dev)) as *mut device), (((*(radio)).vddreg) as *const core::ffi::c_void));
    } else {
        regulator_put(vddvreg);
    }
    kfree(((radio) as *const core::ffi::c_void));
    return retval;
    0 as i32
}

// source line 934
unsafe extern "C" fn rtc6226_i2c_remove(mut client: *mut i2c_client) {
    let mut radio: *mut rtc6226_device = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut rtc6226_device);
    free_irq((((*(client)).irq) as u32), ((radio) as *mut core::ffi::c_void));
    kfree((((*(radio)).buffer) as *const core::ffi::c_void));
    v4l2_ctrl_handler_free((((&raw mut (*(radio)).ctrl_handler)) as *mut v4l2_ctrl_handler));
    if (video_is_registered((((&raw mut (*(radio)).videodev)) as *mut video_device))) != 0 {
        video_unregister_device((((&raw mut (*(radio)).videodev)) as *mut video_device));
    }
    video_device_release_empty((((&raw mut (*(radio)).videodev)) as *mut video_device));
    v4l2_device_unregister((((&raw mut (*(radio)).v4l2_dev)) as *mut v4l2_device));
    kfree(((radio) as *const core::ffi::c_void));
    (0 as i32);
}

// source line 959
unsafe extern "C" fn rtc6226_i2c_suspend(mut dev: *mut device) -> i32 {
    let mut client: *mut i2c_client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
    let mut radio: *mut rtc6226_device = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut rtc6226_device);
    (0 as i32);
    return (0 as i32);
}

// source line 973
unsafe extern "C" fn rtc6226_i2c_resume(mut dev: *mut device) -> i32 {
    let mut client: *mut i2c_client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
    let mut radio: *mut rtc6226_device = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut rtc6226_device);
    (0 as i32);
    return (0 as i32);
}

// source line 1008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_i2c_init() -> i32 {
    (0 as i32);
    return i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (rtc6226_i2c_driver))) as *mut i2c_driver));
}

