// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_iris33
// Source: qcom/opensource/video-driver/driver/variant/iris33/src/msm_vidc_iris33.c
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
    pub static mut iris33_ops: msm_vidc_venus_ops = unsafe { { let mut __init: msm_vidc_venus_ops = core::mem::zeroed();
__init.boot_firmware = Some(__boot_firmware_iris33);
__init.raise_interrupt = Some(__raise_interrupt_iris33);
__init.clear_interrupt = Some(__clear_interrupt_iris33);
__init.power_on = Some(__power_on_iris33);
__init.power_off = Some(__power_off_iris33);
__init.prepare_pc = Some(__prepare_pc_iris33);
__init.watchdog = Some(__watchdog_iris33);
__init.noc_error_info = Some(__noc_error_info_iris33);
__init.switch_gdsc_mode = Some(__switch_gdsc_mode_iris33);
__init } };
    pub static mut msm_session_ops: msm_vidc_session_ops = unsafe { { let mut __init: msm_vidc_session_ops = core::mem::zeroed();
__init.buffer_size = Some(msm_buffer_size_iris33);
__init.min_count = Some(msm_buffer_min_count_iris33);
__init.extra_count = Some(msm_buffer_extra_count_iris33);
__init.ring_buf_count = Some(msm_vidc_ring_buf_count_iris33);
__init.calc_freq = Some(msm_vidc_calc_freq_iris33);
__init.calc_bw = Some(msm_vidc_calc_bw_iris33);
__init.decide_work_route = Some(msm_vidc_decide_work_route_iris33);
__init.decide_work_mode = Some(msm_vidc_decide_work_mode_iris33);
__init.decide_quality_mode = Some(msm_vidc_decide_quality_mode_iris33);
__init } };
}
use __globals::iris33_ops;
use __globals::msm_session_ops;

// source line 161
unsafe extern "C" fn __interrupt_init_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut mask_val: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    rc = __read_register(core, (((720912 as i32)) as u32), (((&raw mut (mask_val))) as *mut u32));
    if (rc) != 0 {
        return rc;
    }
    { let __old = mask_val; let __nv = (__old & ((((!((12 as i32)))) as u32))); mask_val = __nv; __nv };
    rc = __write_register(core, (((720912 as i32)) as u32), mask_val);
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 181
unsafe extern "C" fn __get_device_region_info(mut core: *mut msm_vidc_core, mut min_dev_addr: *mut u32, mut dev_reg_size: *mut u32) -> i32 {
    let mut min_addr: u32 = 0 as u32;
    let mut max_addr: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (!(((*(core)).device_region_tbl_count) != 0)) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: device region not available\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__get_device_region_info\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    min_addr = (4294967295 as u32);
    max_addr = (0 as u32);
    {
        count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((*(core)).device_region_tbl_count))) { break '__kf_loop_1; }
            if ((((*((*(core)).device_region_tbl).wrapping_offset((count) as isize))).dev_addr) > (max_addr)) {
                max_addr = ((((*((*(core)).device_region_tbl).wrapping_offset((count) as isize))).dev_addr).wrapping_add(((*((*(core)).device_region_tbl).wrapping_offset((count) as isize))).size));
            }
            if ((((*((*(core)).device_region_tbl).wrapping_offset((count) as isize))).dev_addr) < (min_addr)) {
                min_addr = ((*((*(core)).device_region_tbl).wrapping_offset((count) as isize))).dev_addr;
            }
        }
    }
    if ((((min_addr) == ((4294967295 as u32)))) || (((max_addr) == ((0 as u32))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid device region\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__get_device_region_info\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(min_dev_addr)) = min_addr;
    (*(dev_reg_size)) = ((max_addr).wrapping_sub(min_addr));
    return rc;
}

// source line 212
unsafe extern "C" fn __program_bootup_registers_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut min_dev_reg_addr: u32 = (0 as u32);
    let mut dev_reg_size: u32 = (0 as u32);
    let mut value: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    value = ((*(core)).iface_q_table).align_device_addr;
    rc = __write_register(core, (((655460 as i32)) as u32), value);
    if (rc) != 0 {
        return rc;
    }
    value = (((3145728 as u64)) as u32);
    rc = __write_register(core, (((655464 as i32)) as u32), value);
    if (rc) != 0 {
        return rc;
    }
    value = ((*(core)).iface_q_table).align_device_addr;
    rc = __write_register(core, (((655444 as i32)) as u32), value);
    if (rc) != 0 {
        return rc;
    }
    rc = __write_register(core, (((655440 as i32)) as u32), (((1 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    if (((*(core)).mmap_buf).align_device_addr) != 0 {
        value = ((*(core)).mmap_buf).align_device_addr;
        rc = __write_register(core, (((655456 as i32)) as u32), value);
        if (rc) != 0 {
            return rc;
        }
    } else {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: skip mmap buffer programming\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__program_bootup_registers_iris33\0".as_ptr()) as *const u8)) };
            }
        }
    }
    rc = __get_device_region_info(core, (((&raw mut (min_dev_reg_addr))) as *mut u32), (((&raw mut (dev_reg_size))) as *mut u32));
    if (rc) != 0 {
        return rc;
    }
    if (((min_dev_reg_addr) != 0) && ((dev_reg_size) != 0)) {
        rc = __write_register(core, (((655396 as i32)) as u32), min_dev_reg_addr);
        if (rc) != 0 {
            return rc;
        }
        rc = __write_register(core, (((655400 as i32)) as u32), dev_reg_size);
        if (rc) != 0 {
            return rc;
        }
    } else {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: skip device region programming\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__program_bootup_registers_iris33\0".as_ptr()) as *const u8)) };
            }
        }
    }
    if (((*(core)).sfr).align_device_addr) != 0 {
        value = ((((*(core)).sfr).align_device_addr).wrapping_add((((1 as i32)) as u32)));
        rc = __write_register(core, (((655452 as i32)) as u32), value);
        if (rc) != 0 {
            return rc;
        }
    }
    return (0 as i32);
}

