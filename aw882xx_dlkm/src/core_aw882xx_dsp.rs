// ===========================================================================
// LAYER 1: Module Core Logic — aw882xx_dsp
// Source: qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_dsp.c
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
    pub static mut g_aw_dsp_msg_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut g_aw_dsp_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut g_tx_topo_id: i32 = (268500736 as i32);
    pub static mut g_rx_topo_id: i32 = (268500737 as i32);
    pub static mut g_tx_port_id: i32 = (4103 as i32);
    pub static mut g_rx_port_id: i32 = (4102 as i32);
    pub static mut afe_param_msg_id: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((268516650 as i32)) as u32);
__init[1] = (((268516651 as i32)) as u32);
__init[2] = (((268516662 as i32)) as u32);
__init[3] = (((268516659 as i32)) as u32);
__init } };
}
use __globals::g_aw_dsp_msg_lock;
use __globals::g_aw_dsp_lock;
use __globals::g_tx_topo_id;
use __globals::g_rx_topo_id;
use __globals::g_tx_port_id;
use __globals::g_rx_port_id;
use __globals::afe_param_msg_id;

// source line 125
unsafe extern "C" fn aw_send_afe_cal_apr(mut param_id: u32, mut buf: *mut core::ffi::c_void, mut cmd_size: i32, mut write: bool) -> i32 {
    return (0 as i32);
}

// source line 130
unsafe extern "C" fn aw_send_afe_rx_module_enable(mut buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    return (0 as i32);
}

// source line 134
unsafe extern "C" fn aw_send_afe_tx_module_enable(mut buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    return (0 as i32);
}

// source line 138
unsafe extern "C" fn afe_get_topology(mut port_id: i32) -> i32 {
    return (0 as i32);
}

// source line 148
unsafe extern "C" fn aw_set_port_id(mut tx_port_id: i32, mut rx_port_id: i32) {
}

// source line 153
unsafe extern "C" fn aw_adm_param_enable(mut port_id: i32, mut module_id: i32, mut param_id: i32, mut enable: i32) -> i32 {
    return (0 as i32);
}

