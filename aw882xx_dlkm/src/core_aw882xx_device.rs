// ===========================================================================
// LAYER 1: Module Core Logic — aw882xx_device
// Source: qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_device.c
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
    pub static mut g_fade_in_time: u32 = (((100 as i32)) as u32);
    pub static mut g_fade_out_time: u32 = (((500 as i32)) as u32);
    pub static mut g_dev_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (g_dev_list))) as *mut list_head);
__init.prev = (((&raw mut (g_dev_list))) as *mut list_head);
__init } };
    pub static mut g_dev_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    #[unsafe(no_mangle)]
    pub static mut g_algo_auth_st: i32 = 0 as i32;
    pub static aw_algo_auth_misc_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(aw_algo_auth_misc_open);
__init.release = Some(aw_algo_auth_misc_release);
__init.unlocked_ioctl = Some(aw_algo_auth_misc_unlocked_ioctl);
__init } };
    pub static mut misc_algo_auth: miscdevice = unsafe { { let mut __init: miscdevice = core::mem::zeroed();
__init.name = ((b"awinic_ctl\0".as_ptr()) as *const u8);
__init.minor = (255 as i32);
__init.fops = (((&raw const (aw_algo_auth_misc_fops))) as *const file_operations);
__init } };
}
use __globals::g_fade_in_time;
use __globals::g_fade_out_time;
use __globals::g_dev_list;
use __globals::g_dev_lock;
pub use __globals::g_algo_auth_st;
use __globals::aw_algo_auth_misc_fops;
use __globals::misc_algo_auth;

// source line 51
unsafe extern "C" fn aw_dev_get_encrypted_value(mut aw_dev: *mut aw_device, mut r#in: u32, mut out: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut desc: *mut aw_auth_desc = (((&raw mut (*(aw_dev)).auth_desc)) as *mut aw_auth_desc);
    if (((!(((*(desc)).reg_in) != 0))) || ((!(((*(desc)).reg_out) != 0)))) {
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((((*(aw_dev)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_dev)).i2c, (*(desc)).reg_in, r#in);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (*(desc)).reg_out, out);
    return ret;
}

// source line 135
unsafe extern "C" fn aw_algo_auth_misc_ops_write(mut aw_dev: *mut aw_device, mut cmd: u32, mut arg: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data_len: u32 = ((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)));
    let mut algo_data: algo_auth_data = core::mem::zeroed::<algo_auth_data>();
    (0 as i32);
    if (copy_from_user((((((&raw mut (algo_data))) as *mut algo_auth_data)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((data_len) as u64))) != 0 {
        ret = ((14 as i32)).wrapping_neg();
    }
    aw882xx_dev_algo_auth_set(aw_dev, (((&raw mut (algo_data))) as *mut algo_auth_data));
    (0 as i32);
    return ret;
}

// source line 154
unsafe extern "C" fn aw_algo_auth_misc_ops_read(mut aw_dev: *mut aw_device, mut cmd: u32, mut arg: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data_len: i16 = ((((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) as i16);
    let mut algo_data: algo_auth_data = core::mem::zeroed::<algo_auth_data>();
    (0 as i32);
    memset((((((&raw mut (algo_data))) as *mut algo_auth_data)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    aw882xx_dev_algo_auth_get(aw_dev, (((&raw mut (algo_data))) as *mut algo_auth_data));
    if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((((&raw mut (algo_data))) as *mut algo_auth_data)) as *mut u8)) as *const core::ffi::c_void), ((data_len) as u64))) != 0 {
        ret = ((14 as i32)).wrapping_neg();
    }
    (0 as i32);
    return ret;
}

// source line 174
unsafe extern "C" fn aw_algo_auth_misc_ops(mut aw_dev: *mut aw_device, mut cmd: u32, mut arg: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((cmd) as i128) {
        3222566658 => '__kf_sw_1: {
            {
                ret = aw_algo_auth_misc_ops_write(aw_dev, cmd, arg);
            }
            break '__kf_sw_1;
        },
        3222566657 => '__kf_sw_1: {
            {
                ret = aw_algo_auth_misc_ops_read(aw_dev, cmd, arg);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupported  cmd %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_algo_auth_misc_ops\0".as_ptr()) as *const u8), cmd) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 195
unsafe extern "C" fn aw_algo_auth_misc_unlocked_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    if ((((((cmd) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) != ((((119 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: cmd magic err\n\0".as_ptr()) as *const u8), ((b"aw_algo_auth_misc_unlocked_ioctl\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    aw_dev = (((*(file)).private_data) as *mut aw_device);
    ret = aw_algo_auth_misc_ops(aw_dev, cmd, arg);
    if (ret) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 234
unsafe extern "C" fn aw_algo_auth_misc_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: get dev list failed\n\0".as_ptr()) as *const u8), ((b"aw_algo_auth_misc_open\0".as_ptr()) as *const u8)) };
        (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        return ((22 as i32)).wrapping_neg();
    }
    {
        pos = (*(dev_list)).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
            if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
            if (((*(local_dev)).channel) == ((0 as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((local_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device))) {
        { {
}
_printk(((b"\x013[Awinic]%s: can't find dev num %d\n\0".as_ptr()) as *const u8), ((b"aw_algo_auth_misc_open\0".as_ptr()) as *const u8), (0 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(file)).private_data = ((local_dev) as *mut core::ffi::c_void);
    (0 as i32);
    return (0 as i32);
}

// source line 266
unsafe extern "C" fn aw_algo_auth_misc_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (0 as i32);
    return (0 as i32);
}

// source line 290
unsafe extern "C" fn aw_algo_auth_misc_init(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = misc_register((((&raw mut (misc_algo_auth))) as *mut miscdevice));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: misc register fail: %d\n\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_algo_auth_misc_init\0".as_ptr()) as *const u8), ret) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 303
unsafe extern "C" fn aw_algo_auth_misc_deinit(mut aw_dev: *mut aw_device) {
    misc_deregister((((&raw mut (misc_algo_auth))) as *mut miscdevice));
    (0 as i32);
}

// source line 311
unsafe extern "C" fn aw_dev_reg_dump(mut aw_dev: *mut aw_device) {
    let mut reg_num: i32 = (*(aw_dev)).reg_num;
    let mut i: u8 = (0 as u8);
    let mut reg_val: u32 = (0 as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (reg_num))) { break '__kf_loop_1; }
            ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, i, (((&raw mut (reg_val))) as *mut u32));
            (0 as i32);
        }
    }
}

// source line 324
unsafe extern "C" fn aw_dev_get_icalk(mut aw_dev: *mut aw_device, mut icalk: *mut i16) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut reg_val: u32 = (0 as u32);
    let mut reg_icalk: u16 = (0 as u16);
    let mut reg_icalkl: u16 = (0 as u16);
    let mut desc: *mut aw_vcalb_desc = (((&raw mut (*(aw_dev)).vcalb_desc)) as *mut aw_vcalb_desc);
    if (((*(desc)).icalkl_reg) == ((((255 as i32)) as u32))) {
        ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).icalk_reg) as u8), (((&raw mut (reg_val))) as *mut u32));
        reg_icalk = ((((((((reg_val) as u16)) as u32)) & ((!((*(desc)).icalk_reg_mask))))) as u16);
    } else {
        ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).icalk_reg) as u8), (((&raw mut (reg_val))) as *mut u32));
        reg_icalk = ((((((((reg_val) as u16)) as u32)) & ((!((*(desc)).icalk_reg_mask))))) as u16);
        ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).icalkl_reg) as u8), (((&raw mut (reg_val))) as *mut u32));
        reg_icalkl = ((((((((reg_val) as u16)) as u32)) & ((!((*(desc)).icalkl_reg_mask))))) as u16);
        if (((*(aw_dev)).efuse_check) == ((1 as i32))) {
            reg_icalk = ((((((((reg_icalk) as i32)) >> (((*(desc)).icalk_shift) as u32))) | (((((reg_icalkl) as i32)) >> (((*(desc)).icalkl_shift) as u32))))) as u16);
        } else {
            reg_icalk = ((((((((reg_icalk) as i32)) >> (((*(desc)).icalk_shift) as u32))) & (((((reg_icalkl) as i32)) >> (((*(desc)).icalkl_shift) as u32))))) as u16);
        }
    }
    if (((((reg_icalk) as u32)) & ((!((*(desc)).icalk_sign_mask))))) != 0 {
        reg_icalk = ((((((reg_icalk) as u32)) | ((!((*(desc)).icalk_neg_mask))))) as u16);
    }
    (*(icalk)) = ((reg_icalk) as i16);
    return ret;
}

// source line 359
unsafe extern "C" fn aw_dev_get_vcalk(mut aw_dev: *mut aw_device, mut vcalk: *mut i16) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut reg_val: u32 = (0 as u32);
    let mut reg_vcalk: u16 = (0 as u16);
    let mut reg_vcalkl: u16 = (0 as u16);
    let mut desc: *mut aw_vcalb_desc = (((&raw mut (*(aw_dev)).vcalb_desc)) as *mut aw_vcalb_desc);
    if (((*(desc)).vcalkl_reg) == ((((255 as i32)) as u32))) {
        ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).vcalk_reg) as u8), (((&raw mut (reg_val))) as *mut u32));
        reg_vcalk = ((((((((reg_val) as u16)) as u32)) & ((!((*(desc)).vcalk_reg_mask))))) as u16);
    } else {
        ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).vcalk_reg) as u8), (((&raw mut (reg_val))) as *mut u32));
        reg_vcalk = ((((((((reg_val) as u16)) as u32)) & ((!((*(desc)).vcalk_reg_mask))))) as u16);
        ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).vcalkl_reg) as u8), (((&raw mut (reg_val))) as *mut u32));
        reg_vcalkl = ((((((((reg_val) as u16)) as u32)) & ((!((*(desc)).vcalkl_reg_mask))))) as u16);
        if (((*(aw_dev)).efuse_check) == ((1 as i32))) {
            reg_vcalk = ((((((((reg_vcalk) as i32)) >> (((*(desc)).vcalk_shift) as u32))) | (((((reg_vcalkl) as i32)) >> (((*(desc)).vcalkl_shift) as u32))))) as u16);
        } else {
            reg_vcalk = ((((((((reg_vcalk) as i32)) >> (((*(desc)).vcalk_shift) as u32))) & (((((reg_vcalkl) as i32)) >> (((*(desc)).vcalkl_shift) as u32))))) as u16);
        }
    }
    if (((((reg_vcalk) as u32)) & ((!((*(desc)).vcalk_sign_mask))))) != 0 {
        reg_vcalk = ((((((reg_vcalk) as u32)) | ((!((*(desc)).vcalk_neg_mask))))) as u16);
    }
    (*(vcalk)) = ((reg_vcalk) as i16);
    return ret;
}