// source line 276
unsafe extern "C" fn is_iris33_hw_power_collapsed(mut core: *mut msm_vidc_core) -> bool {
    let mut rc: i32 = (0 as i32);
    let mut value: u32 = (0 as u32);
    let mut pwr_status: u32 = (0 as u32);
    rc = __read_register(core, (((721024 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (rc) != 0 {
        return ((0 as i32)) != 0;
    }
    pwr_status = ((((((value) as u64)) & ((2 as u64)))) as u32);
    return ((if (pwr_status) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 290
unsafe extern "C" fn __power_off_iris33_hardware(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut value: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut pwr_collapsed: bool = false;
    let mut sense0_low: u32 = 0 as u32;
    let mut sense0_high: u32 = 0 as u32;
    let mut sense1_high: u32 = 0 as u32;
    let mut sense2_low: u32 = 0 as u32;
    '__lbl_disable_power: {
        rc = (0 as i32);
        value = (0 as u32);
        count = (0 as u32);
        pwr_collapsed = ((0 as i32)) != 0;
        if is_core_sub_state(core, (((8 as i32)) as u32)) {
            pwr_collapsed = is_iris33_hw_power_collapsed(core);
            if pwr_collapsed {
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: video hw power collapsed %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_hardware\0".as_ptr()) as *const u8), (((&raw mut (*(core)).sub_state_name)) as *mut u8)) };
                    }
                }
                break '__lbl_disable_power;
            } else {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: video hw is power ON, try power collpase hw %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_hardware\0".as_ptr()) as *const u8), (((&raw mut (*(core)).sub_state_name)) as *mut u8)) };
                    }
                }
            }
        }
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_sw_ctrl).is_some())) { (((*((*(core)).res_ops)).gdsc_sw_ctrl).unwrap_unchecked())(core) } else { (0 as i32) });
        if (rc) != 0 {
            return rc;
        }
        rc = __read_register(core, (((721032 as i32)) as u32), (((&raw mut (value))) as *mut u32));
        if (rc) != 0 {
            return rc;
        }
        if (value) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: core clock config not enabled, enabling it to read vcodec registers\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_hardware\0".as_ptr()) as *const u8)) };
                }
            }
            rc = __write_register(core, (((721032 as i32)) as u32), (0 as u32));
            if (rc) != 0 {
                return rc;
            }
        }
        rc = __write_register_masked(core, (((34744 as i32)) as u32), (((1 as i32)) as u32), (((1 as u64)) as u32));
        if (rc) != 0 {
            return rc;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i64)) < (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((21 as i32)) as isize))).value))) { break '__kf_loop_1; }
                rc = __read_register_with_poll_timeout(core, (((((112 as i32)).wrapping_add((((4 as i32)).wrapping_mul(i))))) as u32), (((4194304 as i32)) as u32), (((4194304 as i32)) as u32), (((2000 as i32)) as u32), (((20000 as i32)) as u32));
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: VCODEC_SS_IDLE_STATUSn (%d) is not idle (%#x)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_hardware\0".as_ptr()) as *const u8), i, value) };
                    }
                }
            }
        }
        rc = __write_register_masked(core, (((917504 as i32)) as u32), (((1 as i32)) as u32), (((1 as u64)) as u32));
        if (rc) != 0 {
            return rc;
        }
        rc = __read_register(core, (((917508 as i32)) as u32), (((&raw mut (value))) as *mut u32));
        if (rc) != 0 {
            return rc;
        }
        '__kf_loop_2: while (((!((((((value) as u64)) & ((1 as u64)))) != 0))) && ((((((((value) as u64)) & ((2 as u64)))) != 0) || ((((((value) as u64)) & ((4 as u64)))) != 0)))) {
            rc = __write_register_masked(core, (((917504 as i32)) as u32), (0 as u32), (((1 as u64)) as u32));
            if (rc) != 0 {
                return rc;
            }
            usleep_range((((10 as i32)) as u64), (((20 as i32)) as u64));
            rc = __write_register_masked(core, (((917504 as i32)) as u32), (((1 as i32)) as u32), (((1 as u64)) as u32));
            if (rc) != 0 {
                return rc;
            }
            usleep_range((((10 as i32)) as u64), (((20 as i32)) as u64));
            rc = __read_register(core, (((917508 as i32)) as u32), (((&raw mut (value))) as *mut u32));
            if (rc) != 0 {
                return rc;
            }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __nv };
            if ((count) >= ((((1000 as i32)) as u32))) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: AON_WRAPPER_MVP_NOC_LPI_CONTROL failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_hardware\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__kf_loop_2;
            }
        }
        if ((count) < ((((1000 as i32)) as u32))) {
            rc = __write_register_masked(core, (((917504 as i32)) as u32), (0 as u32), (((1 as u64)) as u32));
            if (rc) != 0 {
                return rc;
            }
        }
        i = (0 as i32);
        '__kf_loop_3: loop {
            '__kf_dw_3: {
                value = (0 as u32);
                if ((((*((*(core)).platform)).data).vpu_ver) == ((((1 as i32)) as u32))) {
                    __read_register(core, (((94464 as i32)) as u32), (((&raw mut (sense0_low))) as *mut u32));
                    __read_register(core, (((94468 as i32)) as u32), (((&raw mut (sense0_high))) as *mut u32));
                    __read_register(core, (((94476 as i32)) as u32), (((&raw mut (sense1_high))) as *mut u32));
                    __read_register(core, (((94480 as i32)) as u32), (((&raw mut (sense2_low))) as *mut u32));
                } else {
                    if ((((*((*(core)).platform)).data).vpu_ver) == ((((2 as i32)) as u32))) {
                        __read_register(core, (((78592 as i32)) as u32), (((&raw mut (sense0_low))) as *mut u32));
                        __read_register(core, (((78596 as i32)) as u32), (((&raw mut (sense0_high))) as *mut u32));
                        __read_register(core, (((78604 as i32)) as u32), (((&raw mut (sense1_high))) as *mut u32));
                        __read_register(core, (((78608 as i32)) as u32), (((&raw mut (sense2_low))) as *mut u32));
                    }
                }
                value = (((((((((((sense0_low) & ((((32768 as i32)) as u32)))) != 0) || ((((sense0_high) & ((((2048 as i32)) as u32)))) != 0))) || ((((sense1_high) & ((((8388608 as i32)) as u32)))) != 0))) || ((((sense2_low) & ((((8192 as i32)) as u32)))) != 0))) as u32);
                usleep_range((((10 as i32)) as u64), (((20 as i32)) as u64));
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
            if !((((value) != 0) && (((i) <= ((100 as i32)))))) { break '__kf_loop_3; }
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: sideband register value = %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_hardware\0".as_ptr()) as *const u8), value) };
            }
        }
        rc = __write_register(core, (((655712 as i32)) as u32), (((3 as i32)) as u32));
        if (rc) != 0 {
            return rc;
        }
        rc = __write_register(core, (((655712 as i32)) as u32), (((2 as i32)) as u32));
        if (rc) != 0 {
            return rc;
        }
        rc = __write_register(core, (((655712 as i32)) as u32), (0 as u32));
        if (rc) != 0 {
            return rc;
        }
    } // label: disable_power
    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_off).is_some())) { (((*((*(core)).res_ops)).gdsc_off).unwrap_unchecked())(core, ((b"vcodec\0".as_ptr()) as *const u8)) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disable regulator vcodec failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_hardware\0".as_ptr()) as *const u8)) };
            }
        }
        rc = (0 as i32);
    }
    return rc;
    0 as i32
}