// source line 199
unsafe extern "C" fn aw_dsp_get_msg_num(mut dev_ch: i32, mut msg_num: *mut i32) -> i32 {
    match ((dev_ch) as i128) {
        0 => '__kf_sw_1: {
            (*(msg_num)) = (0 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(msg_num)) = (0 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(msg_num)) = (1 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(msg_num)) = (1 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(msg_num)) = (2 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(msg_num)) = (2 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(msg_num)) = (3 as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(msg_num)) = (3 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic]%s: can not find msg num, channel %d \n\0".as_ptr()) as *const u8), ((b"aw_dsp_get_msg_num\0".as_ptr()) as *const u8), dev_ch) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    (0 as i32);
    return (0 as i32);
}

// source line 235
unsafe extern "C" fn aw_dsp_get_check_sum(mut pos: i32, mut data: *mut core::ffi::c_void, mut size: i32, mut check_sum: *mut i32) {
    let mut i: i32 = (0 as i32);
    let mut sum_data: i32 = (0 as i32);
    {
        i = pos;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ({ let __a: u64 = ((size) as u64); let __b: u64 = (1u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            { let __old = sum_data; let __nv = __old.wrapping_add((((*((((data) as *mut u8)).wrapping_offset(((((1u64)).wrapping_mul(((i) as u64)))) as isize)))) as i32)); sum_data = __nv; __nv };
        }
    }
    (*(check_sum)) = sum_data;
}

// source line 311
unsafe extern "C" fn aw_afe_get_topology(mut param_id: u32) -> i32 {
    if ((param_id) == ((((268516627 as i32)) as u32))) {
        return afe_get_topology(g_tx_port_id);
    } else {
        return afe_get_topology(g_rx_port_id);
    }
    0 as i32
}

// source line 319
unsafe extern "C" fn aw_check_dsp_ready(mut param_id: u32) {
    let mut ret: i32 = aw_afe_get_topology(param_id);
    if ((param_id) == ((((268516627 as i32)) as u32))) {
        if ((ret) != (g_tx_topo_id)) {
            { {
}
_printk(((b"\x013[Awinic]%s: tx topo id is 0x%x\n\0".as_ptr()) as *const u8), ((b"aw_check_dsp_ready\0".as_ptr()) as *const u8), ret) };
        }
    } else {
        if ((ret) != (g_rx_topo_id)) {
            { {
}
_printk(((b"\x013[Awinic]%s: rx topo id is 0x%x\n\0".as_ptr()) as *const u8), ((b"aw_check_dsp_ready\0".as_ptr()) as *const u8), ret) };
        }
    }
}

// source line 334
unsafe extern "C" fn aw_qcom_write_data_to_dsp(mut param_id: u32, mut data: *mut core::ffi::c_void, mut size: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    aw_check_dsp_ready(param_id);
    mutex_lock((((&raw mut (g_aw_dsp_lock))) as *mut mutex));
    ret = aw_send_afe_cal_apr(param_id, data, size, ((1 as i32)) != 0);
    mutex_unlock((((&raw mut (g_aw_dsp_lock))) as *mut mutex));
    return ret;
}

// source line 345
unsafe extern "C" fn aw_qcom_read_data_from_dsp(mut param_id: u32, mut data: *mut core::ffi::c_void, mut size: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    aw_check_dsp_ready(param_id);
    mutex_lock((((&raw mut (g_aw_dsp_lock))) as *mut mutex));
    ret = aw_send_afe_cal_apr(param_id, data, size, ((0 as i32)) != 0);
    mutex_unlock((((&raw mut (g_aw_dsp_lock))) as *mut mutex));
    return ret;
}

// source line 359
unsafe extern "C" fn aw_dsp_set_afe_rx_module_enable(mut buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    return aw_send_afe_rx_module_enable(buf, size);
}

// source line 368
unsafe extern "C" fn aw_dsp_set_afe_tx_module_enable(mut buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    return aw_send_afe_tx_module_enable(buf, size);
}

// source line 377
unsafe extern "C" fn aw_dsp_get_afe_rx_module_enable(mut buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    return aw_qcom_read_data_from_dsp((((268516625 as i32)) as u32), buf, size);
}

// source line 386
unsafe extern "C" fn aw_dsp_get_afe_tx_module_enable(mut buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    return aw_qcom_read_data_from_dsp((((268516627 as i32)) as u32), buf, size);
}

// source line 396
unsafe extern "C" fn aw_read_msg_from_dsp(mut aw_dev: *mut aw_device, mut msg_id: u32, mut data_ptr: *mut u8, mut data_size: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut msg_num: i32 = 0 as i32;
    let mut hdr: [aw_msg_hdr; 2] = core::mem::zeroed::<[aw_msg_hdr; 2]>();
    '__lbl_dsp_msg_failed: {
        ret = (0 as i32);
        msg_num = ((22 as i32)).wrapping_neg();
        ret = aw_dsp_get_msg_num((((*(aw_dev)).channel) as i32), (((&raw mut (msg_num))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: get msg_num failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_read_msg_from_dsp\0".as_ptr()) as *const u8)) };
            return ret;
        }
        ((*((((&raw mut (hdr))) as *mut aw_msg_hdr)).wrapping_offset(((0 as i32)) as isize))).r#type = (0 as i32);
        ((*((((&raw mut (hdr))) as *mut aw_msg_hdr)).wrapping_offset(((0 as i32)) as isize))).opcode_id = (((*((((&raw mut (afe_param_msg_id))) as *mut u32)).wrapping_offset((msg_num) as isize))) as i32);
        ((*((((&raw mut (hdr))) as *mut aw_msg_hdr)).wrapping_offset(((0 as i32)) as isize))).version = (1 as i32);
        ((*((((&raw mut (hdr))) as *mut aw_msg_hdr)).wrapping_offset(((1 as i32)) as isize))).r#type = (1 as i32);
        ((*((((&raw mut (hdr))) as *mut aw_msg_hdr)).wrapping_offset(((1 as i32)) as isize))).opcode_id = ((msg_id) as i32);
        ((*((((&raw mut (hdr))) as *mut aw_msg_hdr)).wrapping_offset(((1 as i32)) as isize))).version = (1 as i32);
        mutex_lock((((&raw mut (g_aw_dsp_msg_lock))) as *mut mutex));
        ret = aw_qcom_write_data_to_dsp((*((((&raw mut (afe_param_msg_id))) as *mut u32)).wrapping_offset((msg_num) as isize)), (((((((((&raw mut (hdr))) as *mut aw_msg_hdr)).wrapping_offset(((1 as i32)) as isize))) as *mut aw_msg_hdr)) as *mut core::ffi::c_void), (((24u64)) as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic]%s: msg_id:0x%x, send cmd failed\n\0".as_ptr()) as *const u8), ((b"aw_read_msg_from_dsp\0".as_ptr()) as *const u8), msg_id) };
            break '__lbl_dsp_msg_failed;
        }
        ret = aw_qcom_read_data_from_dsp((*((((&raw mut (afe_param_msg_id))) as *mut u32)).wrapping_offset((msg_num) as isize)), ((data_ptr) as *mut core::ffi::c_void), ((data_size) as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic]%s: msg_id:0x%x, read data failed\n\0".as_ptr()) as *const u8), ((b"aw_read_msg_from_dsp\0".as_ptr()) as *const u8), msg_id) };
            break '__lbl_dsp_msg_failed;
        }
        mutex_unlock((((&raw mut (g_aw_dsp_msg_lock))) as *mut mutex));
        return (0 as i32);
    } // label: dsp_msg_failed
    mutex_unlock((((&raw mut (g_aw_dsp_msg_lock))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 448
unsafe extern "C" fn aw_read_msg_from_dsp_v_1_0_0_0(mut aw_dev: *mut aw_device, mut params_id: u32, mut data_ptr: *mut u8, mut len: u32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut sum_data: i32 = 0 as i32;
    let mut dsp_msg: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut write_hdr: aw_msg_hdr_v_1_0_0_0 = core::mem::zeroed::<aw_msg_hdr_v_1_0_0_0>();
    let mut read_hdr: *mut aw_msg_hdr_v_1_0_0_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_msg_hdr_v_1_0_0_0);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_kalloc_msg_error: {
        '__lbl_write_hdr_error: {
            '__lbl_read_msg_error: {
                ret = (0 as i32);
                sum_data = (0 as i32);
                dsp_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                read_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_msg_hdr_v_1_0_0_0);
                memset((((((&raw mut (write_hdr))) as *mut aw_msg_hdr_v_1_0_0_0)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                (write_hdr).version = (268435456 as i32);
                (write_hdr).r#type = (0 as i32);
                (write_hdr).params_id = ((params_id) as i32);
                (write_hdr).channel = (((*(aw_dev)).channel) as i32);
                (write_hdr).num = num;
                (write_hdr).data_size = (({ let __a: u32 = len; let __b: u32 = ((num) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                aw_dsp_get_check_sum((((4u64)) as i32), (((((&raw mut (write_hdr))) as *mut aw_msg_hdr_v_1_0_0_0)) as *mut core::ffi::c_void), (((40u64)) as i32), (((&raw mut (write_hdr).checksum)) as *mut i32));
                mutex_lock((((&raw mut (g_aw_dsp_msg_lock))) as *mut mutex));
                ret = aw_qcom_write_data_to_dsp((((268516663 as i32)) as u32), (((((&raw mut (write_hdr))) as *mut aw_msg_hdr_v_1_0_0_0)) as *mut core::ffi::c_void), (((40u64)) as i32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic]%s: write data to dsp failed\n\0".as_ptr()) as *const u8), ((b"aw_read_msg_from_dsp_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                    break '__lbl_write_hdr_error;
                }
                dsp_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((40u64)).wrapping_add(((len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((40u64)).wrapping_add(((len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
                if (!(!(dsp_msg).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_kalloc_msg_error;
                }
                ret = aw_qcom_read_data_from_dsp((((268516663 as i32)) as u32), ((((dsp_msg) as *mut u8)) as *mut core::ffi::c_void), (((((40u64)).wrapping_add(((len) as u64)))) as i32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic]%s: read data from dsp failed\n\0".as_ptr()) as *const u8), ((b"aw_read_msg_from_dsp_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                    break '__lbl_read_msg_error;
                }
                read_hdr = ((dsp_msg) as *mut aw_msg_hdr_v_1_0_0_0);
                if (((*(read_hdr)).r#type) != ((2 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic]%s: read_hdr type = %d not read data!\n\0".as_ptr()) as *const u8), ((b"aw_read_msg_from_dsp_v_1_0_0_0\0".as_ptr()) as *const u8), (*(read_hdr)).r#type) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_read_msg_error;
                }
                aw_dsp_get_check_sum((((4u64)) as i32), ((dsp_msg) as *mut core::ffi::c_void), (((((40u64)).wrapping_add(((len) as u64)))) as i32), (((&raw mut (sum_data))) as *mut i32));
                if ((sum_data) != ((*(read_hdr)).checksum)) {
                    { {
}
_printk(((b"\x013[Awinic]%s: aw_dsp_msg check sum error!\n\0".as_ptr()) as *const u8), ((b"aw_read_msg_from_dsp_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                    { {
}
_printk(((b"\x013[Awinic]%s: read_hdr->checksum=%d sum_data=%d\n\0".as_ptr()) as *const u8), ((b"aw_read_msg_from_dsp_v_1_0_0_0\0".as_ptr()) as *const u8), (*(read_hdr)).checksum, sum_data) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_read_msg_error;
                }
                memcpy(((data_ptr) as *mut core::ffi::c_void), (((((dsp_msg) as *mut u8)).wrapping_offset(((40u64)) as isize)) as *const core::ffi::c_void), ((len) as u64));
            } // label: read_msg_error
            kfree(((dsp_msg) as *const core::ffi::c_void));
            dsp_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        } // label: write_hdr_error
    } // label: kalloc_msg_error
    mutex_unlock((((&raw mut (g_aw_dsp_msg_lock))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_dsp_msg(mut aw_dev: *mut aw_device, mut msg_id: u32, mut data_ptr: *mut u8, mut size: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((*(aw_dev)).channel) < ((((4 as i32)) as u32))) {
        ret = aw_read_msg_from_dsp(aw_dev, msg_id, data_ptr, size);
    } else {
        ret = aw_read_msg_from_dsp_v_1_0_0_0(aw_dev, msg_id, data_ptr, size, (1 as i32));
    }
    return ret;
}

// source line 548
unsafe extern "C" fn aw_write_msg_to_dsp(mut aw_dev: *mut aw_device, mut msg_id: u32, mut data_ptr: *mut u8, mut data_size: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_num: i32 = ((22 as i32)).wrapping_neg();
    let mut dsp_msg: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut hdr: *mut aw_msg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_msg_hdr);
    ret = aw_dsp_get_msg_num((((*(aw_dev)).channel) as i32), (((&raw mut (msg_num))) as *mut i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get msg_num failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_write_msg_to_dsp\0".as_ptr()) as *const u8)) };
        return ret;
    }
    dsp_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((24u64)).wrapping_add(((data_size) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((24u64)).wrapping_add(((data_size) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
    if (!(!(dsp_msg).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    hdr = ((dsp_msg) as *mut aw_msg_hdr);
    (*(hdr)).r#type = (0 as i32);
    (*(hdr)).opcode_id = ((msg_id) as i32);
    (*(hdr)).version = (1 as i32);
    memcpy((((((dsp_msg) as *mut u8)).wrapping_offset(((24u64)) as isize)) as *mut core::ffi::c_void), ((data_ptr) as *const core::ffi::c_void), ((data_size) as u64));
    ret = aw_qcom_write_data_to_dsp((*((((&raw mut (afe_param_msg_id))) as *mut u32)).wrapping_offset((msg_num) as isize)), ((dsp_msg) as *mut core::ffi::c_void), (((((24u64)).wrapping_add(((data_size) as u64)))) as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: msg_id:0x%x, write data failed\n\0".as_ptr()) as *const u8), ((b"aw_write_msg_to_dsp\0".as_ptr()) as *const u8), msg_id) };
        kfree(((dsp_msg) as *const core::ffi::c_void));
        dsp_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        return ret;
    }
    kfree(((dsp_msg) as *const core::ffi::c_void));
    dsp_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    return ret;
}

// source line 594
unsafe extern "C" fn aw_write_msg_to_dsp_v_1_0_0_0(mut aw_dev: *mut aw_device, mut params_id: u32, mut data: *mut core::ffi::c_void, mut len: u32, mut num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dsp_msg: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut hdr: *mut aw_msg_hdr_v_1_0_0_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_msg_hdr_v_1_0_0_0);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_kalloc_error: {
        '__lbl_write_msg_error: {
            ret = (0 as i32);
            dsp_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_msg_hdr_v_1_0_0_0);
            mutex_lock((((&raw mut (g_aw_dsp_msg_lock))) as *mut mutex));
            dsp_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((40u64)).wrapping_add(((len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((40u64)).wrapping_add(((len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
            if (!(!(dsp_msg).is_null())) {
                { {
}
_printk(((b"\x013[Awinic]%s: kzalloc dsp_msg error\n\0".as_ptr()) as *const u8), ((b"aw_write_msg_to_dsp_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_kalloc_error;
            }
            hdr = ((dsp_msg) as *mut aw_msg_hdr_v_1_0_0_0);
            (*(hdr)).version = (268435456 as i32);
            (*(hdr)).r#type = (1 as i32);
            (*(hdr)).params_id = ((params_id) as i32);
            (*(hdr)).channel = (((*(aw_dev)).channel) as i32);
            (*(hdr)).num = num;
            (*(hdr)).data_size = (({ let __a: u32 = len; let __b: u32 = ((num) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
            memcpy((((((dsp_msg) as *mut u8)).wrapping_offset(((40u64)) as isize)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((len) as u64));
            aw_dsp_get_check_sum((((4u64)) as i32), ((dsp_msg) as *mut core::ffi::c_void), (((((40u64)).wrapping_add(((len) as u64)))) as i32), (((&raw mut (*(hdr)).checksum)) as *mut i32));
            ret = aw_qcom_write_data_to_dsp((((268516663 as i32)) as u32), ((dsp_msg) as *mut core::ffi::c_void), (((((40u64)).wrapping_add(((len) as u64)))) as i32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[Awinic]%s: write data failed\n\0".as_ptr()) as *const u8), ((b"aw_write_msg_to_dsp_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                break '__lbl_write_msg_error;
            }
        } // label: write_msg_error
        kfree(((dsp_msg) as *const core::ffi::c_void));
        dsp_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    } // label: kalloc_error
    mutex_unlock((((&raw mut (g_aw_dsp_msg_lock))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_write_dsp_msg(mut aw_dev: *mut aw_device, mut msg_id: u32, mut data_ptr: *mut u8, mut size: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((*(aw_dev)).channel) < ((((4 as i32)) as u32))) {
        ret = aw_write_msg_to_dsp(aw_dev, msg_id, data_ptr, size);
    } else {
        ret = aw_write_msg_to_dsp_v_1_0_0_0(aw_dev, msg_id, ((data_ptr) as *mut core::ffi::c_void), size, (1 as i32));
    }
    return ret;
}

// source line 658
unsafe extern "C" fn aw_read_data_from_dsp(mut param_id: u32, mut data: *mut core::ffi::c_void, mut size: i32) -> i32 {
    return aw_qcom_read_data_from_dsp(param_id, data, size);
}

// source line 667
unsafe extern "C" fn aw_write_data_to_dsp(mut param_id: u32, mut data: *mut core::ffi::c_void, mut size: i32) -> i32 {
    return aw_qcom_write_data_to_dsp(param_id, data, size);
}

// source line 677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_set_afe_module_en(mut r#type: i32, mut enable: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = aw_dsp_set_afe_rx_module_enable((((((&raw mut (enable))) as *mut i32)) as *mut core::ffi::c_void), (((4u64)) as i32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = aw_dsp_set_afe_tx_module_enable((((((&raw mut (enable))) as *mut i32)) as *mut core::ffi::c_void), (((4u64)) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic]%s: unsupported type %d\n\0".as_ptr()) as *const u8), ((b"aw882xx_dsp_set_afe_module_en\0".as_ptr()) as *const u8), r#type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_get_afe_module_en(mut r#type: i32, mut status: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = aw_dsp_get_afe_rx_module_enable(((status) as *mut core::ffi::c_void), (((4u64)) as i32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = aw_dsp_get_afe_tx_module_enable(((status) as *mut core::ffi::c_void), (((4u64)) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic]%s: unsupported type %d\n\0".as_ptr()) as *const u8), ((b"aw882xx_dsp_get_afe_module_en\0".as_ptr()) as *const u8), r#type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_te(mut aw_dev: *mut aw_device, mut te: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, (((7 as i32)) as u32), (((((&raw mut (data))) as *mut i32)) as *mut u8), (((32 as u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s:  read Te failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_te\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if (({ let __a: u32 = (*(aw_dev)).channel; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
        (*(te)) = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
    } else {
        (*(te)) = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((6 as i32)) as isize));
    }
    (0 as i32);
    return ret;
}

// source line 736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_st(mut aw_dev: *mut aw_device, mut r0: *mut i32, mut te: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, (((7 as i32)) as u32), (((((&raw mut (data))) as *mut i32)) as *mut u8), (((32 as u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read spk st failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_st\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if (({ let __a: u32 = (*(aw_dev)).channel; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
        (*(r0)) = (((((*((((&raw mut (data))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul((1000 as i32)))) >> (((12 as i32)) as u32));
        (*(te)) = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
    } else {
        (*(r0)) = (((((*((((&raw mut (data))) as *mut i32)).wrapping_offset(((4 as i32)) as isize))).wrapping_mul((1000 as i32)))) >> (((12 as i32)) as u32));
        (*(te)) = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((6 as i32)) as isize));
    }
    (0 as i32);
    return ret;
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_spin(mut spin_mode: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut spin: i32 = (0 as i32);
    ret = aw_read_data_from_dsp((((268516654 as i32)) as u32), (((((&raw mut (spin))) as *mut i32)) as *mut core::ffi::c_void), (((4u64)) as i32));
    if (ret) != 0 {
        (*(spin_mode)) = (0 as i32);
        { {
}
_printk(((b"\x013[Awinic]%s: read spin failed \n\0".as_ptr()) as *const u8), ((b"aw882xx_dsp_read_spin\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (*(spin_mode)) = spin;
    (0 as i32);
    return ret;
}

// source line 775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_write_spin(mut spin_mode: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut spin: i32 = spin_mode;
    if ((spin) >= ((4 as i32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: spin [%d] unsupported \n\0".as_ptr()) as *const u8), ((b"aw882xx_dsp_write_spin\0".as_ptr()) as *const u8), spin) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = aw_write_data_to_dsp((((268516654 as i32)) as u32), (((((&raw mut (spin))) as *mut i32)) as *mut core::ffi::c_void), (((4u64)) as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: write spin failed \n\0".as_ptr()) as *const u8), ((b"aw882xx_dsp_write_spin\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_r0(mut aw_dev: *mut aw_device, mut r0: *mut i32) -> i32 {
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    let mut ret: i32 = (0 as i32);
    let mut data: [i32; 6] = { let mut __init: [i32; 6] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516641 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516642 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_r0\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, msg_id, (((((&raw mut (data))) as *mut i32)) as *mut u8), (((24 as u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read real re failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_r0\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (*(r0)) = (((((*((((&raw mut (data))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul((1000 as i32)))) >> (((12 as i32)) as u32));
    (0 as i32);
    return ret;
}

// source line 827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_cali_data(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    let mut ret: i32 = (0 as i32);
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516641 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516642 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_cali_data\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, msg_id, data, data_len);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read cali dara failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_cali_data\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 857
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_get_dc_status(mut aw_dev: *mut aw_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data: [i32; 2] = { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, (((6 as i32)) as u32), (((((&raw mut (data))) as *mut i32)) as *mut u8), (((8 as u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read dc flag failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_get_dc_status\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if (({ let __a: u32 = (*(aw_dev)).channel; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
        ret = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    } else {
        ret = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
    }
    (0 as i32);
    return ret;
}

// source line 878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_f0_q(mut aw_dev: *mut aw_device, mut f0: *mut i32, mut q: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data: [i32; 4] = { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, (((3 as i32)) as u32), (((((&raw mut (data))) as *mut i32)) as *mut u8), (((16 as u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read f0 & q failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_f0_q\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if (({ let __a: u32 = (*(aw_dev)).channel; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
        (*(f0)) = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
        (*(q)) = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
    } else {
        (*(f0)) = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
        (*(q)) = (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((3 as i32)) as isize));
    }
    (0 as i32);
    return ret;
}

// source line 901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_f0(mut aw_dev: *mut aw_device, mut f0: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516639 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516640 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_f0\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, msg_id, ((f0) as *mut u8), (((4u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read f0 failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_f0\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_cali_en(mut aw_dev: *mut aw_device, mut cali_msg_data: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = aw882xx_dsp_write_dsp_msg(aw_dev, (((1 as i32)) as u32), (((((&raw mut (cali_msg_data))) as *mut i32)) as *mut u8), (((4u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write cali en failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_cali_en\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_hmute_en(mut aw_dev: *mut aw_device, mut is_hmute: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut hmute: i32 = ((is_hmute) as i32);
    ret = aw882xx_dsp_write_dsp_msg(aw_dev, (((2 as i32)) as u32), (((((&raw mut (hmute))) as *mut i32)) as *mut u8), (((4u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write hmue failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_hmute_en\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_cali_re(mut aw_dev: *mut aw_device, mut cali_re: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    let mut read_re: i32 = (0 as i32);
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516635 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516636 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_cali_re\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, msg_id, (((((&raw mut (read_re))) as *mut i32)) as *mut u8), (((4u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read cali re failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_cali_re\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (*(cali_re)) = ((((read_re).wrapping_mul((1000 as i32)))) >> (((12 as i32)) as u32));
    (0 as i32);
    return ret;
}

// source line 993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_write_cali_re(mut aw_dev: *mut aw_device, mut cali_re: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    let mut local_re: i32 = { let __a: i32 = ((cali_re) << (((12 as i32)) as u32)); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516635 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516636 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_cali_re\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_write_dsp_msg(aw_dev, msg_id, (((((&raw mut (local_re))) as *mut i32)) as *mut u8), (((4u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write cali re failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_cali_re\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_vol_offset(mut aw_dev: *mut aw_device, mut voltage_offset: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u8 = ((((1 as i32)).wrapping_neg()) as u8);
    msg_id = (((31 as i32)) as u8);
    ret = aw_read_msg_from_dsp_v_1_0_0_0(aw_dev, ((msg_id) as u32), ((voltage_offset) as *mut u8), (((4u64)) as u32), (1 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read voltage offset failed %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_vol_offset\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_write_vol_offset(mut aw_dev: *mut aw_device, mut voltage_offset: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u32 = (0 as u32);
    msg_id = (((31 as i32)) as u32);
    ret = aw_write_msg_to_dsp_v_1_0_0_0(aw_dev, msg_id, (((((((&raw mut (voltage_offset))) as *mut i32)) as *mut u8)) as *mut core::ffi::c_void), (((4u64)) as u32), (1 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write voltage offset failed %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_vol_offset\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1064
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_write_params(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    let mut msg_num: i32 = ((22 as i32)).wrapping_neg();
    ret = aw_dsp_get_msg_num((((*(aw_dev)).channel) as i32), (((&raw mut (msg_num))) as *mut i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get msg_num failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_params\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if ((msg_num) == ((0 as i32))) {
        msg_id = (((268516626 as i32)) as u32);
    } else {
        if ((msg_num) == ((1 as i32))) {
            msg_id = (((268516653 as i32)) as u32);
        } else {
            if ((msg_num) == ((2 as i32))) {
                msg_id = (((268516673 as i32)) as u32);
            } else {
                if ((msg_num) == ((3 as i32))) {
                    msg_id = (((268516661 as i32)) as u32);
                } else {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport msg num\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_params\0".as_ptr()) as *const u8)) };
                    return ret;
                }
            }
        }
    }
    ret = aw_write_data_to_dsp(msg_id, ((data) as *mut core::ffi::c_void), ((data_len) as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write params failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_params\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_vmax(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516631 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516632 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_vmax\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, msg_id, data, data_len);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read vmax failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_vmax\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_write_vmax(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516631 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516632 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_vmax\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_write_dsp_msg(aw_dev, msg_id, data, data_len);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write vmax failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_vmax\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_noise_en(mut aw_dev: *mut aw_device, mut is_noise: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut noise: i32 = ((is_noise) as i32);
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516637 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516638 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_noise_en\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_write_dsp_msg(aw_dev, msg_id, (((((&raw mut (noise))) as *mut i32)) as *mut u8), (((4u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write noise failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_noise_en\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_read_cali_cfg(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516633 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516634 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_cali_cfg\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, msg_id, data, data_len);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: read cali_cfg failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_read_cali_cfg\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_write_cali_cfg(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_id: u32 = ((((22 as i32)).wrapping_neg()) as u32);
    if (((((((((*(aw_dev)).channel) == ((0 as u32)))) || ((((*(aw_dev)).channel) == ((((2 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((4 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((6 as i32)) as u32))))) {
        msg_id = (((268516633 as i32)) as u32);
    } else {
        if (((((((((*(aw_dev)).channel) == ((((1 as i32)) as u32)))) || ((((*(aw_dev)).channel) == ((((3 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((5 as i32)) as u32)))))) || ((((*(aw_dev)).channel) == ((((7 as i32)) as u32))))) {
            msg_id = (((268516634 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport dev channel\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_cali_cfg\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = aw882xx_dsp_write_dsp_msg(aw_dev, msg_id, data, data_len);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write cali_cfg failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_write_cali_cfg\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_set_copp_module_en(mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = aw_adm_param_enable(g_rx_port_id, (268516610 as i32), (268516628 as i32), ((enable) as i32));
    if (ret) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    return ret;
}

// source line 1297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_set_mixer_en(mut aw_dev: *mut aw_device, mut mixer_en: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = aw882xx_dsp_write_dsp_msg(aw_dev, (((11 as i32)) as u32), (((((&raw mut (mixer_en))) as *mut u32)) as *mut u8), (((4u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write mixer_en failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dsp_set_mixer_en\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (0 as i32);
    return ret;
}

// source line 1311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_algo_ver(mut aw_dev: *mut aw_device, mut algo_ver_buf: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut algo_ver: u32 = (0 as u32);
    let mut algo_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ret = aw882xx_dsp_read_dsp_msg(aw_dev, (((8 as i32)) as u32), (((((&raw mut (algo_ver))) as *mut u32)) as *mut u8), (((4u64)) as u32));
    if ((((ret) < ((0 as i32)))) || (((algo_ver) == ((0 as u32))))) {
        ret = aw882xx_dsp_read_dsp_msg(aw_dev, (((18 as i32)) as u32), algo_ver_buf, (((80 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
    } else {
        algo_data = (((((&raw mut (algo_ver))) as *mut u32)) as *mut u8);
        snprintf(algo_ver_buf, (((80 as i32)) as u64), ((b"aw_algo_v%d.%d.%d.%d\0".as_ptr()) as *const u8), (((*(algo_data).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(algo_data).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(algo_data).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(algo_data).wrapping_offset(((0 as i32)) as isize))) as i32));
    }
    (0 as i32);
    return ret;
}

// source line 1335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_parse_topo_id_dt(mut aw_dev: *mut aw_device) {
    let mut ret: i32 = (0 as i32);
    ret = of_property_read_u32((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"aw-tx-topo-id\0".as_ptr()) as *const u8), (((((&raw mut (g_tx_topo_id))) as *mut i32)) as *mut u32));
    if ((ret) < ((0 as i32))) {
        g_tx_topo_id = (268500736 as i32);
        (0 as i32);
    }
    ret = of_property_read_u32((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"aw-rx-topo-id\0".as_ptr()) as *const u8), (((((&raw mut (g_rx_topo_id))) as *mut i32)) as *mut u32));
    if ((ret) < ((0 as i32))) {
        g_rx_topo_id = (268500737 as i32);
        (0 as i32);
    }
    (0 as i32);
}

// source line 1359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dsp_parse_port_id_dt(mut aw_dev: *mut aw_device) {
    let mut ret: i32 = (0 as i32);
    ret = of_property_read_u32((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"aw-tx-port-id\0".as_ptr()) as *const u8), (((((&raw mut (g_tx_port_id))) as *mut i32)) as *mut u32));
    if ((ret) < ((0 as i32))) {
        g_tx_port_id = (4103 as i32);
        (0 as i32);
    }
    ret = of_property_read_u32((((*((*(aw_dev)).dev)).of_node) as *const device_node), ((b"aw-rx-port-id\0".as_ptr()) as *const u8), (((((&raw mut (g_rx_port_id))) as *mut i32)) as *mut u32));
    if ((ret) < ((0 as i32))) {
        g_rx_port_id = (4102 as i32);
        (0 as i32);
    }
    aw_set_port_id(g_tx_port_id, g_rx_port_id);
    (0 as i32);
}