// source line 394
unsafe extern "C" fn aw_dev_set_vcalb(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut reg_val: u32 = 0 as u32;
    let mut vcalb: i32 = 0 as i32;
    let mut icalk: i32 = 0 as i32;
    let mut vcalk: i32 = 0 as i32;
    let mut icalk_val: i16 = (0 as i16);
    let mut vcalk_val: i16 = (0 as i16);
    let mut desc: *mut aw_vcalb_desc = (((&raw mut (*(aw_dev)).vcalb_desc)) as *mut aw_vcalb_desc);
    if (((((*(desc)).icalk_reg) == ((((255 as i32)) as u32)))) || ((((*(desc)).vcalb_reg) == ((((255 as i32)) as u32))))) {
        (0 as i32);
        return (0 as i32);
    }
    ret = aw_dev_get_icalk(aw_dev, (((&raw mut (icalk_val))) as *mut i16));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = aw_dev_get_vcalk(aw_dev, (((&raw mut (vcalk_val))) as *mut i16));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    icalk = (((*(desc)).cabl_base_value).wrapping_add((((*(desc)).icalk_value_factor).wrapping_mul(((icalk_val) as i32)))));
    vcalk = (((*(desc)).cabl_base_value).wrapping_add((((*(desc)).vcalk_value_factor).wrapping_mul(((vcalk_val) as i32)))));
    if (!((vcalk) != 0)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: vcalk is 0\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_set_vcalb\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    vcalb = { let __a: i32 = (((*(desc)).vcal_factor).wrapping_mul(icalk)); let __b: i32 = vcalk; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    reg_val = ((vcalb) as u32);
    (0 as i32);
    ret = ((((*(aw_dev)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).vcalb_reg) as u8), reg_val);
    (0 as i32);
    return ret;
}

// source line 439
unsafe extern "C" fn aw_dev_reg_value_check(mut aw_dev: *mut aw_device, mut reg_addr: u32, mut reg_val: u32) -> u32 {
    let mut int_desc: *mut aw_int_desc = (((&raw mut (*(aw_dev)).int_desc)) as *mut aw_int_desc);
    let mut profctrl_desc: *mut aw_profctrl_desc = (((&raw mut (*(aw_dev)).profctrl_desc)) as *mut aw_profctrl_desc);
    let mut bstctrl_desc: *mut aw_bstctrl_desc = (((&raw mut (*(aw_dev)).bstctrl_desc)) as *mut aw_bstctrl_desc);
    let mut work_mode: *mut aw_work_mode = (((&raw mut (*(aw_dev)).work_mode)) as *mut aw_work_mode);
    if ((reg_addr) == ((*(int_desc)).mask_reg)) {
        (*(int_desc)).int_mask = reg_val;
        reg_val = (*(int_desc)).mask_default;
    }
    if (((*(profctrl_desc)).reg) != ((((255 as i32)) as u32))) {
        if ((reg_addr) == ((*(profctrl_desc)).reg)) {
            (*(profctrl_desc)).cfg_mode = ((reg_val) & ((!((*(profctrl_desc)).mask))));
        }
        if ((reg_addr) == ((*(bstctrl_desc)).reg)) {
            (*(bstctrl_desc)).cfg_type = ((reg_val) & ((!((*(bstctrl_desc)).mask))));
        }
    }
    if ((reg_addr) == (((*(aw_dev)).amppd_desc).reg)) {
        { let __old = reg_val; let __nv = (__old & (((*(aw_dev)).amppd_desc).mask)); reg_val = __nv; __nv };
        { let __old = reg_val; let __nv = (__old | (((*(aw_dev)).amppd_desc).enable)); reg_val = __nv; __nv };
    }
    if ((((((*(aw_dev)).efcheck_desc).reg) != ((((255 as i32)) as u32)))) && (((reg_addr) == (((*(aw_dev)).efcheck_desc).reg)))) {
        if ((((reg_val) & ((!(((*(aw_dev)).efcheck_desc).mask))))) == (((*(aw_dev)).efcheck_desc).or_val)) {
            (*(aw_dev)).efuse_check = (1 as i32);
        } else {
            (*(aw_dev)).efuse_check = (0 as i32);
        }
        (0 as i32);
    }
    if ((reg_addr) == ((*(work_mode)).reg)) {
        if ((((reg_val) & ((!((*(work_mode)).mask))))) == ((*(work_mode)).rcv_val)) {
            (*(aw_dev)).monitor_start = (0 as u32);
        } else {
            (*(aw_dev)).monitor_start = (((1 as i32)) as u32);
        }
    }
    if ((reg_addr) == (((*(aw_dev)).pwd_desc).reg)) {
        { let __old = reg_val; let __nv = (__old & (((*(aw_dev)).pwd_desc).mask)); reg_val = __nv; __nv };
        { let __old = reg_val; let __nv = (__old | (((*(aw_dev)).pwd_desc).enable)); reg_val = __nv; __nv };
    }
    if ((reg_addr) == (((*(aw_dev)).mute_desc).reg)) {
        { let __old = reg_val; let __nv = (__old & (((*(aw_dev)).mute_desc).mask)); reg_val = __nv; __nv };
        { let __old = reg_val; let __nv = (__old | (((*(aw_dev)).mute_desc).enable)); reg_val = __nv; __nv };
    }
    if ((reg_addr) == (((*(aw_dev)).uls_hmute_desc).reg)) {
        { let __old = reg_val; let __nv = (__old & (((*(aw_dev)).uls_hmute_desc).mask)); reg_val = __nv; __nv };
        { let __old = reg_val; let __nv = (__old | (((*(aw_dev)).uls_hmute_desc).enable)); reg_val = __nv; __nv };
    }
    if ((reg_addr) == (((*(aw_dev)).txen_desc).reg)) {
        ((*(aw_dev)).txen_desc).cfg_val = ((reg_val) & ((!(((*(aw_dev)).txen_desc).mask))));
        (0 as i32);
        { let __old = reg_val; let __nv = (__old & (((*(aw_dev)).txen_desc).mask)); reg_val = __nv; __nv };
        { let __old = reg_val; let __nv = (__old | (((*(aw_dev)).txen_desc).disable)); reg_val = __nv; __nv };
    }
    if ((reg_addr) == (((*(aw_dev)).volume_desc).reg)) {
        if (((*(aw_dev)).ops).aw_reg_val_to_db).is_some() {
            ((*(aw_dev)).volume_desc).init_volume = ((((((*(aw_dev)).ops).aw_reg_val_to_db).unwrap_unchecked())(((((reg_val) & ((!(((*(aw_dev)).volume_desc).mask))))) >> ((((*(aw_dev)).volume_desc).shift) as u32)))) as i32);
        } else {
            (0 as i32);
        }
    }
    if ((reg_addr) == (((*(aw_dev)).dither_desc).reg)) {
        (*(aw_dev)).dither_st = ((reg_val) & ((!(((*(aw_dev)).dither_desc).mask))));
        (0 as i32);
    }
    return reg_val;
}

// source line 546
unsafe extern "C" fn aw_dev_reg_fw_update(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut i: i32 = (0 as i32);
    let mut reg_addr: u32 = (0 as u32);
    let mut reg_val: u32 = (0 as u32);
    let mut reg_data: *mut aw_sec_data_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_sec_data_desc);
    let mut data: *mut i16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    let mut data_len: i32 = 0 as i32;
    let mut prof_name: *mut u8 = aw882xx_dev_get_prof_name(aw_dev, (((*(aw_dev)).set_prof) as i32));
    if ((prof_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get prof name failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_reg_fw_update\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    reg_data = aw882xx_dev_get_prof_data(aw_dev, (((*(aw_dev)).set_prof) as i32), (0 as i32));
    if ((reg_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_sec_data_desc))) {
        return ((22 as i32)).wrapping_neg();
    }
    data = (((*(reg_data)).data) as *mut i16);
    data_len = (((((*(reg_data)).len) >> (((1 as i32)) as u32))) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
            if !(((i) < (data_len))) { break '__kf_loop_1; }
            reg_addr = (((*(data).wrapping_offset((i) as isize))) as u32);
            reg_val = (((*(data).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as u32);
            reg_val = aw_dev_reg_value_check(aw_dev, reg_addr, reg_val);
            if ((reg_addr) == (((*(aw_dev)).vcalb_desc).vcalb_reg)) {
                continue '__kf_loop_1;
            }
            (0 as i32);
            ret = ((((*(aw_dev)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_dev)).i2c, ((reg_addr) as u8), reg_val);
            if ((ret) < ((0 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    aw882xx_spin_set_record_val(aw_dev);
    ret = aw_dev_set_vcalb(aw_dev);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: can't set vcalb\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_reg_fw_update\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if (((((*(aw_dev)).cur_prof) as i32)) != ((((*(aw_dev)).set_prof) as i32))) {
        ((*(aw_dev)).volume_desc).ctl_volume = (0 as i32);
    }
    if ((*(aw_dev)).fade_en) != 0 {
        aw882xx_dev_set_volume(aw_dev, ((((*(aw_dev)).volume_desc).mute_volume) as u32));
    }
    (0 as i32);
    return ret;
}

// source line 611
unsafe extern "C" fn aw_dev_fade_in(mut aw_dev: *mut aw_device) {
    let mut i: i32 = (0 as i32);
    let mut fade_step: i32 = (((*(aw_dev)).vol_step) as i32);
    let mut desc: *mut aw_volume_desc = (((&raw mut (*(aw_dev)).volume_desc)) as *mut aw_volume_desc);
    let mut fade_in_vol: i32 = (*(desc)).ctl_volume;
    if (!(((*(aw_dev)).fade_en) != 0)) {
        return;
    }
    if ((((fade_step) == ((0 as i32)))) || (((g_fade_in_time) == ((0 as u32))))) {
        aw882xx_dev_set_volume(aw_dev, ((fade_in_vol) as u32));
        return;
    }
    {
        i = (*(desc)).mute_volume;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_sub(fade_step); i = __nv; __nv }; }
            if !(((i) >= (fade_in_vol))) { break '__kf_loop_1; }
            aw882xx_dev_set_volume(aw_dev, ((i) as u32));
            usleep_range(((g_fade_in_time) as u64), ((((g_fade_in_time).wrapping_add((((10 as i32)) as u32)))) as u64));
        }
    }
    if ((i) != (fade_in_vol)) {
        aw882xx_dev_set_volume(aw_dev, ((fade_in_vol) as u32));
    }
}

// source line 636
unsafe extern "C" fn aw_dev_fade_out(mut aw_dev: *mut aw_device) {
    let mut i: i32 = (0 as i32);
    let mut fade_step: i32 = (((*(aw_dev)).vol_step) as i32);
    let mut desc: *mut aw_volume_desc = (((&raw mut (*(aw_dev)).volume_desc)) as *mut aw_volume_desc);
    if (!(((*(aw_dev)).fade_en) != 0)) {
        return;
    }
    if ((((fade_step) == ((0 as i32)))) || (((g_fade_out_time) == ((0 as u32))))) {
        aw882xx_dev_set_volume(aw_dev, (((*(desc)).mute_volume) as u32));
        return;
    }
    {
        i = (*(desc)).ctl_volume;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add(fade_step); i = __nv; __nv }; }
            if !(((i) <= ((*(desc)).mute_volume))) { break '__kf_loop_1; }
            aw882xx_dev_set_volume(aw_dev, ((i) as u32));
            usleep_range(((g_fade_out_time) as u64), ((((g_fade_out_time).wrapping_add((((10 as i32)) as u32)))) as u64));
        }
    }
    if ((i) != ((*(desc)).mute_volume)) {
        aw882xx_dev_set_volume(aw_dev, (((*(desc)).mute_volume) as u32));
        usleep_range(((g_fade_out_time) as u64), ((((g_fade_out_time).wrapping_add((((10 as i32)) as u32)))) as u64));
    }
}

// source line 661
unsafe extern "C" fn aw_dev_switch(mut aw_dev: *mut aw_device, mut btn: *mut aw_switch_desc, mut enable: bool) {
    (0 as i32);
    if enable {
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(btn)).reg) as u8), (*(btn)).mask, (*(btn)).enable);
    } else {
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(btn)).reg) as u8), (*(btn)).mask, (*(btn)).disable);
    }
    (0 as i32);
}