// source line 462
unsafe extern "C" fn __power_off_iris33_controller(mut core: *mut msm_vidc_core) -> i32 {
    let mut noc_lpi_status: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut value: i32 = 0 as i32;
    '__lbl_exit: {
        '__lbl_power_down: {
            '__lbl_skip_video_xo_reset: {
                noc_lpi_status = (0 as i32);
                count = (0 as i32);
                rc = (0 as i32);
                value = (0 as i32);
                rc = __write_register(core, (((655720 as i32)) as u32), (((3 as i32)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                rc = __write_register_masked(core, (((720988 as i32)) as u32), (((1 as i32)) as u32), (((1 as u64)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                rc = __read_register_with_poll_timeout(core, (((720992 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32), (((200 as i32)) as u32), (((2000 as i32)) as u32));
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: WRAPPER_IRIS_CPU_NOC_LPI_CONTROL failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = __write_register(core, (((720980 as i32)) as u32), (0 as u32));
                if (rc) != 0 {
                    return rc;
                }
                rc = __read_register_with_poll_timeout(core, (((720984 as i32)) as u32), (4294967295 as u32), (0 as u32), (((200 as i32)) as u32), (((2000 as i32)) as u32));
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: debug bridge release failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = __write_register(core, (((786452 as i32)) as u32), (((3 as i32)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                rc = __write_register(core, (((786456 as i32)) as u32), (((1 as i32)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                rc = __write_register(core, (((786456 as i32)) as u32), (0 as u32));
                if (rc) != 0 {
                    return rc;
                }
                rc = __write_register(core, (((786452 as i32)) as u32), (0 as u32));
                if (rc) != 0 {
                    return rc;
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_assert).is_some())) { (((*((*(core)).res_ops)).reset_control_assert).unwrap_unchecked())(core, ((b"video_axi_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: assert video_axi_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_assert).is_some())) { (((*((*(core)).res_ops)).reset_control_assert).unwrap_unchecked())(core, ((b"video_mvs0_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: assert video_mvs0_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_set_flag).is_some())) { (((*((*(core)).res_ops)).clk_set_flag).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8), (((2 as i32)) as u32)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set retain mem failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_set_flag).is_some())) { (((*((*(core)).res_ops)).clk_set_flag).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8), (0 as u32)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set retain peripheral failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_assert).is_some())) { (((*((*(core)).res_ops)).reset_control_assert).unwrap_unchecked())(core, ((b"video_mvs0c_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: assert video_mvs0c_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                usleep_range((((400 as i32)) as u64), (((500 as i32)) as u64));
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_mvs0_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: de-assert video_mvs0_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_axi_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: de-assert video_axi_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_mvs0c_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: de-assert video_mvs0c_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = __write_register_masked(core, (((917536 as i32)) as u32), (((1 as i32)) as u32), (((1 as u64)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                rc = __write_register_masked(core, (((917528 as i32)) as u32), (((1 as i32)) as u32), (((1 as u64)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_acquire).is_some())) { (((*((*(core)).res_ops)).reset_control_acquire).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire video_xo_reset control\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                        }
                    }
                    break '__lbl_skip_video_xo_reset;
                }
                rc = __read_register_with_poll_timeout(core, (((917544 as i32)) as u32), (((1 as i32)) as u32), (0 as u32), (((1000 as i32)) as u32), (((50000 as i32)) as u32));
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: AON spare register is not zero\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = __write_register(core, (((917544 as i32)) as u32), ((((value) | ((2 as i32)))) as u32));
                if (rc) != 0 {
                    break '__lbl_exit;
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_assert).is_some())) { (((*((*(core)).res_ops)).reset_control_assert).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: assert video_xo_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = __write_register_masked(core, (((917528 as i32)) as u32), (0 as u32), (((1 as u64)) as u32));
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: MVP_NOC_CORE_SW_RESET failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                usleep_range((((80 as i32)) as u64), (((100 as i32)) as u64));
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: deassert video_xo_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = __write_register(core, (((917544 as i32)) as u32), (0 as u32));
                if (rc) != 0 {
                    break '__lbl_exit;
                }
                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                if (rc) != 0 {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to release video_xo_reset reset\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
            } // label: skip_video_xo_reset
            rc = __write_register_masked(core, (((917536 as i32)) as u32), (0 as u32), (((1 as u64)) as u32));
            if (rc) != 0 {
                return rc;
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_disable).is_some())) { (((*((*(core)).res_ops)).clk_disable).unwrap_unchecked())(core, ((b"video_cc_mvs0_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disable unprepare video_cc_mvs0_clk failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (0 as i32);
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_set_flag).is_some())) { (((*((*(core)).res_ops)).clk_set_flag).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8), (((1 as i32)) as u32)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set noretain peripheral failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_set_flag).is_some())) { (((*((*(core)).res_ops)).clk_set_flag).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8), (((3 as i32)) as u32)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set noretain mem failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_disable).is_some())) { (((*((*(core)).res_ops)).clk_disable).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disable unprepare video_cc_mvs0c_clk failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (0 as i32);
            }
            if (!(is_core_state(core, (((3 as i32)) as u32)))) {
                break '__lbl_power_down;
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_off).is_some())) { (((*((*(core)).res_ops)).gdsc_off).unwrap_unchecked())(core, ((b"iris-ctl\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disable regulator iris-ctl failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (0 as i32);
            }
            (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_on).is_some())) { (((*((*(core)).res_ops)).gdsc_on).unwrap_unchecked())(core, ((b"iris-ctl\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_enable).is_some())) { (((*((*(core)).res_ops)).clk_enable).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_assert).is_some())) { (((*((*(core)).res_ops)).reset_control_assert).unwrap_unchecked())(core, ((b"video_axi_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: assert video_axi_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_set_flag).is_some())) { (((*((*(core)).res_ops)).clk_set_flag).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8), (((2 as i32)) as u32)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set retain mem failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_set_flag).is_some())) { (((*((*(core)).res_ops)).clk_set_flag).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8), (0 as u32)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set retain peripheral failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_assert).is_some())) { (((*((*(core)).res_ops)).reset_control_assert).unwrap_unchecked())(core, ((b"video_mvs0c_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: assert video_mvs0c_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            usleep_range((((400 as i32)) as u64), (((500 as i32)) as u64));
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_axi_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: de-assert video_axi_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_mvs0c_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: de-assert video_mvs0c_reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            writel_relaxed((0 as u32), ((((*(core)).register_base_addr).wrapping_offset(((721028 as i32)) as isize)) as *mut core::ffi::c_void));
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_on).is_some())) { (((*((*(core)).res_ops)).gdsc_on).unwrap_unchecked())(core, ((b"vcodec\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                return rc;
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_sw_ctrl).is_some())) { (((*((*(core)).res_ops)).gdsc_sw_ctrl).unwrap_unchecked())(core) } else { (0 as i32) });
            if (rc) != 0 {
                return rc;
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_enable).is_some())) { (((*((*(core)).res_ops)).clk_enable).unwrap_unchecked())(core, ((b"video_cc_mvs0_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                return rc;
            }
            rc = __write_register_masked(core, (((917504 as i32)) as u32), (((1 as i32)) as u32), (((1 as u64)) as u32));
            if (rc) != 0 {
                return rc;
            }
            usleep_range((((10 as i32)) as u64), (((20 as i32)) as u64));
            rc = __read_register(core, (((917508 as i32)) as u32), (((((&raw mut (noc_lpi_status))) as *mut i32)) as *mut u32));
            if (rc) != 0 {
                return rc;
            }
            '__kf_loop_1: while (((!((((((noc_lpi_status) as u64)) & ((1 as u64)))) != 0))) && ((((((((noc_lpi_status) as u64)) & ((2 as u64)))) != 0) || ((((((noc_lpi_status) as u64)) & ((4 as u64)))) != 0)))) {
                rc = __write_register_masked(core, (((917504 as i32)) as u32), (0 as u32), (((1 as u64)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                usleep_range((((10 as i32)) as u64), (((20 as i32)) as u64));
                rc = __write_register_masked(core, (((917504 as i32)) as u32), (((1 as i32)) as u32), (((1 as u64)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                usleep_range((((10 as i32)) as u64), (((20 as i32)) as u64));
                rc = __read_register(core, (((917508 as i32)) as u32), (((((&raw mut (noc_lpi_status))) as *mut i32)) as *mut u32));
                if (rc) != 0 {
                    return rc;
                }
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __nv };
                if ((count) >= ((1000 as i32))) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: AON_WRAPPER_MVP_NOC_LPI_CONTROL failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                        }
                    }
                    break '__kf_loop_1;
                }
            }
            if ((count) < ((1000 as i32))) {
                rc = __write_register_masked(core, (((917504 as i32)) as u32), (0 as u32), (((1 as u64)) as u32));
                if (rc) != 0 {
                    return rc;
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_disable).is_some())) { (((*((*(core)).res_ops)).clk_disable).unwrap_unchecked())(core, ((b"video_cc_mvs0_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disable unprepare video_cc_mvs0_clk failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (0 as i32);
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_off).is_some())) { (((*((*(core)).res_ops)).gdsc_off).unwrap_unchecked())(core, ((b"vcodec\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disable regulator vcodec failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (0 as i32);
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_set_flag).is_some())) { (((*((*(core)).res_ops)).clk_set_flag).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8), (((1 as i32)) as u32)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set noretain peripheral failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_set_flag).is_some())) { (((*((*(core)).res_ops)).clk_set_flag).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8), (((3 as i32)) as u32)) } else { (0 as i32) });
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set noretain mem failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_disable).is_some())) { (((*((*(core)).res_ops)).clk_disable).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disable unprepare video_cc_mvs0c_clk failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (0 as i32);
            }
        } // label: power_down
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_off).is_some())) { (((*((*(core)).res_ops)).gdsc_off).unwrap_unchecked())(core, ((b"iris-ctl\0".as_ptr()) as *const u8)) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disable regulator iris-ctl failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (0 as i32);
        }
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_disable).is_some())) { (((*((*(core)).res_ops)).clk_disable).unwrap_unchecked())(core, ((b"gcc_video_axi0_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disable unprepare gcc_video_axi0_clk failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33_controller\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (0 as i32);
        }
        return rc;
    } // label: exit
    (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
    return rc;
    0 as i32
}

// source line 794
unsafe extern "C" fn __power_off_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(is_core_sub_state(core, (((1 as i32)) as u32)))) {
        return (0 as i32);
    }
    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).set_clks).is_some())) { (((*((*(core)).res_ops)).set_clks).unwrap_unchecked())(core, (0 as u64)) } else { (0 as i32) });
    if (rc) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: resetting clocks failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33\0".as_ptr()) as *const u8)) };
        }
    }
    if (__power_off_iris33_hardware(core)) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to power off hardware\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33\0".as_ptr()) as *const u8)) };
        }
    }
    if (__power_off_iris33_controller(core)) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to power off controller\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33\0".as_ptr()) as *const u8)) };
        }
    }
    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).set_bw).is_some())) { (((*((*(core)).res_ops)).set_bw).unwrap_unchecked())(core, (0 as u64), (0 as u64)) } else { (0 as i32) });
    if (rc) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to unvote buses\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_off_iris33\0".as_ptr()) as *const u8)) };
        }
    }
    if (!(((if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).watchdog).is_some())) { (((*((*(core)).venus_ops)).watchdog).unwrap_unchecked())(core, (*(core)).intr_status) } else { (0 as i32) })) != 0)) {
        disable_irq_nosync((*(core)).irq);
    }
    msm_vidc_change_core_sub_state(core, (((1 as i32)) as u32), (0 as u32), ((b"__power_off_iris33\0".as_ptr()) as *const u8));
    return rc;
}

