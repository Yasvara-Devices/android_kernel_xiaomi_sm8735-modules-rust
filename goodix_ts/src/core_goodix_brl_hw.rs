// ===========================================================================
// LAYER 1: Module Core Logic — goodix_brl_hw
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_brl_hw.c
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
    pub static mut goodix_pen_btn_code: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((331 as i32)) as u32);
__init[1] = (((332 as i32)) as u32);
__init } };
    pub static mut brl_hw_ops: goodix_ts_hw_ops = unsafe { { let mut __init: goodix_ts_hw_ops = core::mem::zeroed();
__init.power_on = Some(brl_power_on);
__init.resume = Some(brl_resume);
__init.suspend = Some(brl_suspend);
__init.gesture = Some(brl_gesture);
__init.reset = Some(brl_reset);
__init.irq_enable = Some(brl_irq_enbale);
__init.read = Some(brl_read);
__init.write = Some(brl_write);
__init.send_cmd = Some(brl_send_cmd);
__init.send_config = Some(brl_send_config);
__init.read_config = Some(brl_read_config);
__init.read_version = Some(brl_read_version);
__init.get_ic_info = Some(brl_get_ic_info);
__init.esd_check = Some(brl_esd_check);
__init.event_handler = Some(brl_event_handler);
__init.after_event_handler = Some(brl_after_event_handler);
__init.get_capacitance_data = Some(brl_get_capacitance_data);
__init } };
}
use __globals::goodix_pen_btn_code;
use __globals::brl_hw_ops;

// source line 53
unsafe extern "C" fn brl_select_spi_mode(mut cd: *mut goodix_ts_core) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut w_value: u8 = (((1 as i32)) as u8);
    let mut r_value: u8 = 0 as u8;
    if (((((*((*(cd)).bus)).bus_type) == ((0 as i32)))) || ((((*((*(cd)).bus)).ic_type) != ((4 as i32))))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            (((*((*(cd)).hw_ops)).write).unwrap_unchecked())(cd, (((51456 as i32)) as u32), (((&raw mut (w_value))) as *mut u8), (((1 as i32)) as u32));
            ret = (((*((*(cd)).hw_ops)).read).unwrap_unchecked())(cd, (((51456 as i32)) as u32), (((&raw mut (r_value))) as *mut u8), (((1 as i32)) as u32));
            if (((!((ret) != 0))) && (((((r_value) as i32)) == (((w_value) as i32))))) {
                return (0 as i32);
            }
        }
    }
    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed switch SPI mode, ret:%d r_value:%02x\n\0".as_ptr()) as *const u8), ((b"brl_select_spi_mode\0".as_ptr()) as *const u8), (72 as i32), ret, ((r_value) as i32)) };
    return ((22 as i32)).wrapping_neg();
}

// source line 76
unsafe extern "C" fn brl_dev_confirm(mut cd: *mut goodix_ts_core) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    let mut ret: i32 = (0 as i32);
    let mut retry: i32 = (3 as i32);
    let mut tx_buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut rx_buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    memset((((((&raw mut (tx_buf))) as *mut u8)) as *mut core::ffi::c_void), (170 as i32), (8u64));
    '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        ret = (((*(hw_ops)).write).unwrap_unchecked())(cd, (((65536 as i32)) as u32), (((&raw mut (tx_buf))) as *mut u8), (((8u64)) as u32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, (((65536 as i32)) as u32), (((&raw mut (rx_buf))) as *mut u8), (((8u64)) as u32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        if (!((memcmp((((((&raw mut (tx_buf))) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (rx_buf))) as *mut u8)) as *const core::ffi::c_void), (8u64))) != 0)) {
            break '__kf_loop_1;
        }
        usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
    }
    if ((retry) < ((0 as i32))) {
        ret = ((22 as i32)).wrapping_neg();
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] device confirm failed, rx_buf:%*ph\n\0".as_ptr()) as *const u8), ((b"brl_dev_confirm\0".as_ptr()) as *const u8), (101 as i32), (8 as i32), (((&raw mut (rx_buf))) as *mut u8)) };
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] device connected\n\0".as_ptr()) as *const u8), ((b"brl_dev_confirm\0".as_ptr()) as *const u8), (104 as i32)) };
    return ret;
}