// source line 676
unsafe extern "C" fn aw_dev_mode1_pll_check(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut i: u8 = 0 as u8;
    let mut reg_val: u32 = (0 as u32);
    let mut desc: *mut aw_sysst_desc = (((&raw mut (*(aw_dev)).sysst_desc)) as *mut aw_sysst_desc);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((10 as i32)))) { break '__kf_loop_1; }
            ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).reg) as u8), (((&raw mut (reg_val))) as *mut u32));
            if ((((reg_val) & ((*(desc)).pll_check))) == ((*(desc)).pll_check)) {
                ret = (0 as i32);
                break '__kf_loop_1;
            }
            (0 as i32);
            usleep_range((((2000 as i32)) as u64), (((2010 as i32)) as u64));
        }
    }
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: pll&clk check fail\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_mode1_pll_check\0".as_ptr()) as *const u8)) };
    } else {
        (0 as i32);
    }
    return ret;
}

// source line 702
unsafe extern "C" fn aw_dev_mode2_pll_check(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut reg_val: u32 = (0 as u32);
    let mut cco_mux_desc: *mut aw_cco_mux_desc = (((&raw mut (*(aw_dev)).cco_mux_desc)) as *mut aw_cco_mux_desc);
    ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(cco_mux_desc)).reg) as u8), (((&raw mut (reg_val))) as *mut u32));
    { let __old = reg_val; let __nv = (__old & ((!((*(cco_mux_desc)).mask)))); reg_val = __nv; __nv };
    (0 as i32);
    if ((reg_val) == ((*(cco_mux_desc)).divided_val)) {
        (0 as i32);
        return ret;
    }
    ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(cco_mux_desc)).reg) as u8), (*(cco_mux_desc)).mask, (*(cco_mux_desc)).divided_val);
    ret = aw_dev_mode1_pll_check(aw_dev);
    ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(cco_mux_desc)).reg) as u8), (*(cco_mux_desc)).mask, (*(cco_mux_desc)).bypass_val);
    if ((ret) == ((0 as i32))) {
        usleep_range((((2000 as i32)) as u64), (((2010 as i32)) as u64));
        ret = aw_dev_mode1_pll_check(aw_dev);
    }
    return ret;
}

