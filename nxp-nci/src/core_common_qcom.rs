// ===========================================================================
// LAYER 1: Module Core Logic — common_qcom
// Source: nxp/opensource/driver/nfc/common_qcom.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 20
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_ioctl_nfcc_info(mut filp: *mut file, mut arg: u64) -> u32 {
    let mut r: u32 = (0 as u32);
    let mut nfc_dev: *mut nfc_dev = (((*(filp)).private_data) as *mut nfc_dev);
    r = ((*(nfc_dev)).nqx_info).i;
    (0 as i32);
    return r;
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_nfc_data_available_for_read(mut nfc_dev: *mut nfc_dev) -> i32 {
    let mut ret: i32 = 0 as i32;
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
                (((*(nfc_dev)).nfc_enable_intr).unwrap_unchecked())(nfc_dev);
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((90 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (!(((*(nfc_dev)).i2c_dev).irq_enabled));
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
__ret__1 = ((msecs_to_jiffies((((90 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(nfc_dev)).read_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (!(((*(nfc_dev)).i2c_dev).irq_enabled));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (!(((*(nfc_dev)).i2c_dev).irq_enabled));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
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
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_ldo_vote(mut nfc_dev: *mut nfc_dev) -> i32 {
    let mut ret: i32 = regulator_set_voltage((*(nfc_dev)).reg, (*((((&raw mut (((*(nfc_dev)).configs).ldo).vdd_levels)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(nfc_dev)).configs).ldo).vdd_levels)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: set voltage failed\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_vote\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = regulator_set_load((*(nfc_dev)).reg, (((*(nfc_dev)).configs).ldo).max_current);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: set load failed\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_vote\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = regulator_enable((*(nfc_dev)).reg);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: regulator_enable failed\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_vote\0".as_ptr()) as *const u8)) };
    } else {
        (*(nfc_dev)).is_vreg_enabled = ((1 as i32)) != 0;
    }
    return ret;
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_ldo_config(mut dev: *mut device, mut nfc_dev: *mut nfc_dev) -> i32 {
    let mut ret: i32 = 0 as i32;
    if !(of_get_property((((*(dev)).of_node) as *const device_node), ((b"qcom,sn-vdd-1p8-supply\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        (*(nfc_dev)).reg = regulator_get(dev, ((b"qcom,sn-vdd-1p8\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(nfc_dev)).reg) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(nfc_dev)).reg) as *const core::ffi::c_void))) as i32);
            (*(nfc_dev)).reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
            { {
}
_printk(((b"\x013NxpDrv: %s: regulator_get failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_config\0".as_ptr()) as *const u8), ret) };
            return ret;
        }
    } else {
        (*(nfc_dev)).reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
        { {
}
_printk(((b"\x013NxpDrv: %s: regulator entry not present\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_config\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    ret = nfc_ldo_vote(nfc_dev);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: LDO voting failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_config\0".as_ptr()) as *const u8), ret) };
        regulator_put((*(nfc_dev)).reg);
    }
    return ret;
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_ldo_unvote(mut nfc_dev: *mut nfc_dev) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!((*(nfc_dev)).is_vreg_enabled)) {
        { {
}
_printk(((b"\x013NxpDrv: %s: regulator already disabled\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_unvote\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = regulator_disable((*(nfc_dev)).reg);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: regulator_disable failed\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_unvote\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (*(nfc_dev)).is_vreg_enabled = ((0 as i32)) != 0;
    ret = regulator_set_voltage((*(nfc_dev)).reg, (0 as i32), (1950000 as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: set voltage failed\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_unvote\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = regulator_set_load((*(nfc_dev)).reg, (0 as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: set load failed\n\0".as_ptr()) as *const u8), ((b"nfc_ldo_unvote\0".as_ptr()) as *const u8)) };
    }
    return ret;
}