// source line 108
unsafe extern "C" fn brl_reset_after(mut cd: *mut goodix_ts_core) -> i32 {
    let mut reg_val: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut temp_buf: [u8; 12] = { let mut __init: [u8; 12] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    if (((*((*(cd)).bus)).ic_type) != ((4 as i32))) {
        return (0 as i32);
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] IN\n\0".as_ptr()) as *const u8), ((b"brl_reset_after\0".as_ptr()) as *const u8), (118 as i32)) };
    ret = brl_select_spi_mode(cd);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    retry = (10 as i32);
    '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
        (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        ret = (((*((*(cd)).hw_ops)).write).unwrap_unchecked())(cd, (((2 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((2 as i32)) as u32));
        { let __old = ret; let __nv = (__old | ((((*((*(cd)).hw_ops)).read).unwrap_unchecked())(cd, (((8192 as i32)) as u32), (((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((4 as i32)) as u32)))); ret = __nv; __nv };
        { let __old = ret; let __nv = (__old | ((((*((*(cd)).hw_ops)).read).unwrap_unchecked())(cd, (((8192 as i32)) as u32), (((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8), (((4 as i32)) as u32)))); ret = __nv; __nv };
        { let __old = ret; let __nv = (__old | ((((*((*(cd)).hw_ops)).read).unwrap_unchecked())(cd, (((8192 as i32)) as u32), (((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8), (((4 as i32)) as u32)))); ret = __nv; __nv };
        if (((((((!((ret) != 0))) && ((!((memcmp((((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0))))) && ((!((memcmp((((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0))))) && ((!((memcmp((((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)))) {
            break '__kf_loop_1;
        }
    }
    if ((retry) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed to hold cpu, status:%*ph\n\0".as_ptr()) as *const u8), ((b"brl_reset_after\0".as_ptr()) as *const u8), (141 as i32), (12 as i32), (((&raw mut (temp_buf))) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    retry = (5 as i32);
    '__kf_loop_2: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
        ret = (((*((*(cd)).hw_ops)).write).unwrap_unchecked())(cd, (((55303 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((1 as i32)) as u32));
        { let __old = ret; let __nv = (__old | ((((*((*(cd)).hw_ops)).read).unwrap_unchecked())(cd, (((55303 as i32)) as u32), (((&raw mut (temp_buf))) as *mut u8), (((1 as i32)) as u32)))); ret = __nv; __nv };
        if (((!((ret) != 0))) && ((((((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))))) {
            break '__kf_loop_2;
        }
    }
    if ((retry) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed to enable group0 clock, ret:%d status:%02x\n\0".as_ptr()) as *const u8), ((b"brl_reset_after\0".as_ptr()) as *const u8), (156 as i32), ret, (((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    retry = (5 as i32);
    '__kf_loop_3: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((119 as i32)) as u8);
        ret = (((*((*(cd)).hw_ops)).write).unwrap_unchecked())(cd, (((55302 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((1 as i32)) as u32));
        { let __old = ret; let __nv = (__old | ((((*((*(cd)).hw_ops)).read).unwrap_unchecked())(cd, (((55302 as i32)) as u32), (((&raw mut (temp_buf))) as *mut u8), (((1 as i32)) as u32)))); ret = __nv; __nv };
        if (((!((ret) != 0))) && ((((((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((119 as i32))))) {
            break '__kf_loop_3;
        }
    }
    if ((retry) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed to enable group1 clock, ret:%d status:%02x\n\0".as_ptr()) as *const u8), ((b"brl_reset_after\0".as_ptr()) as *const u8), (171 as i32), ret, (((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    retry = (5 as i32);
    '__kf_loop_4: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((60 as i32)) as u8);
        ret = (((*((*(cd)).hw_ops)).write).unwrap_unchecked())(cd, (((53254 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((1 as i32)) as u32));
        { let __old = ret; let __nv = (__old | ((((*((*(cd)).hw_ops)).read).unwrap_unchecked())(cd, (((53254 as i32)) as u32), (((&raw mut (temp_buf))) as *mut u8), (((1 as i32)) as u32)))); ret = __nv; __nv };
        if (((!((ret) != 0))) && ((((((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((60 as i32))))) {
            break '__kf_loop_4;
        }
    }
    if ((retry) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed to set D12, ret:%d status:%02x\n\0".as_ptr()) as *const u8), ((b"brl_reset_after\0".as_ptr()) as *const u8), (186 as i32), ret, (((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
    (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((250 as i32)) as u8);
    ret = (((*((*(cd)).hw_ops)).write).unwrap_unchecked())(cd, (((55304 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = brl_select_spi_mode(cd);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] OUT\n\0".as_ptr()) as *const u8), ((b"brl_reset_after\0".as_ptr()) as *const u8), (202 as i32)) };
    return (0 as i32);
}

// source line 209
unsafe extern "C" fn brl_power_on(mut cd: *mut goodix_ts_core, mut on: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut iovdd_gpio: i32 = 0 as i32;
    let mut avdd_gpio: i32 = 0 as i32;
    let mut reset_gpio: i32 = 0 as i32;
    '__lbl_power_off: {
        ret = (0 as i32);
        iovdd_gpio = ((*(cd)).board_data).iovdd_gpio;
        avdd_gpio = ((*(cd)).board_data).avdd_gpio;
        reset_gpio = ((*(cd)).board_data).reset_gpio;
        if on {
            if ((iovdd_gpio) > ((0 as i32))) {
                gpio_direction_output(((iovdd_gpio) as u32), (1 as i32));
            } else {
                if !((*(cd)).iovdd).is_null() {
                    if ((regulator_count_voltages((*(cd)).iovdd)) > ((0 as i32))) {
                        ret = regulator_set_load((*(cd)).iovdd, (30000 as i32));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Setting regulator load failed:%d\n\0".as_ptr()) as *const u8), ((b"brl_power_on\0".as_ptr()) as *const u8), (223 as i32), ret) };
                            break '__lbl_power_off;
                        }
                    }
                    ret = regulator_enable((*(cd)).iovdd);
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to enable iovdd:%d\n\0".as_ptr()) as *const u8), ((b"brl_power_on\0".as_ptr()) as *const u8), (229 as i32), ret) };
                        break '__lbl_power_off;
                    }
                }
            }
            usleep_range((((3000 as i32)) as u64), (((3100 as i32)) as u64));
            if ((avdd_gpio) > ((0 as i32))) {
                gpio_direction_output(((avdd_gpio) as u32), (1 as i32));
            } else {
                if !((*(cd)).avdd).is_null() {
                    ret = regulator_enable((*(cd)).avdd);
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to enable avdd:%d\n\0".as_ptr()) as *const u8), ((b"brl_power_on\0".as_ptr()) as *const u8), (239 as i32), ret) };
                        break '__lbl_power_off;
                    }
                }
            }
            gpio_direction_output(((((*(cd)).board_data).reset_gpio) as u32), (0 as i32));
            usleep_range((((15000 as i32)) as u64), (((15100 as i32)) as u64));
            gpio_direction_output(((((*(cd)).board_data).reset_gpio) as u32), (1 as i32));
            msleep((((100 as i32)) as u32));
            ret = brl_dev_confirm(cd);
            if ((ret) < ((0 as i32))) {
                break '__lbl_power_off;
            }
            ret = brl_reset_after(cd);
            if ((ret) < ((0 as i32))) {
                break '__lbl_power_off;
            }
            return (0 as i32);
        }
    } // label: power_off
    gpio_direction_output(((reset_gpio) as u32), (0 as i32));
    if ((iovdd_gpio) > ((0 as i32))) {
        gpio_direction_output(((iovdd_gpio) as u32), (0 as i32));
    } else {
        if !((*(cd)).iovdd).is_null() {
            regulator_disable((*(cd)).iovdd);
            if ((regulator_count_voltages((*(cd)).iovdd)) > ((0 as i32))) {
                regulator_set_load((*(cd)).iovdd, (20 as i32));
            }
        }
    }
    if ((avdd_gpio) > ((0 as i32))) {
        gpio_direction_output(((avdd_gpio) as u32), (0 as i32));
    } else {
        if !((*(cd)).avdd).is_null() {
            regulator_disable((*(cd)).avdd);
        }
    }
    return ret;
    0 as i32
}

// source line 276
unsafe extern "C" fn brl_suspend(mut cd: *mut goodix_ts_core) -> i32 {
    if ((((*((*(cd)).hw_ops)).power_on).unwrap_unchecked())(cd, ((0 as i32)) != 0)) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed power off\n\0".as_ptr()) as *const u8), ((b"brl_suspend\0".as_ptr()) as *const u8), (287 as i32)) };
    }
    return (0 as i32);
}

// source line 292
unsafe extern "C" fn brl_resume(mut cd: *mut goodix_ts_core) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = (((*((*(cd)).hw_ops)).power_on).unwrap_unchecked())(cd, ((1 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed power on\n\0".as_ptr()) as *const u8), ((b"brl_resume\0".as_ptr()) as *const u8), (301 as i32)) };
        return ret;
    }
    return ret;
}

// source line 311
unsafe extern "C" fn brl_gesture(mut cd: *mut goodix_ts_core, mut gesture_type: i32) -> i32 {
    let mut cmd: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    if (((*((*(cd)).bus)).ic_type) == ((4 as i32))) {
        (cmd).cmd = (((18 as i32)) as u8);
    } else {
        (cmd).cmd = (((166 as i32)) as u8);
    }
    (cmd).len = (((5 as i32)) as u8);
    (*((((&raw mut (cmd).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((gesture_type) as u8);
    if ((((*((*(cd)).hw_ops)).send_cmd).unwrap_unchecked())(cd, (((&raw mut (cmd))) as *mut goodix_ts_cmd))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed send gesture cmd\n\0".as_ptr()) as *const u8), ((b"brl_gesture\0".as_ptr()) as *const u8), (322 as i32)) };
    }
    return (0 as i32);
}

// source line 327
unsafe extern "C" fn brl_reset(mut cd: *mut goodix_ts_core, mut delay: i32) -> i32 {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] chip_reset\n\0".as_ptr()) as *const u8), ((b"brl_reset\0".as_ptr()) as *const u8), (329 as i32)) };
    gpio_direction_output(((((*(cd)).board_data).reset_gpio) as u32), (0 as i32));
    usleep_range((((2000 as i32)) as u64), (((2100 as i32)) as u64));
    gpio_direction_output(((((*(cd)).board_data).reset_gpio) as u32), (1 as i32));
    if ((delay) < ((20 as i32))) {
        usleep_range(((((delay).wrapping_mul((1000 as i32)))) as u64), ((((((delay).wrapping_mul((1000 as i32)))).wrapping_add((100 as i32)))) as u64));
    } else {
        msleep(((delay) as u32));
    }
    return brl_select_spi_mode(cd);
}

// source line 342
unsafe extern "C" fn brl_irq_enbale(mut cd: *mut goodix_ts_core, mut enable: bool) -> i32 {
    if (((((enable) as i32)) != 0) && ((!((atomic_cmpxchg((((&raw mut (*(cd)).irq_enabled)) as *mut atomic_t), (0 as i32), (1 as i32))) != 0)))) {
        enable_irq((((*(cd)).irq) as u32));
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Irq enabled\n\0".as_ptr()) as *const u8), ((b"brl_irq_enbale\0".as_ptr()) as *const u8), (346 as i32)) };
            }
        }
        return (0 as i32);
    }
    if (((!(enable))) && ((atomic_cmpxchg((((&raw mut (*(cd)).irq_enabled)) as *mut atomic_t), (1 as i32), (0 as i32))) != 0)) {
        disable_irq_nosync((((*(cd)).irq) as u32));
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Irq disabled\n\0".as_ptr()) as *const u8), ((b"brl_irq_enbale\0".as_ptr()) as *const u8), (352 as i32)) };
            }
        }
        return (0 as i32);
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] warning: irq depth imbalance!\n\0".as_ptr()) as *const u8), ((b"brl_irq_enbale\0".as_ptr()) as *const u8), (355 as i32)) };
    return (0 as i32);
}

// source line 359
unsafe extern "C" fn brl_read(mut cd: *mut goodix_ts_core, mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut bus: *mut goodix_bus_interface = (*(cd)).bus;
    return (((*(bus)).read).unwrap_unchecked())((*(bus)).dev, addr, data, len);
}

// source line 367
unsafe extern "C" fn brl_write(mut cd: *mut goodix_ts_core, mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut bus: *mut goodix_bus_interface = (*(cd)).bus;
    return (((*(bus)).write).unwrap_unchecked())((*(bus)).dev, addr, data, len);
}

// source line 383
unsafe extern "C" fn brl_send_cmd(mut cd: *mut goodix_ts_core, mut cmd: *mut goodix_ts_cmd) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cmd_ack: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    let mut misc: *mut goodix_ic_info_misc = (((&raw mut ((*(cd)).ic_info).misc)) as *mut goodix_ic_info_misc);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    (*(cmd)).state = (0 as u8);
    (*(cmd)).ack = (0 as u8);
    goodix_append_checksum(((((((goodix_ts_cmd::__fld_ptr_buf(((cmd) as *mut goodix_ts_cmd))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (((((*(cmd)).len) as i32)).wrapping_sub((2 as i32))), (0 as i32));
    {
        if debug_log_flag {
            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] cmd data %*ph\n\0".as_ptr()) as *const u8), ((b"brl_send_cmd\0".as_ptr()) as *const u8), (395 as i32), (((*(cmd)).len) as i32), ((((((goodix_ts_cmd::__fld_ptr_buf(((cmd) as *mut goodix_ts_cmd))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) };
        }
    }
    retry = (0 as i32);
    '__kf_loop_1: while (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((6 as i32))) {
        ret = (((*(hw_ops)).write).unwrap_unchecked())(cd, goodix_ic_info_misc::__fld_get_cmd_addr(((misc) as *const goodix_ic_info_misc)), ((goodix_ts_cmd::__fld_ptr_buf(((cmd) as *mut goodix_ts_cmd))) as *mut u8), (((16u64)) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed write command\n\0".as_ptr()) as *const u8), ((b"brl_send_cmd\0".as_ptr()) as *const u8), (402 as i32)) };
            return ret;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
                ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, goodix_ic_info_misc::__fld_get_cmd_addr(((misc) as *const goodix_ic_info_misc)), ((goodix_ts_cmd::__fld_ptr_buf((((&raw mut (cmd_ack))) as *mut goodix_ts_cmd))) as *mut u8), (((16u64)) as u32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed read command ack, %d\n\0".as_ptr()) as *const u8), ((b"brl_send_cmd\0".as_ptr()) as *const u8), (410 as i32), ret) };
                    return ret;
                }
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] cmd ack data %*ph\n\0".as_ptr()) as *const u8), ((b"brl_send_cmd\0".as_ptr()) as *const u8), (414 as i32), (((16u64)) as i32), ((goodix_ts_cmd::__fld_ptr_buf((((&raw mut (cmd_ack))) as *mut goodix_ts_cmd))) as *mut u8)) };
                    }
                }
                if (((((cmd_ack).ack) as i32)) == ((128 as i32))) {
                    msleep((((40 as i32)) as u32));
                    return (0 as i32);
                }
                if (((((((cmd_ack).ack) as i32)) == ((2 as i32)))) || ((((((cmd_ack).ack) as i32)) == ((0 as i32))))) {
                    usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
                    continue '__kf_loop_2;
                }
                if (((((cmd_ack).ack) as i32)) == ((3 as i32))) {
                    usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
                }
                usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
                break '__kf_loop_2;
            }
        }
    }
    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get valid cmd ack\n\0".as_ptr()) as *const u8), ((b"brl_send_cmd\0".as_ptr()) as *const u8), (430 as i32)) };
    return ((22 as i32)).wrapping_neg();
}

// source line 467
unsafe extern "C" fn wait_cmd_status(mut cd: *mut goodix_ts_core, mut target_status: u8, mut retry: i32) -> i32 {
    let mut cmd_ack: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    let mut misc: *mut goodix_ic_info_misc = (((&raw mut ((*(cd)).ic_info).misc)) as *mut goodix_ic_info_misc);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (retry))) { break '__kf_loop_1; }
            ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, goodix_ic_info_misc::__fld_get_cmd_addr(((misc) as *const goodix_ic_info_misc)), ((goodix_ts_cmd::__fld_ptr_buf((((&raw mut (cmd_ack))) as *mut goodix_ts_cmd))) as *mut u8), (((16u64)) as u32));
            if (((!((ret) != 0))) && ((((((cmd_ack).state) as i32)) == (((target_status) as i32))))) {
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] status check pass\n\0".as_ptr()) as *const u8), ((b"wait_cmd_status\0".as_ptr()) as *const u8), (479 as i32)) };
                    }
                }
                return (0 as i32);
            }
            {
                if debug_log_flag {
                    { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] cmd buf %*ph\n\0".as_ptr()) as *const u8), ((b"wait_cmd_status\0".as_ptr()) as *const u8), (482 as i32), (((16u64)) as i32), ((goodix_ts_cmd::__fld_ptr_buf((((&raw mut (cmd_ack))) as *mut goodix_ts_cmd))) as *mut u8)) };
                }
            }
            msleep((((20 as i32)) as u32));
        }
    }
    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] cmd status not ready, retry %d, ack 0x%x, status 0x%x, ret %d\n\0".as_ptr()) as *const u8), ((b"wait_cmd_status\0".as_ptr()) as *const u8), (487 as i32), i, (((cmd_ack).ack) as i32), (((cmd_ack).state) as i32), ret) };
    return ((22 as i32)).wrapping_neg();
}

// source line 491
unsafe extern "C" fn send_cfg_cmd(mut cd: *mut goodix_ts_core, mut cfg_cmd: *mut goodix_ts_cmd) -> i32 {
    let mut ret: i32 = (((*((*(cd)).hw_ops)).send_cmd).unwrap_unchecked())(cd, cfg_cmd);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed write cfg prepare cmd %d\n\0".as_ptr()) as *const u8), ((b"send_cfg_cmd\0".as_ptr()) as *const u8), (498 as i32), ret) };
        return ret;
    }
    ret = wait_cmd_status(cd, (((128 as i32)) as u8), (20 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed wait for fw ready for config, %d\n\0".as_ptr()) as *const u8), ((b"send_cfg_cmd\0".as_ptr()) as *const u8), (504 as i32), ret) };
        return ret;
    }
    return (0 as i32);
}

// source line 510
unsafe extern "C" fn brl_send_config(mut cd: *mut goodix_ts_core, mut cfg: *mut u8, mut len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cfg_head_len: u16 = 0 as u16;
    let mut cfg_cmd: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    let mut misc: *mut goodix_ic_info_misc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_info_misc);
    let mut hw_ops: *mut goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_hw_ops);
    let mut cfg_head: *mut goodix_config_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_config_head);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        cfg_head_len = (((64 as u64)) as u16);
        misc = (((&raw mut ((*(cd)).ic_info).misc)) as *mut goodix_ic_info_misc);
        hw_ops = (*(cd)).hw_ops;
        cfg_head = ((cfg) as *mut goodix_config_head);
        if (((!(!(cd).is_null()))) || ((!(!(cfg).is_null())))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] input parameter is NULL\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (521 as i32)) };
            return ((22 as i32)).wrapping_neg();
        } else {
            if ((len) > (((goodix_ic_info_misc::__fld_get_fw_buffer_max_len(((misc) as *const goodix_ic_info_misc))) as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] config len exceed limit %d > %d\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (525 as i32), len, ((goodix_ic_info_misc::__fld_get_fw_buffer_max_len(((misc) as *const goodix_ic_info_misc))) as i32)) };
                return ((22 as i32)).wrapping_neg();
            } else {
                if ((len) < (((cfg_head_len) as i32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] config buffer size %d smaller than header size %d\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (529 as i32), len, ((cfg_head_len) as i32)) };
                    return ((22 as i32)).wrapping_neg();
                } else {
                    if ((len) != (((((cfg_head_len) as i32)).wrapping_add(((goodix_config_head::__fld_get_cfg_len(((cfg_head) as *const goodix_config_head))) as i32))))) {
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] config buffer size %d not equal to head %d + cfg_len %d\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (533 as i32), len, ((cfg_head_len) as i32), ((goodix_config_head::__fld_get_cfg_len(((cfg_head) as *const goodix_config_head))) as i32)) };
                        return ((22 as i32)).wrapping_neg();
                    } else {
                        if (checksum_cmp(((cfg) as *const u8), ((cfg_head_len) as i32), (0 as i32))) != 0 {
                            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] config head checksum error\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (536 as i32)) };
                            return ((22 as i32)).wrapping_neg();
                        } else {
                            if (checksum_cmp((((cfg).wrapping_offset((((cfg_head_len) as i32)) as isize)) as *const u8), ((goodix_config_head::__fld_get_cfg_len(((cfg_head) as *const goodix_config_head))) as i32), (1 as i32))) != 0 {
                                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] config body checksum error\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (539 as i32)) };
                                return ((22 as i32)).wrapping_neg();
                            }
                        }
                    }
                }
            }
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (cfg_cmd).len = (((4 as i32)) as u8);
        (cfg_cmd).cmd = (((4 as i32)) as u8);
        ret = send_cfg_cmd(cd, (((&raw mut (cfg_cmd))) as *mut goodix_ts_cmd));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed write cfg prepare cmd %d\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (551 as i32), ret) };
            break '__lbl_exit;
        }
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] try send config to 0x%x, len %d\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (555 as i32), goodix_ic_info_misc::__fld_get_fw_buffer_addr(((misc) as *const goodix_ic_info_misc)), len) };
            }
        }
        ret = (((*(hw_ops)).write).unwrap_unchecked())(cd, goodix_ic_info_misc::__fld_get_fw_buffer_addr(((misc) as *const goodix_ic_info_misc)), cfg, ((len) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed write config data, %d\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (558 as i32), ret) };
            break '__lbl_exit;
        }
        ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, goodix_ic_info_misc::__fld_get_fw_buffer_addr(((misc) as *const goodix_ic_info_misc)), tmp_buf, ((len) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed read back config data\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (563 as i32)) };
            break '__lbl_exit;
        }
        if (memcmp(((cfg) as *const core::ffi::c_void), ((tmp_buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] config data read back compare file\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (568 as i32)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        memset(((((goodix_ts_cmd::__fld_ptr_buf((((&raw mut (cfg_cmd))) as *mut goodix_ts_cmd))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (cfg_cmd).len = (((4 as i32)) as u8);
        (cfg_cmd).cmd = (((5 as i32)) as u8);
        ret = send_cfg_cmd(cd, (((&raw mut (cfg_cmd))) as *mut goodix_ts_cmd));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed send config data ready cmd %d\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (578 as i32), ret) };
        }
    } // label: exit
    memset(((((goodix_ts_cmd::__fld_ptr_buf((((&raw mut (cfg_cmd))) as *mut goodix_ts_cmd))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (cfg_cmd).len = (((4 as i32)) as u8);
    (cfg_cmd).cmd = (((6 as i32)) as u8);
    if (send_cfg_cmd(cd, (((&raw mut (cfg_cmd))) as *mut goodix_ts_cmd))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed send config write end command\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (585 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    if (!((ret) != 0)) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success send config\n\0".as_ptr()) as *const u8), ((b"brl_send_config\0".as_ptr()) as *const u8), (590 as i32)) };
        msleep((((100 as i32)) as u32));
    }
    kfree(((tmp_buf) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 601
unsafe extern "C" fn brl_read_config(mut cd: *mut goodix_ts_core, mut cfg: *mut u8, mut size: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cfg_cmd: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    let mut misc: *mut goodix_ic_info_misc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_info_misc);
    let mut hw_ops: *mut goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_hw_ops);
    let mut cfg_head: goodix_config_head = core::mem::zeroed::<goodix_config_head>();
    '__lbl_exit: {
        misc = (((&raw mut ((*(cd)).ic_info).misc)) as *mut goodix_ic_info_misc);
        hw_ops = (*(cd)).hw_ops;
        if (((!(!(cfg).is_null()))) || ((((64u64)) > (((size) as u64))))) {
            return ((22 as i32)).wrapping_neg();
        }
        (cfg_cmd).len = (((4 as i32)) as u8);
        (cfg_cmd).cmd = (((7 as i32)) as u8);
        ret = send_cfg_cmd(cd, (((&raw mut (cfg_cmd))) as *mut goodix_ts_cmd));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed send config read prepare command\n\0".as_ptr()) as *const u8), ((b"brl_read_config\0".as_ptr()) as *const u8), (616 as i32)) };
            return ret;
        }
        ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, goodix_ic_info_misc::__fld_get_fw_buffer_addr(((misc) as *const goodix_ic_info_misc)), (((&raw mut (cfg_head).buf)) as *mut u8), (((64u64)) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed read config head %d\n\0".as_ptr()) as *const u8), ((b"brl_read_config\0".as_ptr()) as *const u8), (623 as i32), ret) };
            break '__lbl_exit;
        }
        if (checksum_cmp((((((&raw mut (cfg_head).buf)) as *mut u8)) as *const u8), (((64u64)) as i32), (0 as i32))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] config head checksum error\n\0".as_ptr()) as *const u8), ((b"brl_read_config\0".as_ptr()) as *const u8), (628 as i32)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        goodix_config_head::__fld_set_cfg_len((((&raw mut (cfg_head))) as *mut goodix_config_head), goodix_config_head::__fld_get_cfg_len((((&raw mut (cfg_head))) as *const goodix_config_head)));
        if ((((((goodix_config_head::__fld_get_cfg_len((((&raw mut (cfg_head))) as *const goodix_config_head))) as i32)) > (((goodix_ic_info_misc::__fld_get_fw_buffer_max_len(((misc) as *const goodix_ic_info_misc))) as i32)))) || (((((goodix_config_head::__fld_get_cfg_len((((&raw mut (cfg_head))) as *const goodix_config_head))) as i32)) > (size)))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] cfg len exceed buffer size %d > %d\n\0".as_ptr()) as *const u8), ((b"brl_read_config\0".as_ptr()) as *const u8), (637 as i32), ((goodix_config_head::__fld_get_cfg_len((((&raw mut (cfg_head))) as *const goodix_config_head))) as i32), ((goodix_ic_info_misc::__fld_get_fw_buffer_max_len(((misc) as *const goodix_ic_info_misc))) as i32)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        memcpy(((cfg) as *mut core::ffi::c_void), (((((&raw mut (cfg_head).buf)) as *mut u8)) as *const core::ffi::c_void), (64u64));
        ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, ((((((goodix_ic_info_misc::__fld_get_fw_buffer_addr(((misc) as *const goodix_ic_info_misc))) as u64)).wrapping_add((64u64)))) as u32), (cfg).wrapping_offset(((64u64)) as isize), ((goodix_config_head::__fld_get_cfg_len((((&raw mut (cfg_head))) as *const goodix_config_head))) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed read cfg pack, %d\n\0".as_ptr()) as *const u8), ((b"brl_read_config\0".as_ptr()) as *const u8), (646 as i32), ret) };
            break '__lbl_exit;
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] config len %d\n\0".as_ptr()) as *const u8), ((b"brl_read_config\0".as_ptr()) as *const u8), (650 as i32), ((goodix_config_head::__fld_get_cfg_len((((&raw mut (cfg_head))) as *const goodix_config_head))) as i32)) };
        if (checksum_cmp((((cfg).wrapping_offset(((64u64)) as isize)) as *const u8), ((goodix_config_head::__fld_get_cfg_len((((&raw mut (cfg_head))) as *const goodix_config_head))) as i32), (1 as i32))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] config body checksum error\n\0".as_ptr()) as *const u8), ((b"brl_read_config\0".as_ptr()) as *const u8), (653 as i32)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success read config data: len %zu\n\0".as_ptr()) as *const u8), ((b"brl_read_config\0".as_ptr()) as *const u8), (658 as i32), ((((goodix_config_head::__fld_get_cfg_len((((&raw mut (cfg_head))) as *const goodix_config_head))) as u64)).wrapping_add((64u64)))) };
    } // label: exit
    memset(((((goodix_ts_cmd::__fld_ptr_buf((((&raw mut (cfg_cmd))) as *mut goodix_ts_cmd))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (cfg_cmd).len = (((4 as i32)) as u8);
    (cfg_cmd).cmd = (((8 as i32)) as u8);
    if (send_cfg_cmd(cd, (((&raw mut (cfg_cmd))) as *mut goodix_ts_cmd))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed send config read finish command\n\0".as_ptr()) as *const u8), ((b"brl_read_config\0".as_ptr()) as *const u8), (664 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    if (ret) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    return ((((((goodix_config_head::__fld_get_cfg_len((((&raw mut (cfg_head))) as *const goodix_config_head))) as u64)).wrapping_add((64u64)))) as i32);
    0 as i32
}

// source line 679
unsafe extern "C" fn brl_read_version(mut cd: *mut goodix_ts_core, mut version: *mut goodix_fw_version) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut fw_addr: u32 = 0 as u32;
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    let mut buf: [u8; 28] = { let mut __init: [u8; 28] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut temp_pid: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((*((*(cd)).bus)).ic_type) == ((4 as i32))) {
        fw_addr = (((65548 as i32)) as u32);
    } else {
        fw_addr = (((65556 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, fw_addr, (((&raw mut (buf))) as *mut u8), (((28u64)) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] read fw version: %d, retry %d\n\0".as_ptr()) as *const u8), ((b"brl_read_version\0".as_ptr()) as *const u8), (696 as i32), ret, i) };
                ret = ((1 as i32)).wrapping_neg();
                usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
                continue '__kf_loop_1;
            }
            if (!((checksum_cmp((((((&raw mut (buf))) as *mut u8)) as *const u8), (((28u64)) as i32), (0 as i32))) != 0)) {
                break '__kf_loop_1;
            }
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid fw version: checksum error!\n\0".as_ptr()) as *const u8), ((b"brl_read_version\0".as_ptr()) as *const u8), (705 as i32)) };
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] fw version:%*ph\n\0".as_ptr()) as *const u8), ((b"brl_read_version\0".as_ptr()) as *const u8), (706 as i32), (((28u64)) as i32), (((&raw mut (buf))) as *mut u8)) };
            ret = ((2 as i32)).wrapping_neg();
            usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
        }
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get valied fw version\n\0".as_ptr()) as *const u8), ((b"brl_read_version\0".as_ptr()) as *const u8), (711 as i32)) };
        return ret;
    }
    memcpy(((version) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), (28u64));
    memcpy((((((&raw mut (temp_pid))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(version)).rom_pid)) as *mut u8)) as *const core::ffi::c_void), (6u64));
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] rom_pid:%s\n\0".as_ptr()) as *const u8), ((b"brl_read_version\0".as_ptr()) as *const u8), (716 as i32), (((&raw mut (temp_pid))) as *mut u8)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] rom_vid:%*ph\n\0".as_ptr()) as *const u8), ((b"brl_read_version\0".as_ptr()) as *const u8), (718 as i32), (((3u64)) as i32), (((&raw mut (*(version)).rom_vid)) as *mut u8)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] pid:%s\n\0".as_ptr()) as *const u8), ((b"brl_read_version\0".as_ptr()) as *const u8), (719 as i32), (((&raw mut (*(version)).patch_pid)) as *mut u8)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] vid:%*ph\n\0".as_ptr()) as *const u8), ((b"brl_read_version\0".as_ptr()) as *const u8), (721 as i32), (((4u64)) as i32), (((&raw mut (*(version)).patch_vid)) as *mut u8)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] sensor_id:%d\n\0".as_ptr()) as *const u8), ((b"brl_read_version\0".as_ptr()) as *const u8), (722 as i32), (((*(version)).sensor_id) as i32)) };
    return (0 as i32);
}

// source line 729
unsafe extern "C" fn convert_ic_info(mut info: *mut goodix_ic_info, mut data: *const u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut version: *mut goodix_ic_info_version = (((&raw mut (*(info)).version)) as *mut goodix_ic_info_version);
    let mut feature: *mut goodix_ic_info_feature = (((&raw mut (*(info)).feature)) as *mut goodix_ic_info_feature);
    let mut parm: *mut goodix_ic_info_param = (((&raw mut (*(info)).parm)) as *mut goodix_ic_info_param);
    let mut misc: *mut goodix_ic_info_misc = (((&raw mut (*(info)).misc)) as *mut goodix_ic_info_misc);
    goodix_ic_info::__fld_set_length(((info) as *mut goodix_ic_info), __le16_to_cpup(((((data) as *mut u16)) as *const u16)));
    { let __old = data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); data = __nv; __nv };
    memcpy(((version) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (16u64));
    goodix_ic_info_version::__fld_set_config_id(((version) as *mut goodix_ic_info_version), goodix_ic_info_version::__fld_get_config_id(((version) as *const goodix_ic_info_version)));
    { let __old = data; let __nv = __old.wrapping_offset(((16u64)) as isize); data = __nv; __nv };
    memcpy(((feature) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (10u64));
    goodix_ic_info_feature::__fld_set_freqhop_feature(((feature) as *mut goodix_ic_info_feature), goodix_ic_info_feature::__fld_get_freqhop_feature(((feature) as *const goodix_ic_info_feature)));
    goodix_ic_info_feature::__fld_set_calibration_feature(((feature) as *mut goodix_ic_info_feature), goodix_ic_info_feature::__fld_get_calibration_feature(((feature) as *const goodix_ic_info_feature)));
    goodix_ic_info_feature::__fld_set_gesture_feature(((feature) as *mut goodix_ic_info_feature), goodix_ic_info_feature::__fld_get_gesture_feature(((feature) as *const goodix_ic_info_feature)));
    goodix_ic_info_feature::__fld_set_side_touch_feature(((feature) as *mut goodix_ic_info_feature), goodix_ic_info_feature::__fld_get_side_touch_feature(((feature) as *const goodix_ic_info_feature)));
    goodix_ic_info_feature::__fld_set_stylus_feature(((feature) as *mut goodix_ic_info_feature), goodix_ic_info_feature::__fld_get_stylus_feature(((feature) as *const goodix_ic_info_feature)));
    { let __old = data; let __nv = __old.wrapping_offset(((10u64)) as isize); data = __nv; __nv };
    (*(parm)).drv_num = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
    (*(parm)).sen_num = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
    (*(parm)).button_num = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
    (*(parm)).force_num = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
    (*(parm)).active_scan_rate_num = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
    if (((((*(parm)).active_scan_rate_num) as i32)) > ((8 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid scan rate num %d > %d\n\0".as_ptr()) as *const u8), ((b"convert_ic_info\0".as_ptr()) as *const u8), (764 as i32), (((*(parm)).active_scan_rate_num) as i32), (8 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(parm)).active_scan_rate_num) as i32)))) { break '__kf_loop_1; }
            (*(((goodix_ic_info_param::__fld_ptr_active_scan_rate(((parm) as *mut goodix_ic_info_param))) as *mut u16)).wrapping_offset((i) as isize)) = __le16_to_cpup((((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize)) as *mut u16)) as *const u16));
        }
    }
    { let __old = data; let __nv = __old.wrapping_offset(((((((*(parm)).active_scan_rate_num) as i32)).wrapping_mul((2 as i32)))) as isize); data = __nv; __nv };
    (*(parm)).mutual_freq_num = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
    if (((((*(parm)).mutual_freq_num) as i32)) > ((8 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid mntual freq num %d > %d\n\0".as_ptr()) as *const u8), ((b"convert_ic_info\0".as_ptr()) as *const u8), (775 as i32), (((*(parm)).mutual_freq_num) as i32), (8 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(parm)).mutual_freq_num) as i32)))) { break '__kf_loop_2; }
            (*(((goodix_ic_info_param::__fld_ptr_mutual_freq(((parm) as *mut goodix_ic_info_param))) as *mut u16)).wrapping_offset((i) as isize)) = __le16_to_cpup((((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize)) as *mut u16)) as *const u16));
        }
    }
    { let __old = data; let __nv = __old.wrapping_offset(((((((*(parm)).mutual_freq_num) as i32)).wrapping_mul((2 as i32)))) as isize); data = __nv; __nv };
    (*(parm)).self_tx_freq_num = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
    if (((((*(parm)).self_tx_freq_num) as i32)) > ((8 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid tx freq num %d > %d\n\0".as_ptr()) as *const u8), ((b"convert_ic_info\0".as_ptr()) as *const u8), (786 as i32), (((*(parm)).self_tx_freq_num) as i32), (8 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(parm)).self_tx_freq_num) as i32)))) { break '__kf_loop_3; }
            (*(((goodix_ic_info_param::__fld_ptr_self_tx_freq(((parm) as *mut goodix_ic_info_param))) as *mut u16)).wrapping_offset((i) as isize)) = __le16_to_cpup((((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize)) as *mut u16)) as *const u16));
        }
    }
    { let __old = data; let __nv = __old.wrapping_offset(((((((*(parm)).self_tx_freq_num) as i32)).wrapping_mul((2 as i32)))) as isize); data = __nv; __nv };
    (*(parm)).self_rx_freq_num = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
    if (((((*(parm)).self_rx_freq_num) as i32)) > ((8 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid rx freq num %d > %d\n\0".as_ptr()) as *const u8), ((b"convert_ic_info\0".as_ptr()) as *const u8), (797 as i32), (((*(parm)).self_rx_freq_num) as i32), (8 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(parm)).self_rx_freq_num) as i32)))) { break '__kf_loop_4; }
            (*(((goodix_ic_info_param::__fld_ptr_self_rx_freq(((parm) as *mut goodix_ic_info_param))) as *mut u16)).wrapping_offset((i) as isize)) = __le16_to_cpup((((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize)) as *mut u16)) as *const u16));
        }
    }
    { let __old = data; let __nv = __old.wrapping_offset(((((((*(parm)).self_rx_freq_num) as i32)).wrapping_mul((2 as i32)))) as isize); data = __nv; __nv };
    (*(parm)).stylus_freq_num = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
    if (((((*(parm)).stylus_freq_num) as i32)) > ((8 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid stylus freq num %d > %d\n\0".as_ptr()) as *const u8), ((b"convert_ic_info\0".as_ptr()) as *const u8), (808 as i32), (((*(parm)).stylus_freq_num) as i32), (8 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(parm)).stylus_freq_num) as i32)))) { break '__kf_loop_5; }
            (*(((goodix_ic_info_param::__fld_ptr_stylus_freq(((parm) as *mut goodix_ic_info_param))) as *mut u16)).wrapping_offset((i) as isize)) = __le16_to_cpup((((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize)) as *mut u16)) as *const u16));
        }
    }
    { let __old = data; let __nv = __old.wrapping_offset(((((((*(parm)).stylus_freq_num) as i32)).wrapping_mul((2 as i32)))) as isize); data = __nv; __nv };
    memcpy(((misc) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (114u64));
    goodix_ic_info_misc::__fld_set_cmd_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_cmd_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_cmd_max_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_cmd_max_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_cmd_reply_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_cmd_reply_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_cmd_reply_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_cmd_reply_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_fw_state_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_fw_state_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_fw_state_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_fw_state_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_fw_buffer_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_fw_buffer_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_fw_buffer_max_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_fw_buffer_max_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_frame_data_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_frame_data_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_frame_data_head_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_frame_data_head_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_fw_attr_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_fw_attr_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_fw_log_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_fw_log_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_stylus_struct_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_stylus_struct_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_mutual_struct_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_mutual_struct_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_self_struct_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_self_struct_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_noise_struct_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_noise_struct_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_touch_data_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_touch_data_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_touch_data_head_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_touch_data_head_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_point_struct_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_point_struct_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_mutual_rawdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_mutual_rawdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_mutual_diffdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_mutual_diffdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_mutual_refdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_mutual_refdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_self_rawdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_self_rawdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_self_diffdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_self_diffdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_self_refdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_self_refdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_iq_rawdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_iq_rawdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_iq_refdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_iq_refdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_im_rawdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_im_rawdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_im_readata_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_im_readata_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_noise_rawdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_noise_rawdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_noise_rawdata_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_noise_rawdata_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_stylus_rawdata_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_stylus_rawdata_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_stylus_rawdata_len(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_stylus_rawdata_len(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_noise_data_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_noise_data_addr(((misc) as *const goodix_ic_info_misc)));
    goodix_ic_info_misc::__fld_set_esd_addr(((misc) as *mut goodix_ic_info_misc), goodix_ic_info_misc::__fld_get_esd_addr(((misc) as *const goodix_ic_info_misc)));
    return (0 as i32);
}

// source line 857
unsafe extern "C" fn print_ic_info(mut ic_info: *mut goodix_ic_info) {
    let mut version: *mut goodix_ic_info_version = (((&raw mut (*(ic_info)).version)) as *mut goodix_ic_info_version);
    let mut feature: *mut goodix_ic_info_feature = (((&raw mut (*(ic_info)).feature)) as *mut goodix_ic_info_feature);
    let mut parm: *mut goodix_ic_info_param = (((&raw mut (*(ic_info)).parm)) as *mut goodix_ic_info_param);
    let mut misc: *mut goodix_ic_info_misc = (((&raw mut (*(ic_info)).misc)) as *mut goodix_ic_info_misc);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ic_info_length:                %d\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (865 as i32), ((goodix_ic_info::__fld_get_length(((ic_info) as *const goodix_ic_info))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] info_customer_id:              0x%01X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (867 as i32), (((*(version)).info_customer_id) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] info_version_id:               0x%01X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (869 as i32), (((*(version)).info_version_id) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ic_die_id:                     0x%01X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (871 as i32), (((*(version)).ic_die_id) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ic_version_id:                 0x%01X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (873 as i32), (((*(version)).ic_version_id) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] config_id:                     0x%4X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (875 as i32), goodix_ic_info_version::__fld_get_config_id(((version) as *const goodix_ic_info_version))) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] config_version:                0x%01X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (877 as i32), (((*(version)).config_version) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] frame_data_customer_id:        0x%01X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (879 as i32), (((*(version)).frame_data_customer_id) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] frame_data_version_id:         0x%01X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (881 as i32), (((*(version)).frame_data_version_id) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] touch_data_customer_id:        0x%01X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (883 as i32), (((*(version)).touch_data_customer_id) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] touch_data_version_id:         0x%01X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (885 as i32), (((*(version)).touch_data_version_id) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] freqhop_feature:               0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (888 as i32), ((goodix_ic_info_feature::__fld_get_freqhop_feature(((feature) as *const goodix_ic_info_feature))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] calibration_feature:           0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (890 as i32), ((goodix_ic_info_feature::__fld_get_calibration_feature(((feature) as *const goodix_ic_info_feature))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] gesture_feature:               0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (892 as i32), ((goodix_ic_info_feature::__fld_get_gesture_feature(((feature) as *const goodix_ic_info_feature))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] side_touch_feature:            0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (894 as i32), ((goodix_ic_info_feature::__fld_get_side_touch_feature(((feature) as *const goodix_ic_info_feature))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] stylus_feature:                0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (896 as i32), ((goodix_ic_info_feature::__fld_get_stylus_feature(((feature) as *const goodix_ic_info_feature))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Drv*Sen,Button,Force num:      %d x %d, %d, %d\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (900 as i32), (((*(parm)).drv_num) as i32), (((*(parm)).sen_num) as i32), (((*(parm)).button_num) as i32), (((*(parm)).force_num) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Cmd:                           0x%04X, %d\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (903 as i32), goodix_ic_info_misc::__fld_get_cmd_addr(((misc) as *const goodix_ic_info_misc)), ((goodix_ic_info_misc::__fld_get_cmd_max_len(((misc) as *const goodix_ic_info_misc))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Cmd-Reply:                     0x%04X, %d\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (905 as i32), goodix_ic_info_misc::__fld_get_cmd_reply_addr(((misc) as *const goodix_ic_info_misc)), ((goodix_ic_info_misc::__fld_get_cmd_reply_len(((misc) as *const goodix_ic_info_misc))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] FW-State:                      0x%04X, %d\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (907 as i32), goodix_ic_info_misc::__fld_get_fw_state_addr(((misc) as *const goodix_ic_info_misc)), ((goodix_ic_info_misc::__fld_get_fw_state_len(((misc) as *const goodix_ic_info_misc))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] FW-Buffer:                     0x%04X, %d\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (909 as i32), goodix_ic_info_misc::__fld_get_fw_buffer_addr(((misc) as *const goodix_ic_info_misc)), ((goodix_ic_info_misc::__fld_get_fw_buffer_max_len(((misc) as *const goodix_ic_info_misc))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Touch-Data:                    0x%04X, %d\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (911 as i32), goodix_ic_info_misc::__fld_get_touch_data_addr(((misc) as *const goodix_ic_info_misc)), ((goodix_ic_info_misc::__fld_get_touch_data_head_len(((misc) as *const goodix_ic_info_misc))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] point_struct_len:              %d\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (913 as i32), ((goodix_ic_info_misc::__fld_get_point_struct_len(((misc) as *const goodix_ic_info_misc))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] mutual_rawdata_addr:           0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (915 as i32), goodix_ic_info_misc::__fld_get_mutual_rawdata_addr(((misc) as *const goodix_ic_info_misc))) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] mutual_diffdata_addr:          0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (917 as i32), goodix_ic_info_misc::__fld_get_mutual_diffdata_addr(((misc) as *const goodix_ic_info_misc))) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] self_rawdata_addr:             0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (919 as i32), goodix_ic_info_misc::__fld_get_self_rawdata_addr(((misc) as *const goodix_ic_info_misc))) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] self_diffdata_addr:            0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (921 as i32), goodix_ic_info_misc::__fld_get_self_diffdata_addr(((misc) as *const goodix_ic_info_misc))) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] stylus_rawdata_addr:           0x%04X, %d\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (923 as i32), goodix_ic_info_misc::__fld_get_stylus_rawdata_addr(((misc) as *const goodix_ic_info_misc)), ((goodix_ic_info_misc::__fld_get_stylus_rawdata_len(((misc) as *const goodix_ic_info_misc))) as i32)) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] esd_addr:                      0x%04X\n\0".as_ptr()) as *const u8), ((b"print_ic_info\0".as_ptr()) as *const u8), (925 as i32), goodix_ic_info_misc::__fld_get_esd_addr(((misc) as *const goodix_ic_info_misc))) };
}

// source line 928
unsafe extern "C" fn brl_get_ic_info(mut cd: *mut goodix_ts_core, mut ic_info: *mut goodix_ic_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut length: u16 = (0 as u16);
    let mut ic_addr: u32 = 0 as u32;
    let mut afe_data: [u8; 1024] = { let mut __init: [u8; 1024] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    if (((*((*(cd)).bus)).ic_type) == ((4 as i32))) {
        ic_addr = (((65640 as i32)) as u32);
    } else {
        ic_addr = (((65648 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, ic_addr, (((((&raw mut (length))) as *mut u16)) as *mut u8), (((2u64)) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] failed get ic info length, %d\n\0".as_ptr()) as *const u8), ((b"brl_get_ic_info\0".as_ptr()) as *const u8), (946 as i32), ret) };
                usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
                continue '__kf_loop_1;
            }
            length = length;
            if ((((length) as i32)) >= ((1024 as i32))) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid ic info length %d, retry %d\n\0".as_ptr()) as *const u8), ((b"brl_get_ic_info\0".as_ptr()) as *const u8), (953 as i32), ((length) as i32), i) };
                continue '__kf_loop_1;
            }
            ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, ic_addr, (((&raw mut (afe_data))) as *mut u8), ((length) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] failed get ic info data, %d\n\0".as_ptr()) as *const u8), ((b"brl_get_ic_info\0".as_ptr()) as *const u8), (959 as i32), ret) };
                usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
                continue '__kf_loop_1;
            }
            if (is_risk_data((((((&raw mut (afe_data))) as *mut u8)) as *const u8), ((length) as i32))) != 0 {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] fw info data invalid\n\0".as_ptr()) as *const u8), ((b"brl_get_ic_info\0".as_ptr()) as *const u8), (965 as i32)) };
                usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
                continue '__kf_loop_1;
            }
            if (checksum_cmp((((((&raw mut (afe_data))) as *mut u8)) as *const u8), ((length) as i32), (0 as i32))) != 0 {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] fw info checksum error!\n\0".as_ptr()) as *const u8), ((b"brl_get_ic_info\0".as_ptr()) as *const u8), (971 as i32)) };
                usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
                continue '__kf_loop_1;
            }
            break '__kf_loop_1;
        }
    }
    if ((i) == ((3 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get ic info\n\0".as_ptr()) as *const u8), ((b"brl_get_ic_info\0".as_ptr()) as *const u8), (978 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = convert_ic_info(ic_info, (((((&raw mut (afe_data))) as *mut u8)) as *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] convert ic info encounter error\n\0".as_ptr()) as *const u8), ((b"brl_get_ic_info\0".as_ptr()) as *const u8), (984 as i32)) };
        return ret;
    }
    print_ic_info(ic_info);
    if (((((!((goodix_ic_info_misc::__fld_get_cmd_addr((((&raw mut (*(ic_info)).misc)) as *const goodix_ic_info_misc))) != 0))) || ((!((goodix_ic_info_misc::__fld_get_fw_buffer_addr((((&raw mut (*(ic_info)).misc)) as *const goodix_ic_info_misc))) != 0))))) || ((!((goodix_ic_info_misc::__fld_get_touch_data_addr((((&raw mut (*(ic_info)).misc)) as *const goodix_ic_info_misc))) != 0)))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] cmd_addr fw_buf_addr and touch_data_addr is null\n\0".as_ptr()) as *const u8), ((b"brl_get_ic_info\0".as_ptr()) as *const u8), (993 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1001
unsafe extern "C" fn brl_esd_check(mut cd: *mut goodix_ts_core) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut esd_addr: u32 = 0 as u32;
    let mut esd_value: u8 = 0 as u8;
    if (!((goodix_ic_info_misc::__fld_get_esd_addr((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) != 0)) {
        return (0 as i32);
    }
    esd_addr = goodix_ic_info_misc::__fld_get_esd_addr((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc));
    ret = (((*((*(cd)).hw_ops)).read).unwrap_unchecked())(cd, esd_addr, (((&raw mut (esd_value))) as *mut u8), (((1 as i32)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get esd value, %d\n\0".as_ptr()) as *const u8), ((b"brl_esd_check\0".as_ptr()) as *const u8), (1013 as i32), ret) };
        return ret;
    }
    if ((((esd_value) as i32)) == ((170 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] esd check failed, 0x%x\n\0".as_ptr()) as *const u8), ((b"brl_esd_check\0".as_ptr()) as *const u8), (1018 as i32), ((esd_value) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    esd_value = (((170 as i32)) as u8);
    ret = (((*((*(cd)).hw_ops)).write).unwrap_unchecked())(cd, esd_addr, (((&raw mut (esd_value))) as *mut u8), (((1 as i32)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed refrash esd value\n\0".as_ptr()) as *const u8), ((b"brl_esd_check\0".as_ptr()) as *const u8), (1024 as i32)) };
        return ret;
    }
    return (0 as i32);
}

// source line 1040
unsafe extern "C" fn goodix_parse_finger(mut touch_data: *mut goodix_touch_data, mut buf: *mut u8, mut touch_num: i32) {
    let mut id: u32 = (0 as u32);
    let mut x: u32 = (0 as u32);
    let mut y: u32 = (0 as u32);
    let mut w: u32 = (0 as u32);
    let mut coor_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    coor_data = ((((buf).wrapping_offset(((8 as i32)) as isize))) as *mut u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (touch_num))) { break '__kf_loop_1; }
            id = (((((((((*(coor_data).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))) as u32);
            if ((id) >= ((((10 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid finger id =%d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_finger\0".as_ptr()) as *const u8), (1051 as i32), id) };
                (*(touch_data)).touch_num = (0 as i32);
                return;
            }
            x = ((__le16_to_cpup((((((coor_data).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *const u16))) as u32);
            y = ((__le16_to_cpup((((((coor_data).wrapping_offset(((4 as i32)) as isize)) as *mut u16)) as *const u16))) as u32);
            w = ((__le16_to_cpup((((((coor_data).wrapping_offset(((6 as i32)) as isize)) as *mut u16)) as *const u16))) as u32);
            ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((id) as isize))).status = (2 as i32);
            ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((id) as isize))).x = x;
            ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((id) as isize))).y = y;
            ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((id) as isize))).w = w;
            { let __old = coor_data; let __nv = __old.wrapping_offset(((8 as i32)) as isize); coor_data = __nv; __nv };
        }
    }
    (*(touch_data)).touch_num = touch_num;
}

// source line 1068
unsafe extern "C" fn goodix_parse_pen(mut pen_data: *mut goodix_pen_data, mut buf: *mut u8, mut touch_num: i32) {
    let mut id: u32 = (0 as u32);
    let mut cur_key_map: u8 = (0 as u8);
    let mut coor_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut x_angle: i16 = 0 as i16;
    let mut y_angle: i16 = 0 as i16;
    let mut i: i32 = 0 as i32;
    ((*(pen_data)).coords).tool_type = (320 as i32);
    if (touch_num) != 0 {
        ((*(pen_data)).coords).status = (2 as i32);
        coor_data = ((((buf).wrapping_offset(((8 as i32)) as isize))) as *mut u8);
        id = (((((((((*(coor_data).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))) as u32);
        ((*(pen_data)).coords).x = ((__le16_to_cpup((((((coor_data).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *const u16))) as u32);
        ((*(pen_data)).coords).y = ((__le16_to_cpup((((((coor_data).wrapping_offset(((4 as i32)) as isize)) as *mut u16)) as *const u16))) as u32);
        ((*(pen_data)).coords).p = ((__le16_to_cpup((((((coor_data).wrapping_offset(((6 as i32)) as isize)) as *mut u16)) as *const u16))) as u32);
        x_angle = ((__le16_to_cpup((((((coor_data).wrapping_offset(((8 as i32)) as isize)) as *mut u16)) as *const u16))) as i16);
        y_angle = ((__le16_to_cpup((((((coor_data).wrapping_offset(((10 as i32)) as isize)) as *mut u16)) as *const u16))) as i16);
        ((*(pen_data)).coords).tilt_x = (({ let __a: i32 = ((x_angle) as i32); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as i8);
        ((*(pen_data)).coords).tilt_y = (({ let __a: i32 = ((y_angle) as i32); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as i8);
    } else {
        ((*(pen_data)).coords).status = (1 as i32);
    }
    cur_key_map = (((((((((*(buf).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((15 as i32)))) >> (((1 as i32)) as u32))) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(pen_data)).keys)) as *mut goodix_ts_key)).wrapping_offset((i) as isize))).code = (((*((((&raw mut (goodix_pen_btn_code))) as *mut u32)).wrapping_offset((i) as isize))) as i32);
            if (!((((((cur_key_map) as i32)) & ((((1 as i32)) << ((i) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (*(pen_data)).keys)) as *mut goodix_ts_key)).wrapping_offset((i) as isize))).status = (2 as i32);
        }
    }
}

// source line 1104
unsafe extern "C" fn goodix_touch_handler(mut cd: *mut goodix_ts_core, mut ts_event: *mut goodix_ts_event, mut pre_buf: *mut u8, mut pre_buf_len: u32) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    let mut misc: *mut goodix_ic_info_misc = (((&raw mut ((*(cd)).ic_info).misc)) as *mut goodix_ic_info_misc);
    let mut touch_data: *mut goodix_touch_data = (((&raw mut (*(ts_event)).touch_data)) as *mut goodix_touch_data);
    let mut pen_data: *mut goodix_pen_data = (((&raw mut (*(ts_event)).pen_data)) as *mut goodix_pen_data);
    static mut buffer: [u8; 90] = [0 as u8; 90];
    let mut touch_num: u8 = (0 as u8);
    let mut ret: i32 = (0 as i32);
    let mut point_type: u8 = (0 as u8);
    static mut pre_finger_num: u8 = 0 as u8;
    static mut pre_pen_num: u8 = 0 as u8;
    memset(((ts_event) as *mut core::ffi::c_void), (0 as i32), (268u64));
    memcpy((((((&raw mut (buffer))) as *mut u8)) as *mut core::ffi::c_void), ((pre_buf) as *const core::ffi::c_void), ((pre_buf_len) as u64));
    touch_num = (((((((*((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((15 as i32)))) as u8);
    if ((((touch_num) as i32)) > ((10 as i32))) {
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] invalid touch num %d\n\0".as_ptr()) as *const u8), ((b"goodix_touch_handler\0".as_ptr()) as *const u8), (1128 as i32), ((touch_num) as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if core::hint::unlikely(((((touch_num) as i32)) > ((2 as i32)))) {
        ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, ((goodix_ic_info_misc::__fld_get_touch_data_addr(((misc) as *const goodix_ic_info_misc))).wrapping_add(pre_buf_len)), (((((((&raw mut (buffer))) as *mut u8)).wrapping_offset((pre_buf_len) as isize))) as *mut u8), ((((((((touch_num) as i32)).wrapping_sub((2 as i32)))).wrapping_mul((8 as i32)))) as u32));
        if (ret) != 0 {
            {
                if debug_log_flag {
                    { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] failed get touch data\n\0".as_ptr()) as *const u8), ((b"goodix_touch_handler\0".as_ptr()) as *const u8), (1138 as i32)) };
                }
            }
            return ret;
        }
    }
    (((*(hw_ops)).after_event_handler).unwrap_unchecked())(cd);
    if ((((touch_num) as i32)) > ((0 as i32))) {
        point_type = (((((((*((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) & ((15 as i32)))) as u8);
        if ((((((point_type) as i32)) == ((3 as i32)))) || (((((point_type) as i32)) == ((1 as i32))))) {
            ret = checksum_cmp((((((((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *const u8), (18 as i32), (0 as i32));
            if (ret) != 0 {
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] touch data checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_touch_handler\0".as_ptr()) as *const u8), (1154 as i32)) };
                    }
                }
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] data:%*ph\n\0".as_ptr()) as *const u8), ((b"goodix_touch_handler\0".as_ptr()) as *const u8), (1156 as i32), (18 as i32), (((((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        } else {
            ret = checksum_cmp((((((((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *const u8), ((((((touch_num) as i32)).wrapping_mul((8 as i32)))).wrapping_add((2 as i32))), (0 as i32));
            if (ret) != 0 {
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] touch data checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_touch_handler\0".as_ptr()) as *const u8), (1164 as i32)) };
                    }
                }
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] data:%*ph\n\0".as_ptr()) as *const u8), ((b"goodix_touch_handler\0".as_ptr()) as *const u8), (1167 as i32), ((((((touch_num) as i32)).wrapping_mul((8 as i32)))).wrapping_add((2 as i32))), (((((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    if ((((((touch_num) as i32)) > ((0 as i32)))) && (((((((point_type) as i32)) == ((3 as i32)))) || (((((point_type) as i32)) == ((1 as i32))))))) {
        if (pre_finger_num) != 0 {
            (*(ts_event)).event_type = (((1 as i32)) as u32);
            goodix_parse_finger(touch_data, (((&raw mut (buffer))) as *mut u8), (0 as i32));
            pre_finger_num = (0 as u8);
        } else {
            pre_pen_num = (((1 as i32)) as u8);
            (*(ts_event)).event_type = (((2 as i32)) as u32);
            goodix_parse_pen(pen_data, (((&raw mut (buffer))) as *mut u8), ((touch_num) as i32));
        }
    } else {
        if (pre_pen_num) != 0 {
            (*(ts_event)).event_type = (((2 as i32)) as u32);
            goodix_parse_pen(pen_data, (((&raw mut (buffer))) as *mut u8), (0 as i32));
            pre_pen_num = (0 as u8);
        } else {
            (*(ts_event)).event_type = (((1 as i32)) as u32);
            goodix_parse_finger(touch_data, (((&raw mut (buffer))) as *mut u8), ((touch_num) as i32));
            pre_finger_num = touch_num;
        }
    }
    if ((((((*((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((1 as i32)))) != 0 {
        if debug_log_flag {
            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] TODO add custom info process function\n\0".as_ptr()) as *const u8), ((b"goodix_touch_handler\0".as_ptr()) as *const u8), (1200 as i32)) };
        }
    }
    return (0 as i32);
}

// source line 1205
unsafe extern "C" fn brl_event_handler(mut cd: *mut goodix_ts_core, mut ts_event: *mut goodix_ts_event) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    let mut misc: *mut goodix_ic_info_misc = (((&raw mut ((*(cd)).ic_info).misc)) as *mut goodix_ic_info_misc);
    let mut pre_read_len: i32 = 0 as i32;
    let mut pre_buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut event_status: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    pre_read_len = (26 as i32);
    ret = (((*(hw_ops)).read).unwrap_unchecked())(cd, goodix_ic_info_misc::__fld_get_touch_data_addr(((misc) as *const goodix_ic_info_misc)), (((&raw mut (pre_buf))) as *mut u8), ((pre_read_len) as u32));
    if (ret) != 0 {
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] failed get event head data\n\0".as_ptr()) as *const u8), ((b"brl_event_handler\0".as_ptr()) as *const u8), (1220 as i32)) };
            }
        }
        return ret;
    }
    if (((((*((((&raw mut (pre_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] invalid touch head\n\0".as_ptr()) as *const u8), ((b"brl_event_handler\0".as_ptr()) as *const u8), (1225 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (checksum_cmp((((((&raw mut (pre_buf))) as *mut u8)) as *const u8), (8 as i32), (0 as i32))) != 0 {
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] touch head checksum err[%*ph]\n\0".as_ptr()) as *const u8), ((b"brl_event_handler\0".as_ptr()) as *const u8), (1231 as i32), (8 as i32), (((&raw mut (pre_buf))) as *mut u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    event_status = (*((((&raw mut (pre_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    if (((((event_status) as i32)) & ((128 as i32)))) != 0 {
        return goodix_touch_handler(cd, ts_event, (((&raw mut (pre_buf))) as *mut u8), ((pre_read_len) as u32));
    }
    if (((((event_status) as i32)) & ((64 as i32)))) != 0 {
        (*(ts_event)).event_type = (((4 as i32)) as u32);
        if (((((*((((&raw mut (pre_buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((1 as i32))) {
            (*(ts_event)).request_code = (((1 as i32)) as u8);
        } else {
            if (((((*((((&raw mut (pre_buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((3 as i32))) {
                (*(ts_event)).request_code = (((3 as i32)) as u8);
            } else {
                if debug_log_flag {
                    { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] unsupported request code 0x%x\n\0".as_ptr()) as *const u8), ((b"brl_event_handler\0".as_ptr()) as *const u8), (1247 as i32), (((*((((&raw mut (pre_buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) };
                }
            }
        }
    }
    if (((((event_status) as i32)) & ((32 as i32)))) != 0 {
        (*(ts_event)).event_type = (((8 as i32)) as u32);
        (*(ts_event)).gesture_type = (*((((&raw mut (pre_buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize));
        memcpy((((((&raw mut (*(ts_event)).gesture_data)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (pre_buf))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
    }
    (((*(hw_ops)).after_event_handler).unwrap_unchecked())(cd);
    return (0 as i32);
}

// source line 1262
unsafe extern "C" fn brl_after_event_handler(mut cd: *mut goodix_ts_core) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    let mut misc: *mut goodix_ic_info_misc = (((&raw mut ((*(cd)).ic_info).misc)) as *mut goodix_ic_info_misc);
    let mut sync_clean: u8 = (0 as u8);
    if (*(cd)).tools_ctrl_sync {
        return (0 as i32);
    }
    return (((*(hw_ops)).write).unwrap_unchecked())(cd, goodix_ic_info_misc::__fld_get_touch_data_addr(((misc) as *const goodix_ic_info_misc)), (((&raw mut (sync_clean))) as *mut u8), (((1 as i32)) as u32));
}

// source line 1274
unsafe extern "C" fn brld_get_framedata(mut cd: *mut goodix_ts_core, mut info: *mut ts_rawdata_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut val: u8 = 0 as u8;
    let mut retry: i32 = (20 as i32);
    let mut frame_head: *mut frame_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut frame_head);
    let mut frame_buf: [u8; 1700] = core::mem::zeroed::<[u8; 1700]>();
    let mut cur_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut flag_addr: u32 = goodix_ic_info_misc::__fld_get_frame_data_addr((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc));
    val = (0 as u8);
    ret = brl_write(cd, flag_addr, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] clean touch event failed, exit!\n\0".as_ptr()) as *const u8), ((b"brld_get_framedata\0".as_ptr()) as *const u8), (1289 as i32)) };
        return ret;
    }
    '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        usleep_range((((2000 as i32)) as u64), (((2100 as i32)) as u64));
        ret = brl_read(cd, flag_addr, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
        if (((!((ret) != 0))) && ((((((val) as i32)) & ((128 as i32)))) != 0)) {
            break '__kf_loop_1;
        }
    }
    if ((retry) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] framedata is not ready val:0x%02x, exit!\n\0".as_ptr()) as *const u8), ((b"brld_get_framedata\0".as_ptr()) as *const u8), (1300 as i32), ((val) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = brl_read(cd, flag_addr, (((&raw mut (frame_buf))) as *mut u8), (((1700 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] read frame data failed\n\0".as_ptr()) as *const u8), ((b"brld_get_framedata\0".as_ptr()) as *const u8), (1306 as i32)) };
        return ret;
    }
    if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32), (0 as i32))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame head checksum error\n\0".as_ptr()) as *const u8), ((b"brld_get_framedata\0".as_ptr()) as *const u8), (1312 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    frame_head = (((((&raw mut (frame_buf))) as *mut u8)) as *mut frame_head);
    if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((frame_head::__fld_get_cur_frame_len(((frame_head) as *const frame_head))) as i32), (1 as i32))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame body checksum error\n\0".as_ptr()) as *const u8), ((b"brld_get_framedata\0".as_ptr()) as *const u8), (1319 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cur_ptr = (((&raw mut (frame_buf))) as *mut u8);
    { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
    { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_attr_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
    { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_log_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
    memcpy(((((((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((*(info)).used_size) as isize)) as *mut u8)) as *mut core::ffi::c_void), (((cur_ptr).wrapping_offset(((8 as i32)) as isize)) as *const core::ffi::c_void), ((((((goodix_ic_info_misc::__fld_get_mutual_struct_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)).wrapping_sub((8 as i32)))) as u64));
    return (0 as i32);
}

// source line 1332
unsafe extern "C" fn brld_get_cap_data(mut cd: *mut goodix_ts_core, mut info: *mut ts_rawdata_info) -> i32 {
    let mut temp_cmd: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    let mut tx: i32 = 0 as i32;
    let mut rx: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        tx = (((((*(cd)).ic_info).parm).drv_num) as i32);
        rx = (((((*(cd)).ic_info).parm).sen_num) as i32);
        size = ((tx).wrapping_mul(rx));
        brl_irq_enbale(cd, ((0 as i32)) != 0);
        goodix_ts_blocking_notify((((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((0 as i32)) as isize)) = ((rx) as i16);
        (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((1 as i32)) as isize)) = ((tx) as i16);
        (*(info)).used_size = (2 as i32);
        (temp_cmd).cmd = (((144 as i32)) as u8);
        (*((((&raw mut (temp_cmd).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((129 as i32)) as u8);
        (temp_cmd).len = (((5 as i32)) as u8);
        ret = brl_send_cmd(cd, (((&raw mut (temp_cmd))) as *mut goodix_ts_cmd));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] report rawdata failed, exit!\n\0".as_ptr()) as *const u8), ((b"brld_get_cap_data\0".as_ptr()) as *const u8), (1354 as i32)) };
            break '__lbl_exit;
        }
        ret = brld_get_framedata(cd, info);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] brld get rawdata failed\n\0".as_ptr()) as *const u8), ((b"brld_get_cap_data\0".as_ptr()) as *const u8), (1360 as i32)) };
            break '__lbl_exit;
        }
        goodix_rotate_abcd2cbad(tx, rx, (((((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((*(info)).used_size) as isize))) as *mut i16));
        { let __lp = ((&raw mut (*(info)).used_size)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(size); *__lp = __nv; __nv };
        (temp_cmd).cmd = (((144 as i32)) as u8);
        (*((((&raw mut (temp_cmd).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((130 as i32)) as u8);
        (temp_cmd).len = (((5 as i32)) as u8);
        ret = brl_send_cmd(cd, (((&raw mut (temp_cmd))) as *mut goodix_ts_cmd));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] report diffdata failed, exit!\n\0".as_ptr()) as *const u8), ((b"brld_get_cap_data\0".as_ptr()) as *const u8), (1371 as i32)) };
            break '__lbl_exit;
        }
        ret = brld_get_framedata(cd, info);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] brld get diffdata failed\n\0".as_ptr()) as *const u8), ((b"brld_get_cap_data\0".as_ptr()) as *const u8), (1377 as i32)) };
            break '__lbl_exit;
        }
        goodix_rotate_abcd2cbad(tx, rx, (((((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((*(info)).used_size) as isize))) as *mut i16));
        { let __lp = ((&raw mut (*(info)).used_size)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(size); *__lp = __nv; __nv };
    } // label: exit
    (temp_cmd).cmd = (((144 as i32)) as u8);
    (*((((&raw mut (temp_cmd).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (temp_cmd).len = (((5 as i32)) as u8);
    brl_send_cmd(cd, (((&raw mut (temp_cmd))) as *mut goodix_ts_cmd));
    brl_irq_enbale(cd, ((1 as i32)) != 0);
    goodix_ts_blocking_notify((((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1396
unsafe extern "C" fn brl_get_capacitance_data(mut cd: *mut goodix_ts_core, mut info: *mut ts_rawdata_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut temp_cmd: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    let mut flag_addr: u32 = 0 as u32;
    let mut raw_addr: u32 = 0 as u32;
    let mut diff_addr: u32 = 0 as u32;
    let mut tx: i32 = 0 as i32;
    let mut rx: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut val: u8 = 0 as u8;
    '__lbl_exit: {
        retry = (20 as i32);
        flag_addr = goodix_ic_info_misc::__fld_get_touch_data_addr((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc));
        raw_addr = goodix_ic_info_misc::__fld_get_mutual_rawdata_addr((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc));
        diff_addr = goodix_ic_info_misc::__fld_get_mutual_diffdata_addr((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc));
        tx = (((((*(cd)).ic_info).parm).drv_num) as i32);
        rx = (((((*(cd)).ic_info).parm).sen_num) as i32);
        size = ((tx).wrapping_mul(rx));
        if (!(!(info).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] input null ptr\n\0".as_ptr()) as *const u8), ((b"brl_get_capacitance_data\0".as_ptr()) as *const u8), (1411 as i32)) };
            return ((5 as i32)).wrapping_neg();
        }
        if (((*((*(cd)).bus)).ic_type) == ((6 as i32))) {
            return brld_get_cap_data(cd, info);
        }
        brl_irq_enbale(cd, ((0 as i32)) != 0);
        goodix_ts_blocking_notify((((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        (temp_cmd).cmd = (((2 as i32)) as u8);
        (temp_cmd).len = (((4 as i32)) as u8);
        ret = brl_send_cmd(cd, (((&raw mut (temp_cmd))) as *mut goodix_ts_cmd));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] switch rawdata mode failed, exit!\n\0".as_ptr()) as *const u8), ((b"brl_get_capacitance_data\0".as_ptr()) as *const u8), (1427 as i32)) };
            break '__lbl_exit;
        }
        val = (0 as u8);
        ret = brl_write(cd, flag_addr, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] clean touch event failed, exit!\n\0".as_ptr()) as *const u8), ((b"brl_get_capacitance_data\0".as_ptr()) as *const u8), (1435 as i32)) };
            break '__lbl_exit;
        }
        '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
            usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
            ret = brl_read(cd, flag_addr, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
            if (((!((ret) != 0))) && ((((((val) as i32)) & ((128 as i32)))) != 0)) {
                break '__kf_loop_1;
            }
        }
        if ((retry) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] rawdata is not ready val:0x%02x, exit!\n\0".as_ptr()) as *const u8), ((b"brl_get_capacitance_data\0".as_ptr()) as *const u8), (1446 as i32), ((val) as i32)) };
            break '__lbl_exit;
        }
        (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((0 as i32)) as isize)) = ((rx) as i16);
        (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((1 as i32)) as isize)) = ((tx) as i16);
        (*(info)).used_size = (2 as i32);
        ret = brl_read(cd, raw_addr, (((((((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((*(info)).used_size) as isize))) as *mut i16)) as *mut u8), ((((((size) as u64)).wrapping_mul((2u64)))) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] obtian raw_data failed, exit!\n\0".as_ptr()) as *const u8), ((b"brl_get_capacitance_data\0".as_ptr()) as *const u8), (1458 as i32)) };
            break '__lbl_exit;
        }
        goodix_rotate_abcd2cbad(tx, rx, (((((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((*(info)).used_size) as isize))) as *mut i16));
        { let __lp = ((&raw mut (*(info)).used_size)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(size); *__lp = __nv; __nv };
        ret = brl_read(cd, diff_addr, (((((((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((*(info)).used_size) as isize))) as *mut i16)) as *mut u8), ((((((size) as u64)).wrapping_mul((2u64)))) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] obtian diff_data failed, exit!\n\0".as_ptr()) as *const u8), ((b"brl_get_capacitance_data\0".as_ptr()) as *const u8), (1467 as i32)) };
            break '__lbl_exit;
        }
        goodix_rotate_abcd2cbad(tx, rx, (((((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((*(info)).used_size) as isize))) as *mut i16));
        { let __lp = ((&raw mut (*(info)).used_size)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(size); *__lp = __nv; __nv };
    } // label: exit
    (temp_cmd).cmd = (0 as u8);
    (temp_cmd).len = (((4 as i32)) as u8);
    brl_send_cmd(cd, (((&raw mut (temp_cmd))) as *mut goodix_ts_cmd));
    val = (0 as u8);
    brl_write(cd, flag_addr, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
    brl_irq_enbale(cd, ((1 as i32)) != 0);
    goodix_ts_blocking_notify((((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_get_hw_ops() -> *mut goodix_ts_hw_ops {
    return (((&raw mut (brl_hw_ops))) as *mut goodix_ts_hw_ops);
}