// source line 734
unsafe extern "C" fn aw_dev_syspll_check(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    ret = aw_dev_mode1_pll_check(aw_dev);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: mode1 check iis failed try switch to mode2 check\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_syspll_check\0".as_ptr()) as *const u8)) };
        ret = aw_dev_mode2_pll_check(aw_dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: mode2 check iis failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_syspll_check\0".as_ptr()) as *const u8)) };
        }
    }
    return ret;
}

// source line 751
unsafe extern "C" fn aw_dev_sysst_check(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut i: u8 = 0 as u8;
    let mut reg_val: u32 = (0 as u32);
    let mut check_value: u32 = (0 as u32);
    let mut desc: *mut aw_sysst_desc = (((&raw mut (*(aw_dev)).sysst_desc)) as *mut aw_sysst_desc);
    let mut noise_gate_desc: *mut aw_switch_desc = (((&raw mut (*(aw_dev)).noise_gate_desc)) as *mut aw_switch_desc);
    check_value = (*(desc)).st_check;
    if (((*(noise_gate_desc)).reg) != ((((255 as i32)) as u32))) {
        ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(noise_gate_desc)).reg) as u8), (((&raw mut (reg_val))) as *mut u32));
        if (((reg_val) & ((!((*(noise_gate_desc)).mask))))) != 0 {
            check_value = (*(desc)).st_check;
        } else {
            check_value = (*(desc)).st_sws_check;
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((10 as i32)))) { break '__kf_loop_1; }
            ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).reg) as u8), (((&raw mut (reg_val))) as *mut u32));
            if ((((((reg_val) & ((!((*(desc)).mask))))) & (check_value))) == (check_value)) {
                ret = (0 as i32);
                break '__kf_loop_1;
            }
            (0 as i32);
            usleep_range((((2000 as i32)) as u64), (((2010 as i32)) as u64));
        }
    }
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: check fail\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_sysst_check\0".as_ptr()) as *const u8)) };
    } else {
        (0 as i32);
    }
    return ret;
}