// source line 827
unsafe extern "C" fn __power_on_iris33_controller(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_regulator: {
        '__lbl_fail_reset_assert_axi: {
            '__lbl_fail_reset_assert_mvs0c: {
                '__lbl_fail_reset_deassert_axi: {
                    '__lbl_fail_reset_deassert_mvs0c: {
                        '__lbl_fail_clk_axi: {
                            '__lbl_fail_clk_controller: {
                                rc = (0 as i32);
                                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_on).is_some())) { (((*((*(core)).res_ops)).gdsc_on).unwrap_unchecked())(core, ((b"iris-ctl\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                                if (rc) != 0 {
                                    break '__lbl_fail_regulator;
                                }
                                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_assert).is_some())) { (((*((*(core)).res_ops)).reset_control_assert).unwrap_unchecked())(core, ((b"video_axi_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                                if (rc) != 0 {
                                    break '__lbl_fail_reset_assert_axi;
                                }
                                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_assert).is_some())) { (((*((*(core)).res_ops)).reset_control_assert).unwrap_unchecked())(core, ((b"video_mvs0c_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                                if (rc) != 0 {
                                    break '__lbl_fail_reset_assert_mvs0c;
                                }
                                usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
                                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_axi_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                                if (rc) != 0 {
                                    break '__lbl_fail_reset_deassert_axi;
                                }
                                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_mvs0c_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                                if (rc) != 0 {
                                    break '__lbl_fail_reset_deassert_mvs0c;
                                }
                                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_enable).is_some())) { (((*((*(core)).res_ops)).clk_enable).unwrap_unchecked())(core, ((b"gcc_video_axi0_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                                if (rc) != 0 {
                                    break '__lbl_fail_clk_axi;
                                }
                                rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_enable).is_some())) { (((*((*(core)).res_ops)).clk_enable).unwrap_unchecked())(core, ((b"video_cc_mvs0c_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                                if (rc) != 0 {
                                    break '__lbl_fail_clk_controller;
                                }
                                return (0 as i32);
                            } // label: fail_clk_controller
                            (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_disable).is_some())) { (((*((*(core)).res_ops)).clk_disable).unwrap_unchecked())(core, ((b"gcc_video_axi0_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                        } // label: fail_clk_axi
                    } // label: fail_reset_deassert_mvs0c
                } // label: fail_reset_deassert_axi
                (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_mvs0c_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            } // label: fail_reset_assert_mvs0c
            (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_deassert).is_some())) { (((*((*(core)).res_ops)).reset_control_deassert).unwrap_unchecked())(core, ((b"video_axi_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
        } // label: fail_reset_assert_axi
        (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_off).is_some())) { (((*((*(core)).res_ops)).gdsc_off).unwrap_unchecked())(core, ((b"iris-ctl\0".as_ptr()) as *const u8)) } else { (0 as i32) });
    } // label: fail_regulator
    return rc;
    0 as i32
}