// source line 789
unsafe extern "C" fn aw_dev_soft_reset(mut aw_dev: *mut aw_device) {
    let mut reset: *mut aw_soft_rst = (((&raw mut (*(aw_dev)).soft_rst)) as *mut aw_soft_rst);
    ((((*(aw_dev)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_dev)).i2c, (((*(reset)).reg) as u8), (((*(reset)).reg_value) as u32));
    (0 as i32);
}

// source line 797
unsafe extern "C" fn aw_dev_cali_re_update(mut aw_dev: *mut aw_device) {
    let mut desc: *mut aw_cali_desc = (((&raw mut (*(aw_dev)).cali_desc)) as *mut aw_cali_desc);
    if ((((((*(desc)).mode) as i32)) != 0) && ((((*(desc)).cali_re) != ((0 as i32))))) {
        if (((((((*(desc)).cali_re) as u32)) >= ((*(aw_dev)).re_min))) && ((((((*(desc)).cali_re) as u32)) <= ((*(aw_dev)).re_max)))) {
            aw882xx_dsp_write_cali_re(aw_dev, (*(desc)).cali_re);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: cali re is out of range\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_cali_re_update\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 810
unsafe extern "C" fn aw_dev_vol_offset_update(mut aw_dev: *mut aw_device) {
    let mut offset: i32 = ((1 as i32)).wrapping_neg();
    if (((*(aw_dev)).ops).aw_get_voltage_offset).is_some() {
        ((((*(aw_dev)).ops).aw_get_voltage_offset).unwrap_unchecked())(aw_dev, (((&raw mut (offset))) as *mut i32));
    } else {
        (0 as i32);
        return;
    }
    if ((*(aw_dev)).voltage_offset_debug) != 0 {
        offset = (*(aw_dev)).voltage_offset;
    }
    aw882xx_dsp_write_vol_offset(aw_dev, offset);
}

// source line 828
unsafe extern "C" fn aw_dev_boost_type_set(mut aw_dev: *mut aw_device) {
    let mut profctrl_desc: *mut aw_profctrl_desc = (((&raw mut (*(aw_dev)).profctrl_desc)) as *mut aw_profctrl_desc);
    let mut bstctrl_desc: *mut aw_bstctrl_desc = (((&raw mut (*(aw_dev)).bstctrl_desc)) as *mut aw_bstctrl_desc);
    (0 as i32);
    if (((((*(profctrl_desc)).reg) == ((((255 as i32)) as u32)))) || ((((*(bstctrl_desc)).reg) == ((((255 as i32)) as u32))))) {
        return;
    }
    ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(profctrl_desc)).reg) as u8), (*(profctrl_desc)).mask, (*(profctrl_desc)).spk_mode);
    ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(bstctrl_desc)).reg) as u8), (*(bstctrl_desc)).mask, (*(bstctrl_desc)).frc_bst);
}

// source line 850
unsafe extern "C" fn aw_dev_boost_type_recover(mut aw_dev: *mut aw_device) {
    let mut profctrl_desc: *mut aw_profctrl_desc = (((&raw mut (*(aw_dev)).profctrl_desc)) as *mut aw_profctrl_desc);
    let mut bstctrl_desc: *mut aw_bstctrl_desc = (((&raw mut (*(aw_dev)).bstctrl_desc)) as *mut aw_bstctrl_desc);
    (0 as i32);
    if (((((*(profctrl_desc)).reg) == ((((255 as i32)) as u32)))) || ((((*(bstctrl_desc)).reg) == ((((255 as i32)) as u32))))) {
        return;
    }
    ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(bstctrl_desc)).reg) as u8), (*(bstctrl_desc)).mask, (*(bstctrl_desc)).tsp_type);
    usleep_range((((5000 as i32)) as u64), (((5050 as i32)) as u64));
    ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(bstctrl_desc)).reg) as u8), (*(bstctrl_desc)).mask, (*(bstctrl_desc)).cfg_type);
    ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(profctrl_desc)).reg) as u8), (*(profctrl_desc)).mask, (*(profctrl_desc)).cfg_mode);
}

// source line 878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_dev_i2s_enable(mut aw_dev: *mut aw_device, mut flag: bool) {
    let mut txen_desc: *mut aw_txen_desc = (((&raw mut (*(aw_dev)).txen_desc)) as *mut aw_txen_desc);
    let mut cali_desc: *mut aw_cali_desc = (((&raw mut (*(aw_dev)).cali_desc)) as *mut aw_cali_desc);
    (0 as i32);
    if (((*(txen_desc)).reg) == ((((255 as i32)) as u32))) {
        (0 as i32);
        return;
    }
    if flag {
        if (((((*(cali_desc)).mode) as i32)) == ((0 as i32))) {
            ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(txen_desc)).reg) as u8), (*(txen_desc)).mask, (*(txen_desc)).cfg_val);
        } else {
            ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(txen_desc)).reg) as u8), (*(txen_desc)).mask, (*(txen_desc)).enable);
        }
    } else {
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(txen_desc)).reg) as u8), (*(txen_desc)).mask, (*(txen_desc)).disable);
    }
}

// source line 913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_device_start(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    (0 as i32);
    if (((*(aw_dev)).status) == ((1 as i32))) {
        (0 as i32);
        return (0 as i32);
    }
    aw_dev_boost_type_set(aw_dev);
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).dither_desc)) as *mut aw_switch_desc), ((0 as i32)) != 0);
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).pwd_desc)) as *mut aw_switch_desc), ((0 as i32)) != 0);
    usleep_range((((2000 as i32)) as u64), (((2010 as i32)) as u64));
    if (!((*(aw_dev)).pll_check_disable)) {
        ret = aw_dev_syspll_check(aw_dev);
        if ((ret) < ((0 as i32))) {
            aw_dev_reg_dump(aw_dev);
            aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).pwd_desc)) as *mut aw_switch_desc), ((1 as i32)) != 0);
            (0 as i32);
            return ret;
        }
    }
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).amppd_desc)) as *mut aw_switch_desc), ((0 as i32)) != 0);
    usleep_range((((1000 as i32)) as u64), (((1050 as i32)) as u64));
    if (!((*(aw_dev)).pll_check_disable)) {
        ret = aw_dev_sysst_check(aw_dev);
        if ((ret) < ((0 as i32))) {
            aw_dev_reg_dump(aw_dev);
            aw_dev_i2s_enable(aw_dev, ((0 as i32)) != 0);
            aw882xx_dev_clear_int_status(aw_dev);
            aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).amppd_desc)) as *mut aw_switch_desc), ((1 as i32)) != 0);
            aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).pwd_desc)) as *mut aw_switch_desc), ((1 as i32)) != 0);
            return ((22 as i32)).wrapping_neg();
        }
    }
    aw_dev_boost_type_recover(aw_dev);
    aw_dev_i2s_enable(aw_dev, ((1 as i32)) != 0);
    if (((*(aw_dev)).ops).aw_reg_force_set).is_some() {
        ((((*(aw_dev)).ops).aw_reg_force_set).unwrap_unchecked())(aw_dev);
    }
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).uls_hmute_desc)) as *mut aw_switch_desc), ((0 as i32)) != 0);
    if ((*(aw_dev)).dither_st) != 0 {
        aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).dither_desc)) as *mut aw_switch_desc), ((1 as i32)) != 0);
    }
    if aw882xx_cali_check_result((((&raw mut (*(aw_dev)).cali_desc)) as *mut aw_cali_desc)) {
        aw882xx_dev_mute(aw_dev, ((0 as i32)) != 0);
    } else {
        aw882xx_dev_mute(aw_dev, ((1 as i32)) != 0);
    }
    aw882xx_dev_clear_int_status(aw_dev);
    aw882xx_dev_set_intmask(aw_dev, ((1 as i32)) != 0);
    aw882xx_monitor_start((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc));
    aw_dev_cali_re_update(aw_dev);
    aw_dev_vol_offset_update(aw_dev);
    (*(aw_dev)).status = (1 as i32);
    (0 as i32);
    return (0 as i32);
}

// source line 1002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_device_stop(mut aw_dev: *mut aw_device) -> i32 {
    (0 as i32);
    if (((*(aw_dev)).status) == ((0 as i32))) {
        (0 as i32);
        return (0 as i32);
    }
    (*(aw_dev)).status = (0 as i32);
    aw882xx_monitor_stop((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc));
    aw882xx_dev_clear_int_status(aw_dev);
    aw882xx_dev_set_intmask(aw_dev, ((0 as i32)) != 0);
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).uls_hmute_desc)) as *mut aw_switch_desc), ((1 as i32)) != 0);
    aw882xx_dev_mute(aw_dev, ((1 as i32)) != 0);
    usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
    aw_dev_i2s_enable(aw_dev, ((0 as i32)) != 0);
    usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).amppd_desc)) as *mut aw_switch_desc), ((1 as i32)) != 0);
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).pwd_desc)) as *mut aw_switch_desc), ((1 as i32)) != 0);
    (0 as i32);
    return (0 as i32);
}

// source line 1043
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_reg_update(mut aw_dev: *mut aw_device, mut force: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    if force {
        aw_dev_soft_reset(aw_dev);
        ret = aw_dev_reg_fw_update(aw_dev);
        if ((ret) < ((0 as i32))) {
            return ret;
        }
    } else {
        if (((((*(aw_dev)).cur_prof) as i32)) != ((((*(aw_dev)).set_prof) as i32))) {
            ret = aw_dev_reg_fw_update(aw_dev);
            if ((ret) < ((0 as i32))) {
                return ret;
            }
        }
    }
    (*(aw_dev)).cur_prof = (*(aw_dev)).set_prof;
    (0 as i32);
    return (0 as i32);
}

// source line 1066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_list_head(mut head: *mut *mut list_head) -> i32 {
    if (list_empty((((((&raw mut (g_dev_list))) as *mut list_head)) as *const list_head))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    (*(head)) = (((&raw mut (g_dev_list))) as *mut list_head);
    return (0 as i32);
}

// source line 1076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_mute(mut aw_dev: *mut aw_device, mut mute: bool) {
    let mut mute_desc: *mut aw_switch_desc = (((&raw mut (*(aw_dev)).mute_desc)) as *mut aw_switch_desc);
    (0 as i32);
    if mute {
        aw_dev_fade_out(aw_dev);
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(mute_desc)).reg) as u8), (*(mute_desc)).mask, (*(mute_desc)).enable);
        usleep_range((((5000 as i32)) as u64), (((5050 as i32)) as u64));
    } else {
        ((((*(aw_dev)).ops).aw_i2c_write_bits).unwrap_unchecked())((*(aw_dev)).i2c, (((*(mute_desc)).reg) as u8), (*(mute_desc)).mask, (*(mute_desc)).disable);
        aw_dev_fade_in(aw_dev);
    }
    (0 as i32);
}

// source line 1098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_set_volume(mut aw_dev: *mut aw_device, mut set_vol: u32) -> i32 {
    let mut hw_vol: u32 = (0 as u32);
    let mut reg_value: u32 = (0 as u32);
    let mut real_value: u32 = (0 as u32);
    let mut vol_desc: *mut aw_volume_desc = (((&raw mut (*(aw_dev)).volume_desc)) as *mut aw_volume_desc);
    hw_vol = ((set_vol).wrapping_add((((*(vol_desc)).init_volume) as u32)));
    if (((*(aw_dev)).ops).aw_db_val_to_reg).is_some() {
        real_value = ((((*(aw_dev)).ops).aw_db_val_to_reg).unwrap_unchecked())((if ((hw_vol) > ((((*(vol_desc)).mute_volume) as u32))) { (((*(vol_desc)).mute_volume) as u32) } else { hw_vol }));
    } else {
        real_value = (if ((hw_vol) > ((((*(vol_desc)).mute_volume) as u32))) { (((*(vol_desc)).mute_volume) as u32) } else { hw_vol });
    }
    ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(vol_desc)).reg) as u8), (((&raw mut (reg_value))) as *mut u32));
    (0 as i32);
    real_value = ((((real_value) << (((*(vol_desc)).shift) as u32))) | (((reg_value) & ((*(vol_desc)).mask))));
    ((((*(aw_dev)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_dev)).i2c, (((*(vol_desc)).reg) as u8), real_value);
    return (0 as i32);
}

// source line 1128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_volume(mut aw_dev: *mut aw_device, mut get_vol: *mut u32) -> i32 {
    let mut vol_desc: *mut aw_volume_desc = (((&raw mut (*(aw_dev)).volume_desc)) as *mut aw_volume_desc);
    let mut reg_value: u32 = (0 as u32);
    let mut real_value: u32 = (0 as u32);
    ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, (((*(vol_desc)).reg) as u8), (((&raw mut (reg_value))) as *mut u32));
    real_value = ((((reg_value) & ((!((*(vol_desc)).mask))))) >> (((*(vol_desc)).shift) as u32));
    if (((*(aw_dev)).ops).aw_reg_val_to_db).is_some() {
        real_value = ((((*(aw_dev)).ops).aw_reg_val_to_db).unwrap_unchecked())((if ((real_value) > ((((*(vol_desc)).mute_volume) as u32))) { (((*(vol_desc)).mute_volume) as u32) } else { real_value }));
    } else {
        real_value = (if ((real_value) > ((((*(vol_desc)).mute_volume) as u32))) { (((*(vol_desc)).mute_volume) as u32) } else { real_value });
    }
    (0 as i32);
    (*(get_vol)) = ((real_value).wrapping_sub((((*(vol_desc)).init_volume) as u32)));
    return (0 as i32);
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_algo_auth_get(mut aw_dev: *mut aw_device, mut algo_data: *mut algo_auth_data) -> i32 {
    (*(algo_data)).auth_mode = ((*(aw_dev)).auth_desc).auth_mode;
    (*(algo_data)).chip_id = ((*(aw_dev)).auth_desc).chip_id;
    (*(algo_data)).random = ((*(aw_dev)).auth_desc).random;
    (*(algo_data)).reg_crc = ((*(aw_dev)).auth_desc).reg_crc;
    (*(algo_data)).check_result = ((*(aw_dev)).auth_desc).check_result;
    (0 as i32);
    return (0 as i32);
}