// source line 874
unsafe extern "C" fn __power_on_iris33_hardware(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_regulator: {
        '__lbl_fail_power_on_substate: {
            '__lbl_fail_sw_ctrl: {
                '__lbl_fail_clk_controller: {
                    rc = (0 as i32);
                    writel_relaxed((0 as u32), ((((*(core)).register_base_addr).wrapping_offset(((721028 as i32)) as isize)) as *mut core::ffi::c_void));
                    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_on).is_some())) { (((*((*(core)).res_ops)).gdsc_on).unwrap_unchecked())(core, ((b"vcodec\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                    if (rc) != 0 {
                        break '__lbl_fail_regulator;
                    }
                    rc = msm_vidc_change_core_sub_state(core, (0 as u32), (((1 as i32)) as u32), ((b"__power_on_iris33_hardware\0".as_ptr()) as *const u8));
                    if (rc) != 0 {
                        break '__lbl_fail_power_on_substate;
                    }
                    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_sw_ctrl).is_some())) { (((*((*(core)).res_ops)).gdsc_sw_ctrl).unwrap_unchecked())(core) } else { (0 as i32) });
                    if (rc) != 0 {
                        break '__lbl_fail_sw_ctrl;
                    }
                    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_enable).is_some())) { (((*((*(core)).res_ops)).clk_enable).unwrap_unchecked())(core, ((b"video_cc_mvs0_clk\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                    if (rc) != 0 {
                        break '__lbl_fail_clk_controller;
                    }
                    return (0 as i32);
                } // label: fail_clk_controller
                (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_hw_ctrl).is_some())) { (((*((*(core)).res_ops)).gdsc_hw_ctrl).unwrap_unchecked())(core) } else { (0 as i32) });
            } // label: fail_sw_ctrl
        } // label: fail_power_on_substate
        (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_off).is_some())) { (((*((*(core)).res_ops)).gdsc_off).unwrap_unchecked())(core, ((b"vcodec\0".as_ptr()) as *const u8)) } else { (0 as i32) });
    } // label: fail_regulator
    return rc;
    0 as i32
}