// source line 1172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_algo_auth_set(mut aw_dev: *mut aw_device, mut algo_data: *mut algo_auth_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut encrypted_out: u32 = (0 as u32);
    (0 as i32);
    ((*(aw_dev)).auth_desc).auth_mode = (*(algo_data)).auth_mode;
    ((*(aw_dev)).auth_desc).random = (*(algo_data)).random;
    ((*(aw_dev)).auth_desc).chip_id = (16727 as i32);
    ((*(aw_dev)).auth_desc).check_result = (*(algo_data)).check_result;
    match (((*(algo_data)).auth_mode) as i128) {
        1 => '__kf_sw_1: {
            ((*(aw_dev)).auth_desc).reg_crc = (*(algo_data)).reg_crc;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = aw_dev_get_encrypted_value(aw_dev, (((*(algo_data)).random) as u32), (((&raw mut (encrypted_out))) as *mut u32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: get encrypted value failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_algo_auth_set\0".as_ptr()) as *const u8)) };
            }
            ((*(aw_dev)).auth_desc).reg_crc = ((encrypted_out) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport auth mode[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_algo_auth_set\0".as_ptr()) as *const u8), (*(algo_data)).auth_mode) };
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    (0 as i32);
    return ret;
}

// source line 1215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_cali_re(mut aw_dev: *mut aw_device, mut cali_re: *mut i32) -> i32 {
    return aw882xx_dsp_read_cali_re(aw_dev, cali_re);
}

// source line 1220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_init_cali_re(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cali_desc: *mut aw_cali_desc = (((&raw mut (*(aw_dev)).cali_desc)) as *mut aw_cali_desc);
    if ((*(cali_desc)).mode) != 0 {
        if (((*(cali_desc)).cali_re) == ((0 as i32))) {
            ret = aw882xx_cali_read_re_from_nvram((((&raw mut (*(cali_desc)).cali_re)) as *mut i32), (((*(aw_dev)).channel) as i32));
            if (ret) != 0 {
                (0 as i32);
                (*(cali_desc)).cali_re = (0 as i32);
                (*(cali_desc)).cali_result = (0 as i8);
                return (0 as i32);
            }
            if (((((((*(cali_desc)).cali_re) as u32)) < ((*(aw_dev)).re_min))) || ((((((*(cali_desc)).cali_re) as u32)) > ((*(aw_dev)).re_max)))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: out range re value: %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_init_cali_re\0".as_ptr()) as *const u8), (*(cali_desc)).cali_re) };
                (*(cali_desc)).cali_re = (0 as i32);
                if (((*(aw_dev)).cali_desc).cali_check_st) != 0 {
                    (*(cali_desc)).cali_result = ((((-1i128) as i32)) as i8);
                }
                return ((22 as i32)).wrapping_neg();
            }
            (0 as i32);
            if (((*(aw_dev)).cali_desc).cali_check_st) != 0 {
                (*(cali_desc)).cali_result = (((1 as i32)) as i8);
            }
        }
    } else {
        (0 as i32);
    }
    return ret;
}

// source line 1264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_dc_status(mut aw_dev: *mut aw_device) -> i32 {
    return aw882xx_dsp_get_dc_status(aw_dev);
}

// source line 1269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_iv_forbidden_output(mut aw_dev: *mut aw_device, mut power_waste: bool) {
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).psm_desc)) as *mut aw_switch_desc), power_waste);
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).mpd_desc)) as *mut aw_switch_desc), power_waste);
    aw_dev_switch(aw_dev, (((&raw mut (*(aw_dev)).dsmzth_desc)) as *mut aw_switch_desc), power_waste);
}

// source line 1281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_status(mut aw_dev: *mut aw_device) -> i32 {
    return (*(aw_dev)).status;
}

// source line 1286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_int_status(mut aw_dev: *mut aw_device, mut int_status: *mut u16) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut reg_val: u32 = (0 as u32);
    ret = ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, ((((*(aw_dev)).int_desc).st_reg) as u8), (((&raw mut (reg_val))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read interrupt reg fail, ret=%d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_get_int_status\0".as_ptr()) as *const u8), ret) };
    } else {
        (*(int_status)) = ((reg_val) as u16);
    }
    (0 as i32);
    return ret;
}

// source line 1302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_clear_int_status(mut aw_dev: *mut aw_device) {
    let mut int_status: u16 = (0 as u16);
    aw882xx_dev_get_int_status(aw_dev, (((&raw mut (int_status))) as *mut u16));
    aw882xx_dev_get_int_status(aw_dev, (((&raw mut (int_status))) as *mut u16));
    (0 as i32);
}

// source line 1313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_set_intmask(mut aw_dev: *mut aw_device, mut flag: bool) -> i32 {
    let mut desc: *mut aw_int_desc = (((&raw mut (*(aw_dev)).int_desc)) as *mut aw_int_desc);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    if (((((flag) as i32)) != 0) && ((((*(aw_dev)).status) == ((0 as i32))))) {
        flag = ((0 as i32)) != 0;
        (0 as i32);
    }
    if flag {
        ret = ((((*(aw_dev)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).mask_reg) as u8), (*(desc)).int_mask);
    } else {
        ret = ((((*(aw_dev)).ops).aw_i2c_write).unwrap_unchecked())((*(aw_dev)).i2c, (((*(desc)).mask_reg) as u8), (*(desc)).mask_default);
    }
    (0 as i32);
    return ret;
}

// source line 1333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_irq_reinit(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = aw_dev_reg_fw_update(aw_dev);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    return (0 as i32);
}

// source line 1350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_fade_vol_step(mut aw_dev: *mut aw_device) -> i32 {
    return (((*(aw_dev)).vol_step) as i32);
}

// source line 1355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_set_fade_vol_step(mut aw_dev: *mut aw_device, mut step: u32) {
    (*(aw_dev)).vol_step = step;
}

// source line 1360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_fade_time(mut time: *mut u32, mut fade_in: bool) {
    if fade_in {
        (*(time)) = g_fade_in_time;
    } else {
        (*(time)) = g_fade_out_time;
    }
}

// source line 1368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_set_fade_time(mut time: u32, mut fade_in: bool) {
    if fade_in {
        g_fade_in_time = time;
    } else {
        g_fade_out_time = time;
    }
}