// source line 914
unsafe extern "C" fn __power_on_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut freq_tbl: *mut frequency_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut frequency_table);
    let mut freq: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_vote_buses: {
        '__lbl_fail_power_on_controller: {
            '__lbl_fail_power_on_hardware: {
                '__lbl_fail_assert_xo_reset: {
                    '__lbl_fail_deassert_xo_reset: {
                        '__lbl_fail_program_noc_regs: {
                            freq = (0 as u32);
                            rc = (0 as i32);
                            if is_core_sub_state(core, (((1 as i32)) as u32)) {
                                return (0 as i32);
                            }
                            if (!(core_in_valid_state(core))) {
                                {
                                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
                                    }
                                }
                                return ((22 as i32)).wrapping_neg();
                            }
                            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).set_bw).is_some())) { (((*((*(core)).res_ops)).set_bw).unwrap_unchecked())(core, (((((2147483647 as u32)) as i32)) as u64), (((((2147483647 as u32)) as i32)) as u64)) } else { (0 as i32) });
                            if (rc) != 0 {
                                {
                                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to vote buses, rc %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8), rc) };
                                    }
                                }
                                break '__lbl_fail_vote_buses;
                            }
                            rc = __power_on_iris33_controller(core);
                            if (rc) != 0 {
                                {
                                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to power on iris33 controller\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                break '__lbl_fail_power_on_controller;
                            }
                            rc = __power_on_iris33_hardware(core);
                            if (rc) != 0 {
                                {
                                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to power on iris33 hardware\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                break '__lbl_fail_power_on_hardware;
                            }
                            freq_tbl = (*(core)).freq_tbl;
                            freq = (((if (((*(core)).power).clk_freq) != 0 { ((*(core)).power).clk_freq } else { ((*(freq_tbl).wrapping_offset(((0 as i32)) as isize))).freq })) as u32);
                            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).set_clks).is_some())) { (((*((*(core)).res_ops)).set_clks).unwrap_unchecked())(core, ((freq) as u64)) } else { (0 as i32) });
                            if (rc) != 0 {
                                {
                                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to scale clocks\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                rc = (0 as i32);
                            }
                            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_acquire).is_some())) { (((*((*(core)).res_ops)).reset_control_acquire).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                            if (rc) != 0 {
                                {
                                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire video_xo_reset control\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                break '__lbl_fail_assert_xo_reset;
                            }
                            __set_registers(core);
                            if ((((*((*(core)).platform)).data).vpu_ver) == ((((1 as i32)) as u32))) {
                                rc = __write_register(core, (((106520 as i32)) as u32), (((1 as i32)) as u32));
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: error clearing NOC_MAIN_ERRORLOGGER_ERRCLR_LOW\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                        }
                                    }
                                    break '__lbl_fail_program_noc_regs;
                                }
                                rc = __write_register(core, (((106504 as i32)) as u32), (((3 as i32)) as u32));
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to set NOC_ERL_MAIN_ERRORLOGGER_MAINCTL_LOW\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                        }
                                    }
                                    break '__lbl_fail_program_noc_regs;
                                }
                                rc = __write_register(core, (((94272 as i32)) as u32), (((1 as i32)) as u32));
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to set NOC_SIDEBANDMANAGER_FAULTINEN0_LOW\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                        }
                                    }
                                    break '__lbl_fail_program_noc_regs;
                                }
                            } else {
                                if ((((*((*(core)).platform)).data).vpu_ver) == ((((2 as i32)) as u32))) {
                                    rc = __write_register(core, (((79128 as i32)) as u32), (((1 as i32)) as u32));
                                    if (rc) != 0 {
                                        {
                                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: error clearing NOC_MAIN_ERRORLOGGER_ERRCLR_LOW\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                        break '__lbl_fail_program_noc_regs;
                                    }
                                    rc = __write_register(core, (((79112 as i32)) as u32), (((3 as i32)) as u32));
                                    if (rc) != 0 {
                                        {
                                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to set NOC_ERL_MAIN_ERRORLOGGER_MAINCTL_LOW\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                        break '__lbl_fail_program_noc_regs;
                                    }
                                    rc = __write_register(core, (((78400 as i32)) as u32), (((1 as i32)) as u32));
                                    if (rc) != 0 {
                                        {
                                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to set NOC_SIDEBANDMANAGER_FAULTINEN0_LOW\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                        break '__lbl_fail_program_noc_regs;
                                    }
                                }
                            }
                            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                            if (rc) != 0 {
                                {
                                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to release video_xo_reset reset\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__power_on_iris33\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                break '__lbl_fail_deassert_xo_reset;
                            }
                            __interrupt_init_iris33(core);
                            (*(core)).intr_status = (0 as u32);
                            enable_irq((*(core)).irq);
                            return rc;
                        } // label: fail_program_noc_regs
                        (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
                    } // label: fail_deassert_xo_reset
                } // label: fail_assert_xo_reset
            } // label: fail_power_on_hardware
            __power_off_iris33_controller(core);
        } // label: fail_power_on_controller
        (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).set_bw).is_some())) { (((*((*(core)).res_ops)).set_bw).unwrap_unchecked())(core, (0 as u64), (0 as u64)) } else { (0 as i32) });
    } // label: fail_vote_buses
    msm_vidc_change_core_sub_state(core, (((1 as i32)) as u32), (0 as u32), ((b"__power_on_iris33\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 1060
unsafe extern "C" fn __prepare_pc_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut wfi_status: u32 = 0 as u32;
    let mut idle_status: u32 = 0 as u32;
    let mut pc_ready: u32 = 0 as u32;
    let mut ctrl_status: u32 = 0 as u32;
    '__lbl_skip_power_off: {
        rc = (0 as i32);
        wfi_status = (0 as u32);
        idle_status = (0 as u32);
        pc_ready = (0 as u32);
        ctrl_status = (0 as u32);
        rc = __read_register(core, (((655436 as i32)) as u32), (((&raw mut (ctrl_status))) as *mut u32));
        if (rc) != 0 {
            return rc;
        }
        pc_ready = ((ctrl_status) & ((((256 as i32)) as u32)));
        idle_status = ((((((ctrl_status) as u64)) & ((1073741824 as u64)))) as u32);
        if (pc_ready) != 0 {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Already in pc_ready state\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            return (0 as i32);
        }
        rc = __read_register(core, (((786448 as i32)) as u32), (((&raw mut (wfi_status))) as *mut u32));
        if (rc) != 0 {
            return rc;
        }
        { let __old = wfi_status; let __nv = (__old & ((((1 as u64)) as u32))); wfi_status = __nv; __nv };
        if (((!((wfi_status) != 0))) || ((!((idle_status) != 0)))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Skipping PC, wfi status not set\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            break '__lbl_skip_power_off;
        }
        rc = __prepare_pc(core);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed __prepare_pc %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
                }
            }
            break '__lbl_skip_power_off;
        }
        rc = __read_register_with_poll_timeout(core, (((655436 as i32)) as u32), (((256 as i32)) as u32), (((256 as i32)) as u32), (((250 as i32)) as u32), (((2500 as i32)) as u32));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Skip PC. Ctrl status not set\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__prepare_pc_iris33\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_skip_power_off;
        }
        rc = __read_register_with_poll_timeout(core, (((786448 as i32)) as u32), (((1 as u64)) as u32), (((1 as i32)) as u32), (((250 as i32)) as u32), (((2500 as i32)) as u32));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Skip PC. Wfi status not set\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__prepare_pc_iris33\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_skip_power_off;
        }
        return rc;
    } // label: skip_power_off
    rc = __read_register(core, (((655436 as i32)) as u32), (((&raw mut (ctrl_status))) as *mut u32));
    if (rc) != 0 {
        return rc;
    }
    rc = __read_register(core, (((786448 as i32)) as u32), (((&raw mut (wfi_status))) as *mut u32));
    if (rc) != 0 {
        return rc;
    }
    { let __old = wfi_status; let __nv = (__old & ((((1 as u64)) as u32))); wfi_status = __nv; __nv };
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Skip PC, wfi=%#x, idle=%#x, pcr=%#x, ctrl=%#x)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), wfi_status, idle_status, pc_ready, ctrl_status) };
        }
    }
    return ((11 as i32)).wrapping_neg();
    0 as i32
}

// source line 1121
unsafe extern "C" fn __raise_interrupt_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __write_register(core, (((655696 as i32)) as u32), (((1 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 1132
unsafe extern "C" fn __watchdog_iris33(mut core: *mut msm_vidc_core, mut intr_status: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((intr_status) & ((((8 as i32)) as u32)))) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: received watchdog interrupt\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__watchdog_iris33\0".as_ptr()) as *const u8)) };
            }
        }
        rc = (1 as i32);
    }
    return rc;
}

// source line 1144
unsafe extern "C" fn __read_noc_err_register_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut value: u32 = 0 as u32;
    rc = __read_register(core, (((106528 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG0_LOW:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((106532 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG0_HIGH:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((106536 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG1_LOW:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((106540 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG1_HIGH:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((106544 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG2_LOW:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((106548 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG2_HIGH:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((106552 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG3_LOW:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((106556 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG3_HIGH:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33\0".as_ptr()) as *const u8), value) };
        }
    }
    return rc;
}

// source line 1193
unsafe extern "C" fn __read_noc_err_register_iris33_2p(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut value: u32 = 0 as u32;
    rc = __read_register(core, (((79136 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG0_LOW:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33_2p\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((79140 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG0_HIGH:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33_2p\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((79144 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG1_LOW:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33_2p\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((79148 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG1_HIGH:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33_2p\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((79152 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG2_LOW:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33_2p\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((79156 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG2_HIGH:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33_2p\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((79160 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG3_LOW:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33_2p\0".as_ptr()) as *const u8), value) };
        }
    }
    rc = __read_register(core, (((79164 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!((rc) != 0)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: NOC_ERL_ERRORLOGGER_MAIN_ERRORLOGGER_ERRLOG3_HIGH:  %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_noc_err_register_iris33_2p\0".as_ptr()) as *const u8), value) };
        }
    }
    return rc;
}

// source line 1242
unsafe extern "C" fn __noc_error_info_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_assert_xo_reset: {
        '__lbl_fail_deassert_xo_reset: {
            rc = (0 as i32);
            if is_iris33_hw_power_collapsed(core) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: video hardware already power collapsed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__noc_error_info_iris33\0".as_ptr()) as *const u8)) };
                    }
                }
                return rc;
            }
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: read NOC ERR LOG registers\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__noc_error_info_iris33\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_acquire).is_some())) { (((*((*(core)).res_ops)).reset_control_acquire).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire video_xo_reset control\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__noc_error_info_iris33\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_fail_assert_xo_reset;
            }
            if ((((*((*(core)).platform)).data).vpu_ver) == ((((1 as i32)) as u32))) {
                rc = __read_noc_err_register_iris33(core);
            } else {
                if ((((*((*(core)).platform)).data).vpu_ver) == ((((2 as i32)) as u32))) {
                    rc = __read_noc_err_register_iris33_2p(core);
                }
            }
            rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).reset_control_release).is_some())) { (((*((*(core)).res_ops)).reset_control_release).unwrap_unchecked())(core, ((b"video_xo_reset\0".as_ptr()) as *const u8)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to release video_xo_reset reset\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__noc_error_info_iris33\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_fail_deassert_xo_reset;
            }
        } // label: fail_deassert_xo_reset
    } // label: fail_assert_xo_reset
    return rc;
    0 as i32
}

// source line 1316
unsafe extern "C" fn __clear_interrupt_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut intr_status: u32 = (0 as u32);
    let mut mask: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    rc = __read_register(core, (((720908 as i32)) as u32), (((&raw mut (intr_status))) as *mut u32));
    if (rc) != 0 {
        return rc;
    }
    mask = (((1073741836 as i32)) as u32);
    if (((intr_status) & (mask))) != 0 {
        { let __lp = ((&raw mut (*(core)).intr_status)) as *mut u32; let __old = *__lp; let __nv = (__old | (intr_status)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(core)).reg_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: INTERRUPT: times: %d interrupt_status: %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(core)).reg_count, intr_status) };
            }
        }
    } else {
        { let __lp = ((&raw mut (*(core)).spur_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    rc = __write_register(core, (((655388 as i32)) as u32), (((1 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 1345
unsafe extern "C" fn __boot_firmware_iris33(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctrl_init_val: u32 = (0 as u32);
    let mut ctrl_status: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut max_tries: u32 = (((1000 as i32)) as u32);
    rc = __program_bootup_registers_iris33(core);
    if (rc) != 0 {
        return rc;
    }
    ctrl_init_val = (((1 as u64)) as u32);
    rc = __write_register(core, (((655432 as i32)) as u32), ctrl_init_val);
    if (rc) != 0 {
        return rc;
    }
    '__kf_loop_1: while ((count) < (max_tries)) {
        rc = __read_register(core, (((655436 as i32)) as u32), (((&raw mut (ctrl_status))) as *mut u32));
        if (rc) != 0 {
            return rc;
        }
        rc = __read_register(core, (((655432 as i32)) as u32), (((&raw mut (ctrl_init_val))) as *mut u32));
        if (rc) != 0 {
            return rc;
        }
        if (((((((ctrl_status) & ((((2 as i32)) as u32)))) != 0) || ((((ctrl_status) & ((((4 as i32)) as u32)))) != 0))) || ((((ctrl_status) & ((((8 as i32)) as u32)))) != 0)) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: boot firmware failed, ctrl status %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__boot_firmware_iris33\0".as_ptr()) as *const u8), ctrl_status) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        } else {
            if (((ctrl_status) & ((((1 as i32)) as u32)))) != 0 {
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: boot firmware is successful, ctrl status %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__boot_firmware_iris33\0".as_ptr()) as *const u8), ctrl_status) };
                    }
                }
                break '__kf_loop_1;
            }
        }
        usleep_range((((50 as i32)) as u64), (((100 as i32)) as u64));
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    if ((count) >= (max_tries)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Error booting up vidc firmware, ctrl status %#x, ctrl init %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ctrl_status, ctrl_init_val) };
            }
        }
        return ((62 as i32)).wrapping_neg();
    }
    rc = __write_register(core, (((655688 as i32)) as u32), (((1 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    rc = __write_register(core, (((655720 as i32)) as u32), (0 as u32));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1403
unsafe extern "C" fn __switch_gdsc_mode_iris33(mut core: *mut msm_vidc_core, mut sw_mode: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    if sw_mode {
        rc = __write_register(core, (((721028 as i32)) as u32), (0 as u32));
        if (rc) != 0 {
            return rc;
        }
        rc = __read_register_with_poll_timeout(core, (((721024 as i32)) as u32), (((2 as u64)) as u32), (((2 as i32)) as u32), (((200 as i32)) as u32), (((2000 as i32)) as u32));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to read WRAPPER_CORE_POWER_STATUS register to 0x1\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__switch_gdsc_mode_iris33\0".as_ptr()) as *const u8)) };
                }
            }
            return rc;
        }
    } else {
        rc = __write_register(core, (((721028 as i32)) as u32), (((1 as i32)) as u32));
        if (rc) != 0 {
            return rc;
        }
        rc = __read_register_with_poll_timeout(core, (((721024 as i32)) as u32), (((2 as u64)) as u32), (0 as u32), (((200 as i32)) as u32), (((2000 as i32)) as u32));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to read WRAPPER_CORE_POWER_STATUS register to 0x0\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__switch_gdsc_mode_iris33\0".as_ptr()) as *const u8)) };
                }
            }
            return rc;
        }
    }
    return (0 as i32);
}

// source line 1434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_decide_work_mode_iris33(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut work_mode: u32 = 0 as u32;
    let mut inp_f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut res_ok: bool = false;
    '__lbl_exit: {
        res_ok = ((0 as i32)) != 0;
        work_mode = (((2 as i32)) as u32);
        inp_f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
        if is_image_decode_session(inst) {
            work_mode = (((1 as i32)) as u32);
        }
        if is_image_session(inst) {
            break '__lbl_exit;
        }
        if is_decode_session(inst) {
            height = core::ptr::read_unaligned(((&raw mut (((*(inp_f)).fmt).pix_mp).height)) as *const u32);
            width = core::ptr::read_unaligned(((&raw mut (((*(inp_f)).fmt).pix_mp).width)) as *const u32);
            res_ok = res_is_less_than(width, height, (((1280 as i32)) as u32), (((720 as i32)) as u32));
            if ((((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) == ((((1 as i32)) as i64)))) || ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((61 as i32)) as isize))).value) != 0))) || ((((res_ok) as i32)) != 0)) {
                work_mode = (((1 as i32)) as u32);
            }
        } else {
            if is_encode_session(inst) {
                height = ((*(inst)).crop).height;
                width = ((*(inst)).crop).width;
                res_ok = (!(res_is_greater_than(width, height, (((4096 as i32)) as u32), (((2160 as i32)) as u32))));
                if (((((res_ok) as i32)) != 0) && ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((61 as i32)) as isize))).value) != 0)) {
                    work_mode = (((1 as i32)) as u32);
                }
                if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((69 as i32)) as isize))).value) == ((((2 as i32)) as i64))) {
                    work_mode = (((1 as i32)) as u32);
                }
                if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((111 as i32)) as isize))).value) != 0 {
                    work_mode = (((2 as i32)) as u32);
                }
                if (!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((62 as i32)) as isize))).value) != 0)) {
                    work_mode = (((2 as i32)) as u32);
                }
            } else {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session type\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_decide_work_mode_iris33\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    } // label: exit
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Configuring work mode = %u low latency = %llu, gop size = %llu\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), work_mode, ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((61 as i32)) as isize))).value, ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((62 as i32)) as isize))).value) };
        }
    }
    msm_vidc_update_cap_value(inst, (((43 as i32)) as u32), ((work_mode) as i64), ((b"msm_vidc_decide_work_mode_iris33\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 1491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_decide_work_route_iris33(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut work_route: u32 = 0 as u32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut slice_mode: u32 = 0 as u32;
    '__lbl_exit: {
        core = (((*(inst)).core) as *mut msm_vidc_core);
        work_route = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((21 as i32)) as isize))).value) as u32);
        if is_image_session(inst) {
            break '__lbl_exit;
        }
        if is_decode_session(inst) {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
                work_route = (((1 as i32)) as u32);
            }
        } else {
            if is_encode_session(inst) {
                slice_mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((69 as i32)) as isize))).value) as u32);
                if ((slice_mode) == ((((2 as i32)) as u32))) {
                    work_route = (((1 as i32)) as u32);
                }
            } else {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session type\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_decide_work_route_iris33\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    } // label: exit
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Configuring work route = %u\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), work_route) };
        }
    }
    msm_vidc_update_cap_value(inst, (((152 as i32)) as u32), ((work_route) as i64), ((b"msm_vidc_decide_work_route_iris33\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 1527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_decide_quality_mode_iris33(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut mbpf: u32 = 0 as u32;
    let mut mbps: u32 = 0 as u32;
    let mut max_hq_mbpf: u32 = 0 as u32;
    let mut max_hq_mbps: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    '__lbl_decision_done: {
        mode = (((2 as i32)) as u32);
        if (!(is_encode_session(inst))) {
            return (0 as i32);
        }
        if (((((((is_image_session(inst)) as i32)) != 0) || ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((111 as i32)) as isize))).value) != 0))) || ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((64 as i32)) as isize))).value) != 0)) {
            mode = (((1 as i32)) as u32);
            break '__lbl_decision_done;
        }
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((172 as i32)) as isize))).value) < ((((50 as i32)) as i64))) {
            mode = (((2 as i32)) as u32);
            break '__lbl_decision_done;
        }
        mbpf = ((msm_vidc_get_mbs_per_frame(inst)) as u32);
        mbps = ((mbpf).wrapping_mul(((msm_vidc_get_fps(inst)) as u32)));
        core = (((*(inst)).core) as *mut msm_vidc_core);
        max_hq_mbpf = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((14 as i32)) as isize))).value) as u32);
        max_hq_mbps = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((15 as i32)) as isize))).value) as u32);
        if (!(is_realtime_session(inst))) {
            if (((((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((172 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0) && (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((172 as i32)) as isize))).value) >= ((((50 as i32)) as i64)))))) || (((mbpf) <= (max_hq_mbpf)))) {
                mode = (((1 as i32)) as u32);
                break '__lbl_decision_done;
            }
        }
        if ((((mbpf) <= (max_hq_mbpf))) && (((mbps) <= (max_hq_mbps)))) {
            mode = (((1 as i32)) as u32);
        }
    } // label: decision_done
    msm_vidc_update_cap_value(inst, (((163 as i32)) as u32), ((mode) as i64), ((b"msm_vidc_decide_quality_mode_iris33\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 1573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_bitrate_boost_iris33(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc_type: i64 = 0 as i64;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut frame_rate: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut max_bitrate: u32 = 0 as u32;
    let mut bitrate: u32 = 0 as u32;
    '__lbl_adjust: {
        inst = ((instance) as *mut msm_vidc_inst);
        rc_type = ((((1 as i32)).wrapping_neg()) as i64);
        max_bitrate = (0 as u32);
        bitrate = (0 as u32);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((46 as i32)) as isize))).value })) as i32);
        if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
            return (0 as i32);
        }
        if (msm_vidc_get_parent_value(inst, (((46 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_bitrate_boost_iris33\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if ((rc_type) != ((0 as i64))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
        frame_rate = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
        f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
        height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
        if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((46 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        } else {
            if (((((res_is_less_than_or_equal_to(width, height, (((4096 as i32)) as u32), (((2176 as i32)) as u32))) as i32)) != 0) && (((frame_rate) <= ((((60 as i32)) as u32))))) {
                adjusted_value = (25 as i32);
            } else {
                adjusted_value = (0 as i32);
            }
        }
        max_bitrate = msm_vidc_get_max_bitrate(inst);
        bitrate = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) as u32);
        if (adjusted_value) != 0 {
            if ((((bitrate).wrapping_add({ let __a: u32 = bitrate; let __b: u32 = (({ let __a: i32 = (100 as i32); let __b: i32 = adjusted_value; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) > (max_bitrate)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: bitrate %d is beyond max bitrate %d, remove bitrate boost\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_bitrate_boost_iris33\0".as_ptr()) as *const u8), max_bitrate, bitrate) };
                    }
                }
                adjusted_value = (0 as i32);
            }
        }
    } // label: adjust
    msm_vidc_update_cap_value(inst, (((46 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_bitrate_boost_iris33\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 1663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_init_iris33(mut core: *mut msm_vidc_core) -> i32 {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_iris33\0".as_ptr()) as *const u8)) };
        }
    }
    (*(core)).venus_ops = (((&raw mut (iris33_ops))) as *mut msm_vidc_venus_ops);
    (*(core)).session_ops = (((&raw mut (msm_session_ops))) as *mut msm_vidc_session_ops);
    return (0 as i32);
}