// source line 1381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_monitor_hal_get_time(mut aw_dev: *mut aw_device, mut time: *mut u32) {
    aw882xx_monitor_hal_get_time((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc), time);
}

// source line 1386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_monitor_hal_work(mut aw_dev: *mut aw_device, mut vmax: *mut u32) {
    aw882xx_monitor_hal_work((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc), vmax);
}

// source line 1396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_deinit(mut aw_dev: *mut aw_device) {
    if ((aw_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device))) {
        return;
    }
    if ((((*(aw_dev)).prof_info).prof_desc) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc))) {
        kfree(((((*(aw_dev)).prof_info).prof_desc) as *const core::ffi::c_void));
        ((*(aw_dev)).prof_info).prof_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc);
        ((*(aw_dev)).prof_info).count = (0 as u32);
    }
}

// source line 1408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_init(mut aw_dev: *mut aw_device, mut aw_cfg: *mut aw_container) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((aw_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: aw_cfg is NULL\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_init\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    ret = aw882xx_dev_parse_acf(aw_dev, aw_cfg);
    if (ret) != 0 {
        aw882xx_dev_deinit(aw_dev);
        { {
}
_printk(((b"\x013[Awinic][%s]%s: aw_dev acf load failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_init\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    aw_dev_soft_reset(aw_dev);
    (*(aw_dev)).cur_prof = (0 as u8);
    (*(aw_dev)).set_prof = (0 as u8);
    ret = aw_dev_reg_fw_update(aw_dev);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    if (((*(aw_dev)).ops).aw_frcset_check).is_some() {
        ret = ((((*(aw_dev)).ops).aw_frcset_check).unwrap_unchecked())(aw_dev);
        if (ret) != 0 {
            return ret;
        }
    }
    (*(aw_dev)).status = (1 as i32);
    aw882xx_device_stop(aw_dev);
    (0 as i32);
    return (0 as i32);
}

// source line 1451
unsafe extern "C" fn aw_dev_parse_sound_channel_dt(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut channel_value: u32 = (0 as u32);
    let mut dev_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut local_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    ret = of_property_read_u32((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"sound-channel\0".as_ptr()) as *const u8), (((&raw mut (channel_value))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        channel_value = (0 as u32);
        (0 as i32);
    }
    (0 as i32);
    if ((channel_value) >= ((((8 as i32)) as u32))) {
        channel_value = (0 as u32);
    }
    if ((((((*(aw_dev)).ops).aw_get_dev_num).unwrap_unchecked())()) > ((0 as i32))) {
        ret = aw882xx_dev_get_list_head((((&raw mut (dev_list))) as *mut *mut list_head));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_sound_channel_dt\0".as_ptr()) as *const u8)) };
            return ret;
        }
        {
            pos = (*(dev_list)).next;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
                if !((!((list_is_head(((pos) as *const list_head), ((dev_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
                local_dev = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw_device) };
                if (((*(local_dev)).channel) == (channel_value)) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: sound-channel:%d already exists\n\0".as_ptr()) as *const u8), dev_name((((*(local_dev)).dev) as *const device)), ((b"aw_dev_parse_sound_channel_dt\0".as_ptr()) as *const u8), channel_value) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    (*(aw_dev)).channel = channel_value;
    return (0 as i32);
}

// source line 1497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_dev_parse_fade_flag_dt(mut aw_dev: *mut aw_device) {
    let mut ret: i32 = 0 as i32;
    let mut fade_en: u32 = (0 as u32);
    ret = of_property_read_u32((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"fade-flag\0".as_ptr()) as *const u8), (((&raw mut (fade_en))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        (0 as i32);
    }
    (*(aw_dev)).fade_en = ((fade_en) as i32);
    (0 as i32);
}

// source line 1510
unsafe extern "C" fn aw_dev_parse_dt(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = aw_dev_parse_sound_channel_dt(aw_dev);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: parse sound-channel failed!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_dt\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (*(aw_dev)).pll_check_disable = of_property_read_bool((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"pll-check-disable\0".as_ptr()) as *const u8));
    if (*(aw_dev)).pll_check_disable {
        (0 as i32);
    }
    aw882xx_dsp_parse_topo_id_dt(aw_dev);
    aw882xx_dsp_parse_port_id_dt(aw_dev);
    aw_dev_parse_fade_flag_dt(aw_dev);
    return ret;
}

// source line 1533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_probe(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    INIT_LIST_HEAD((((&raw mut (*(aw_dev)).list_node)) as *mut list_head));
    ret = aw_dev_parse_dt(aw_dev);
    if (ret) != 0 {
        return ret;
    }
    if (((*(aw_dev)).channel) == ((0 as u32))) {
        aw_algo_auth_misc_init(aw_dev);
    }
    ret = aw882xx_cali_init((((&raw mut (*(aw_dev)).cali_desc)) as *mut aw_cali_desc));
    if (ret) != 0 {
        return ret;
    }
    aw882xx_monitor_init((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc));
    ret = aw882xx_spin_init((((&raw mut (*(aw_dev)).spin_desc)) as *mut aw_spin_desc));
    if (ret) != 0 {
        return ret;
    }
    mutex_lock((((&raw mut (g_dev_lock))) as *mut mutex));
    list_add((((&raw mut (*(aw_dev)).list_node)) as *mut list_head), (((&raw mut (g_dev_list))) as *mut list_head));
    mutex_unlock((((&raw mut (g_dev_lock))) as *mut mutex));
    return (0 as i32);
}

// source line 1564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_remove(mut aw_dev: *mut aw_device) -> i32 {
    aw882xx_monitor_deinit((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc));
    aw882xx_cali_deinit((((&raw mut (*(aw_dev)).cali_desc)) as *mut aw_cali_desc));
    if (((*(aw_dev)).channel) == ((0 as u32))) {
        aw_algo_auth_misc_deinit(aw_dev);
    }
    return (0 as i32);
}

// source line 1574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_check_ef_lock(mut aw_dev: *mut aw_device) -> i32 {
    let mut ef_desc: *mut aw_ef_desc = (((&raw mut (*(aw_dev)).ef_desc)) as *mut aw_ef_desc);
    let mut i: u32 = (0 as u32);
    let mut reg_val: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ef_desc)).count))) { break '__kf_loop_1; }
            ((((*(aw_dev)).ops).aw_i2c_read).unwrap_unchecked())((*(aw_dev)).i2c, ((((*((((&raw mut (*(ef_desc)).sequence)) as *mut aw_ef_unit)).wrapping_offset((i) as isize))).reg) as u8), (((&raw mut (reg_val))) as *mut u32));
            if ((((reg_val) & ((!(((*((((&raw mut (*(ef_desc)).sequence)) as *mut aw_ef_unit)).wrapping_offset((i) as isize))).mask))))) != (((*((((&raw mut (*(ef_desc)).sequence)) as *mut aw_ef_unit)).wrapping_offset((i) as isize))).check_val)) {
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

