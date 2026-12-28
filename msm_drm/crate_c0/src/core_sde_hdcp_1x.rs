// ===========================================================================
// LAYER 1: Module Core Logic — sde_hdcp_1x
// Source: qcom/opensource/display-drivers/msm/sde_hdcp_1x.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t2_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 232
unsafe extern "C" fn sde_hdcp_1x_count_one(mut array: *mut u8, mut len: u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((len) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((8 as i32)))) { break '__kf_loop_2; }
                    { let __old = count; let __nv = __old.wrapping_add((if ((((((((*(array).wrapping_offset((i) as isize))) as i32)) >> ((j) as u32))) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })); count = __nv; __nv };
                }
            }
        }
    }
    return count;
}

// source line 242
unsafe extern "C" fn sde_hdcp_1x_enable_hdcp_engine(mut input: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dp_ahb: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut dp_aux: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut dp_link: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut hdcp: *mut sde_hdcp_1x = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_1x);
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    '__lbl_end: {
        rc = (0 as i32);
        hdcp = ((input) as *mut sde_hdcp_1x);
        if (((((((!(!(hdcp).is_null()))) || ((!(!(((*(hdcp)).init_data).dp_ahb).is_null()))))) || ((!(!(((*(hdcp)).init_data).dp_aux).is_null()))))) || ((!(!(((*(hdcp)).init_data).dp_link).is_null())))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_enable_hdcp_engine\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((!((((*(hdcp)).hdcp_state) == ((0 as u32)))))) && ((!((((*(hdcp)).hdcp_state) == ((((3 as i32)) as u32))))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: %s: invalid state. returning\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_enable_hdcp_engine\0".as_ptr()) as *const u8), sde_hdcp_state_name((*(hdcp)).hdcp_state)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        dp_ahb = ((*(hdcp)).init_data).dp_ahb;
        dp_aux = ((*(hdcp)).init_data).dp_aux;
        dp_link = ((*(hdcp)).init_data).dp_link;
        reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
        dss_reg_w(dp_aux, (*(reg_set)).aksv_lsb, (*(hdcp)).aksv_lsb, (((1 as i32)) as u32));
        dss_reg_w(dp_aux, (*(reg_set)).aksv_msb, (*(hdcp)).aksv_msb, (((1 as i32)) as u32));
        dss_reg_w(dp_link, (*(reg_set)).entropy_ctrl0, (2986324223 as u32), (((1 as i32)) as u32));
        dss_reg_w(dp_link, (*(reg_set)).entropy_ctrl1, (4027448014 as u32), (((1 as i32)) as u32));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        dss_reg_w(dp_ahb, (*(reg_set)).ctrl, (((1 as i32)) as u32), (((1 as i32)) as u32));
        (*(hdcp)).hdcp_state = (((1 as i32)) as u32);
    } // label: end
    return rc;
    0 as i32
}

// source line 290
unsafe extern "C" fn sde_hdcp_1x_read(mut hdcp: *mut sde_hdcp_1x, mut sink: *mut sde_hdcp_sink_addr, mut buf: *mut u8, mut realign: bool) -> i32 {
    let mut max_size: i32 = (15 as i32);
    let mut rc: i32 = (0 as i32);
    let mut read_size: i32 = (0 as i32);
    let mut bytes_read: i32 = (0 as i32);
    if ((((*(hdcp)).init_data).client_id) == ((((1 as i32)) as u32))) {
        let mut size: i32 = (((*(sink)).len) as i32);
        let mut offset: i32 = (((*(sink)).addr) as i32);
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                read_size = { let mut __UNIQUE_ID_x__719: i32 = size;
let mut __UNIQUE_ID_y__720: i32 = max_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
                bytes_read = ((drm_dp_dpcd_read(((*(hdcp)).init_data).drm_aux, ((offset) as u32), ((buf) as *mut core::ffi::c_void), ((read_size) as u64))) as i32);
                if ((bytes_read) != (read_size)) {
                    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: fail: offset(0x%x), size(0x%x), rc(0x%x)\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_read\0".as_ptr()) as *const u8), offset, read_size, bytes_read) };
                    rc = ((5 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                { let __old = buf; let __nv = __old.wrapping_offset((read_size) as isize); buf = __nv; __nv };
                { let __old = size; let __nv = __old.wrapping_sub(read_size); size = __nv; __nv };
                if (!(realign)) {
                    { let __old = offset; let __nv = __old.wrapping_add(read_size); offset = __nv; __nv };
                }
            }
            if !(((size) > ((0 as i32)))) { break '__kf_loop_1; }
        }
    }
    return rc;
}

// source line 323
unsafe extern "C" fn sde_hdcp_1x_write(mut hdcp: *mut sde_hdcp_1x, mut sink: *mut sde_hdcp_sink_addr, mut buf: *mut u8) -> i32 {
    let mut max_size: i32 = (16 as i32);
    let mut rc: i32 = (0 as i32);
    let mut write_size: i32 = (0 as i32);
    let mut bytes_written: i32 = (0 as i32);
    if ((((*(hdcp)).init_data).client_id) == ((((1 as i32)) as u32))) {
        let mut size: i32 = (((*(sink)).len) as i32);
        let mut offset: i32 = (((*(sink)).addr) as i32);
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                write_size = { let mut __UNIQUE_ID_x__722: i32 = size;
let mut __UNIQUE_ID_y__723: i32 = max_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__722) < (__UNIQUE_ID_y__723)) { __UNIQUE_ID_x__722 } else { __UNIQUE_ID_y__723 }) };
                bytes_written = ((drm_dp_dpcd_write(((*(hdcp)).init_data).drm_aux, ((offset) as u32), ((buf) as *mut core::ffi::c_void), ((write_size) as u64))) as i32);
                if ((bytes_written) != (write_size)) {
                    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: fail: offset(0x%x), size(0x%x), rc(0x%x)\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_write\0".as_ptr()) as *const u8), offset, write_size, bytes_written) };
                    rc = ((5 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                { let __old = buf; let __nv = __old.wrapping_offset((write_size) as isize); buf = __nv; __nv };
                { let __old = offset; let __nv = __old.wrapping_add(write_size); offset = __nv; __nv };
                { let __old = size; let __nv = __old.wrapping_sub(write_size); size = __nv; __nv };
            }
            if !(((size) > ((0 as i32)))) { break '__kf_loop_1; }
        }
    }
    return rc;
}

// source line 354
unsafe extern "C" fn sde_hdcp_1x_enable_interrupts(mut hdcp: *mut sde_hdcp_1x) {
    let mut intr_reg: u32 = 0 as u32;
    let mut io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut isr: *mut sde_hdcp_int_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_int_set);
    io = ((*(hdcp)).init_data).dp_ahb;
    isr = (((&raw mut (*(hdcp)).int_set)) as *mut sde_hdcp_int_set);
    intr_reg = dss_reg_r(io, (*(isr)).int_reg, (((1 as i32)) as u32));
    { let __old = intr_reg; let __nv = (__old | ((((((((((((((((*(isr)).auth_success_ack) | ((*(isr)).auth_fail_ack))) | ((*(isr)).auth_fail_info_ack))) | ((*(isr)).tx_req_ack))) | ((*(isr)).encryption_ready_ack))) | ((*(isr)).encryption_not_ready_ack))) | ((*(isr)).tx_req_done_ack))) | ((((((((*(isr)).auth_success_mask) | ((*(isr)).auth_fail_mask))) | ((*(isr)).encryption_ready_mask))) | ((*(isr)).encryption_not_ready_mask)))))); intr_reg = __nv; __nv };
    dss_reg_w(io, (*(isr)).int_reg, intr_reg, (((1 as i32)) as u32));
}

// source line 370
unsafe extern "C" fn sde_hdcp_1x_read_bcaps(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    let mut hdcp_io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    '__lbl_error: {
        reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
        hdcp_io = ((*(hdcp)).init_data).hdcp_io;
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_read_bcaps\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        rc = sde_hdcp_1x_read(hdcp, (((&raw mut ((*(hdcp)).sink_addr).bcaps)) as *mut sde_hdcp_sink_addr), (((&raw mut (*(hdcp)).bcaps)) as *mut u8), ((0 as i32)) != 0);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading bcaps\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_read_bcaps\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        (0 as i32);
        ((*(hdcp)).current_tp).ds_type = (((if ((((((*(hdcp)).bcaps) as u32)) & ((*(reg_set)).repeater))) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
        (0 as i32);
        dss_reg_w(hdcp_io, (*(reg_set)).sec_data12, (((*(hdcp)).bcaps) as u32), (((1 as i32)) as u32));
    } // label: error
    return rc;
    0 as i32
}

// source line 402
unsafe extern "C" fn sde_hdcp_1x_wait_for_hw_ready(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut link0_status: u32 = 0 as u32;
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    let mut dp_ahb: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut dp_aux: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut __timeout_us: u64 = 0 as u64;
    let mut __sleep_us: u64 = 0 as u64;
    let mut __timeout: i64 = 0 as i64;
    let mut ___ret: i32 = 0 as i32;
    let mut __expired: bool = false;
    let mut __timeout_us__1: u64 = 0 as u64;
    let mut __sleep_us__2: u64 = 0 as u64;
    let mut __timeout__3: i64 = 0 as i64;
    let mut ___ret__4: i32 = 0 as i32;
    let mut __expired__5: bool = false;
    '__lbl_error: {
        reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
        dp_ahb = ((*(hdcp)).init_data).dp_ahb;
        dp_aux = ((*(hdcp)).init_data).dp_aux;
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_wait_for_hw_ready\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        rc = { let mut __timeout_us: u64 = (((2000000 as i32)) as u64);
let mut __sleep_us: u64 = (((20000 as i32)) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        link0_status = readl(((((((*(dp_ahb)).base) as *mut u8).wrapping_offset(((*(reg_set)).status) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((((((((link0_status) >> (((*(reg_set)).keys_offset) as u32))) & ((((7 as i32)) as u32)))) == ((((3 as i32)) as u32)))) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: key not ready\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_wait_for_hw_ready\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        dss_reg_w(dp_aux, (*(reg_set)).data4, (0 as u32), (((1 as i32)) as u32));
        rc = { let mut __timeout_us__1: u64 = (((2000000 as i32)) as u64);
let mut __sleep_us__2: u64 = (((20000 as i32)) as u64);
let mut __timeout__3: i64 = ktime_add_us(ktime_get(), __timeout_us__1);
let mut ___ret__4: i32 = 0 as i32;
{
    if ((__sleep_us__2) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_101: loop {
        let mut __expired__5: bool = (((__timeout_us__1) != 0) && (((ktime_compare(ktime_get(), __timeout__3)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        link0_status = readl(((((((*(dp_ahb)).base) as *mut u8).wrapping_offset(((*(reg_set)).status) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (((((((link0_status) as u64)) & ((768 as u64)))) != 0) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
            ___ret__4 = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired__5 {
            ___ret__4 = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__sleep_us__2) != 0 {
            usleep_range(((((__sleep_us__2) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us__2);
        }
        cpu_relax();
    }
}
___ret__4 };
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: An not ready\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_wait_for_hw_ready\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        msleep((((20 as i32)) as u32));
    } // label: error
    if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
    0 as i32
}

// source line 451
unsafe extern "C" fn sde_hdcp_1x_send_an_aksv_to_sink(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut an: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut aksv: [u8; 5] = core::mem::zeroed::<[u8; 5]>();
    '__lbl_error: {
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_send_an_aksv_to_sink\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        (*((((&raw mut (an))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*(hdcp)).an_0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (an))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(hdcp)).an_0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (an))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*(hdcp)).an_0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (an))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*(hdcp)).an_0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (an))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*(hdcp)).an_1) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (an))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*(hdcp)).an_1) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (an))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (((((((*(hdcp)).an_1) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (an))) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = (((((((*(hdcp)).an_1) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (0 as i32);
        rc = sde_hdcp_1x_write(hdcp, (((&raw mut ((*(hdcp)).sink_addr).an)) as *mut sde_hdcp_sink_addr), (((&raw mut (an))) as *mut u8));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error writing an to sink\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_send_an_aksv_to_sink\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*(hdcp)).aksv_0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(hdcp)).aksv_0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*(hdcp)).aksv_0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*(hdcp)).aksv_0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (aksv))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*(hdcp)).aksv_1) & ((((255 as i32)) as u32)))) as u8);
        (0 as i32);
        rc = sde_hdcp_1x_write(hdcp, (((&raw mut ((*(hdcp)).sink_addr).aksv)) as *mut sde_hdcp_sink_addr), (((&raw mut (aksv))) as *mut u8));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error writing aksv to sink\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_send_an_aksv_to_sink\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 498
unsafe extern "C" fn sde_hdcp_1x_read_an_aksv_from_hw(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut dp_ahb: *mut dss_io_data = ((*(hdcp)).init_data).dp_ahb;
    let mut dp_aux: *mut dss_io_data = ((*(hdcp)).init_data).dp_aux;
    let mut reg_set: *mut sde_hdcp_reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
    if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_read_an_aksv_from_hw\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(hdcp)).an_0 = dss_reg_r(dp_ahb, (*(reg_set)).data5, (((1 as i32)) as u32));
    if ((((*(hdcp)).init_data).client_id) == ((((1 as i32)) as u32))) {
        udelay((((1 as i32)) as u64));
        (*(hdcp)).an_0 = dss_reg_r(dp_ahb, (*(reg_set)).data5, (((1 as i32)) as u32));
    }
    (*(hdcp)).an_1 = dss_reg_r(dp_ahb, (*(reg_set)).data6, (((1 as i32)) as u32));
    if ((((*(hdcp)).init_data).client_id) == ((((1 as i32)) as u32))) {
        udelay((((1 as i32)) as u64));
        (*(hdcp)).an_1 = dss_reg_r(dp_ahb, (*(reg_set)).data6, (((1 as i32)) as u32));
    }
    (*(hdcp)).aksv_0 = dss_reg_r(dp_aux, (*(reg_set)).data3, (((1 as i32)) as u32));
    (*(hdcp)).aksv_1 = dss_reg_r(dp_aux, (*(reg_set)).data4, (((1 as i32)) as u32));
    return (0 as i32);
}

// source line 528
unsafe extern "C" fn sde_hdcp_1x_get_bksv_from_sink(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bksv: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link0_bksv_0: u32 = 0 as u32;
    let mut link0_bksv_1: u32 = 0 as u32;
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    let mut hdcp_io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    '__lbl_error: {
        bksv = (((&raw mut ((*(hdcp)).current_tp).bksv)) as *mut u8);
        reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
        hdcp_io = ((*(hdcp)).init_data).hdcp_io;
        rc = sde_hdcp_1x_read(hdcp, (((&raw mut ((*(hdcp)).sink_addr).bksv)) as *mut sde_hdcp_sink_addr), bksv, ((0 as i32)) != 0);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading bksv from sink\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_get_bksv_from_sink\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        (0 as i32);
        if ((sde_hdcp_1x_count_one(bksv, (((5 as i32)) as u8))) != ((20 as i32))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: %s: BKSV doesn't have 20 1's and 20 0's\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_get_bksv_from_sink\0".as_ptr()) as *const u8), sde_hdcp_state_name((*(hdcp)).hdcp_state)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        link0_bksv_0 = (((*(bksv).wrapping_offset(((3 as i32)) as isize))) as u32);
        link0_bksv_0 = ((((link0_bksv_0) << (((8 as i32)) as u32))) | ((((*(bksv).wrapping_offset(((2 as i32)) as isize))) as u32)));
        link0_bksv_0 = ((((link0_bksv_0) << (((8 as i32)) as u32))) | ((((*(bksv).wrapping_offset(((1 as i32)) as isize))) as u32)));
        link0_bksv_0 = ((((link0_bksv_0) << (((8 as i32)) as u32))) | ((((*(bksv).wrapping_offset(((0 as i32)) as isize))) as u32)));
        link0_bksv_1 = (((*(bksv).wrapping_offset(((4 as i32)) as isize))) as u32);
        dss_reg_w(hdcp_io, (*(reg_set)).sec_data0, link0_bksv_0, (((1 as i32)) as u32));
        dss_reg_w(hdcp_io, (*(reg_set)).sec_data1, link0_bksv_1, (((1 as i32)) as u32));
    } // label: error
    return rc;
    0 as i32
}

// source line 565
unsafe extern "C" fn sde_hdcp_1x_enable_sink_irq_hpd(mut hdcp: *mut sde_hdcp_1x) {
    let mut required_major: u8 = (((1 as i32)) as u8);
    let mut required_minor: u8 = (((2 as i32)) as u8);
    let mut sink_major: u8 = (0 as u8);
    let mut sink_minor: u8 = (0 as u8);
    let mut enable_hpd_irq: u8 = (((1 as i32)) as u8);
    let mut rc: i32 = 0 as i32;
    let mut revision: u8 = (*(((*(hdcp)).init_data).revision));
    sink_major = ((((((((revision) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))) as u8);
    sink_minor = ((((((revision) as i32)) & ((15 as i32)))) as u8);
    (0 as i32);
    if ((((((((sink_minor) as i32)) < (((required_minor) as i32)))) || (((((sink_major) as i32)) < (((required_major) as i32)))))) || (((((*(hdcp)).current_tp).ds_type) != ((((2 as i32)) as u32))))) {
        (0 as i32);
        return;
    }
    rc = sde_hdcp_1x_write(hdcp, (((&raw mut ((*(hdcp)).sink_addr).ainfo)) as *mut sde_hdcp_sink_addr), (((&raw mut (enable_hpd_irq))) as *mut u8));
    if (rc) != 0 {
        (0 as i32);
    }
}

// source line 588
unsafe extern "C" fn sde_hdcp_1x_verify_r0(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut r0_retry: i32 = 0 as i32;
    let mut buf: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut link0_status: u32 = 0 as u32;
    let mut timeout_count: u32 = 0 as u32;
    let mut r0_read_delay_us: u32 = 0 as u32;
    let mut r0_read_timeout_us: u32 = 0 as u32;
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    let mut io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut __timeout_us: u64 = 0 as u64;
    let mut __sleep_us: u64 = 0 as u64;
    let mut __timeout: i64 = 0 as i64;
    let mut ___ret: i32 = 0 as i32;
    let mut __expired: bool = false;
    let mut __timeout_us__1: u64 = 0 as u64;
    let mut __sleep_us__2: u64 = 0 as u64;
    let mut __timeout__3: i64 = 0 as i64;
    let mut ___ret__4: i32 = 0 as i32;
    let mut __expired__5: bool = false;
    '__lbl_error: {
        r0_retry = (3 as i32);
        r0_read_delay_us = (((1 as i32)) as u32);
        r0_read_timeout_us = ((r0_read_delay_us).wrapping_mul((((10 as i32)) as u32)));
        reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
        io = ((*(hdcp)).init_data).dp_ahb;
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_verify_r0\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        rc = { let mut __timeout_us: u64 = (((2000000 as i32)) as u64);
let mut __sleep_us: u64 = (((20000 as i32)) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        link0_status = readl(((((((*(io)).base) as *mut u8).wrapping_offset(((*(reg_set)).status) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (((((((link0_status) as u64)) & ((((1 as u64)) << (((*(reg_set)).r0_offset) as u32))))) != 0) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: R0 not ready\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_verify_r0\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if ((((*(hdcp)).init_data).client_id) == ((0 as u32))) {
            msleep((((100 as i32)) as u32));
        } else {
            if (!((*(hdcp)).sink_r0_ready)) {
                reinit_completion((((&raw mut (*(hdcp)).sink_r0_available)) as *mut completion));
                timeout_count = ((wait_for_completion_timeout((((&raw mut (*(hdcp)).sink_r0_available)) as *mut completion), (((150 as i32)) as u64))) as u32);
                if (*(hdcp)).reauth {
                    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: sink R0 not ready\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_verify_r0\0".as_ptr()) as *const u8)) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
            }
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                rc = sde_hdcp_1x_read(hdcp, (((&raw mut ((*(hdcp)).sink_addr).r0)) as *mut sde_hdcp_sink_addr), (((&raw mut (buf))) as *mut u8), ((0 as i32)) != 0);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading R0' from sink\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_verify_r0\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
                (0 as i32);
                dss_reg_w(io, (*(reg_set)).data2_0, (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32))), (((1 as i32)) as u32));
                rc = { let mut __timeout_us__1: u64 = ((r0_read_timeout_us) as u64);
let mut __sleep_us__2: u64 = ((r0_read_delay_us) as u64);
let mut __timeout__3: i64 = ktime_add_us(ktime_get(), __timeout_us__1);
let mut ___ret__4: i32 = 0 as i32;
{
    if ((__sleep_us__2) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_102: loop {
        let mut __expired__5: bool = (((__timeout_us__1) != 0) && (((ktime_compare(ktime_get(), __timeout__3)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        link0_status = readl(((((((*(io)).base) as *mut u8).wrapping_offset(((*(reg_set)).status) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (((((((link0_status) as u64)) & ((4096 as u64)))) != 0) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
            ___ret__4 = (0 as i32);
            break '__kf_loop_102;
        }
        if __expired__5 {
            ___ret__4 = ((110 as i32)).wrapping_neg();
            break '__kf_loop_102;
        }
        if (__sleep_us__2) != 0 {
            usleep_range(((((__sleep_us__2) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us__2);
        }
        cpu_relax();
    }
}
___ret__4 };
            }
            if !((((rc) != 0) && (({ let __old = r0_retry; let __nv = (__old).wrapping_sub(1); r0_retry = __nv; __nv }) != 0))) { break '__kf_loop_1; }
        }
    } // label: error
    if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
    0 as i32
}

// source line 659
unsafe extern "C" fn sde_hdcp_1x_authentication_part1(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_authentication_part1\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_hdcp_1x_enable_interrupts(hdcp);
        rc = sde_hdcp_1x_read_bcaps(hdcp);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = sde_hdcp_1x_wait_for_hw_ready(hdcp);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = sde_hdcp_1x_read_an_aksv_from_hw(hdcp);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = sde_hdcp_1x_get_bksv_from_sink(hdcp);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = sde_hdcp_1x_send_an_aksv_to_sink(hdcp);
        if (rc) != 0 {
            break '__lbl_error;
        }
        sde_hdcp_1x_enable_sink_irq_hpd(hdcp);
        rc = sde_hdcp_1x_verify_r0(hdcp);
        if (rc) != 0 {
            break '__lbl_error;
        }
        { {
}
_printk(((b"\x016[sde-hdcp1x] %s: SUCCESSFUL\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_authentication_part1\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    } // label: error
    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: %s: FAILED\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_authentication_part1\0".as_ptr()) as *const u8), sde_hdcp_state_name((*(hdcp)).hdcp_state)) };
    return rc;
    0 as i32
}

// source line 705
unsafe extern "C" fn sde_hdcp_1x_transfer_v_h(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    let mut reg_data: [sde_hdcp_1x_reg_data; 5] = core::mem::zeroed::<[sde_hdcp_1x_reg_data; 5]>();
    let mut sink: sde_hdcp_sink_addr = core::mem::zeroed::<sde_hdcp_sink_addr>();
    let mut size: u32 = 0 as u32;
    let mut buf: [u8; 255] = core::mem::zeroed::<[u8; 255]>();
    let mut i: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut rd: *mut sde_hdcp_1x_reg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_1x_reg_data);
    let mut rd__1: *mut sde_hdcp_1x_reg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_1x_reg_data);
    let mut reg_data__2: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        io = ((*(hdcp)).init_data).hdcp_io;
        reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
        reg_data = { let mut __init: [sde_hdcp_1x_reg_data; 5] = core::mem::zeroed();
__init[0].reg_id = (*(reg_set)).sec_data7;
__init[0].sink = (((&raw mut ((*(hdcp)).sink_addr).v_h0)) as *mut sde_hdcp_sink_addr);
__init[1].reg_id = (*(reg_set)).sec_data8;
__init[1].sink = (((&raw mut ((*(hdcp)).sink_addr).v_h1)) as *mut sde_hdcp_sink_addr);
__init[2].reg_id = (*(reg_set)).sec_data9;
__init[2].sink = (((&raw mut ((*(hdcp)).sink_addr).v_h2)) as *mut sde_hdcp_sink_addr);
__init[3].reg_id = (*(reg_set)).sec_data10;
__init[3].sink = (((&raw mut ((*(hdcp)).sink_addr).v_h3)) as *mut sde_hdcp_sink_addr);
__init[4].reg_id = (*(reg_set)).sec_data11;
__init[4].sink = (((&raw mut ((*(hdcp)).sink_addr).v_h4)) as *mut sde_hdcp_sink_addr);
__init };
        sink = { let mut __init: sde_hdcp_sink_addr = core::mem::zeroed();
__init.name = ((b"V\0".as_ptr()) as *mut u8);
__init.addr = (*((*((((&raw mut (reg_data))) as *mut sde_hdcp_1x_reg_data))).sink)).addr;
__init };
        size = (((5 as u64)) as u32);
        buf = { let mut __init: [u8; 255] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        i = (0 as u32);
        len = (0 as u32);
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_transfer_v_h\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (size))) { break '__kf_loop_1; }
                rd = ((((&raw mut (reg_data))) as *mut sde_hdcp_1x_reg_data)).wrapping_offset((i) as isize);
                { let __old = len; let __nv = __old.wrapping_add((*((*(rd)).sink)).len); len = __nv; __nv };
            }
        }
        (sink).len = len;
        rc = sde_hdcp_1x_read(hdcp, (((&raw mut (sink))) as *mut sde_hdcp_sink_addr), (((&raw mut (buf))) as *mut u8), ((0 as i32)) != 0);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading %s\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_transfer_v_h\0".as_ptr()) as *const u8), (sink).name) };
            break '__lbl_end;
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (size))) { break '__kf_loop_2; }
                rd__1 = ((((&raw mut (reg_data))) as *mut sde_hdcp_1x_reg_data)).wrapping_offset((i) as isize);
                memcpy((((((&raw mut (reg_data__2))) as *mut u32)) as *mut core::ffi::c_void), ((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((4u64)).wrapping_mul(((i) as u64)))) as isize)) as *const core::ffi::c_void), (4u64));
                dss_reg_w(io, (*(rd__1)).reg_id, reg_data__2, (((1 as i32)) as u32));
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 752
unsafe extern "C" fn sde_hdcp_1x_validate_downstream(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut buf: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut device_count: u8 = 0 as u8;
    let mut depth: u8 = 0 as u8;
    let mut max_cascade_exceeded: u8 = 0 as u8;
    let mut max_devs_exceeded: u8 = 0 as u8;
    let mut bstatus: u16 = 0 as u16;
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    '__lbl_end: {
        buf = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init };
        reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_validate_downstream\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        rc = sde_hdcp_1x_read(hdcp, (((&raw mut ((*(hdcp)).sink_addr).bstatus)) as *mut sde_hdcp_sink_addr), (((&raw mut (buf))) as *mut u8), ((0 as i32)) != 0);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading bstatus\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_validate_downstream\0".as_ptr()) as *const u8)) };
            break '__lbl_end;
        }
        bstatus = (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u16);
        bstatus = ((((((((bstatus) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))) as u16);
        device_count = ((((((bstatus) as i32)) & ((127 as i32)))) as u8);
        (0 as i32);
        depth = ((((((((bstatus) as i32)) >> (((8 as i32)) as u32))) & ((7 as i32)))) as u8);
        (0 as i32);
        max_devs_exceeded = ((((((((bstatus) as u64)) & ((128 as u64)))) >> (((7 as i32)) as u32))) as u8);
        if ((((max_devs_exceeded) as i32)) == ((1 as i32))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: no. of devs connected exceed max allowed\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_validate_downstream\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        max_cascade_exceeded = ((((((((bstatus) as u64)) & ((2048 as u64)))) >> (((11 as i32)) as u32))) as u8);
        if ((((max_cascade_exceeded) as i32)) == ((1 as i32))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: no. of cascade connections exceed max allowed\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_validate_downstream\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ((*(hdcp)).current_tp).dev_count = device_count;
        ((*(hdcp)).current_tp).max_cascade_exceeded = ((max_cascade_exceeded) as u32);
        ((*(hdcp)).current_tp).max_dev_exceeded = ((max_devs_exceeded) as u32);
        ((*(hdcp)).current_tp).depth = depth;
        dss_reg_w(((*(hdcp)).init_data).hdcp_io, (*(reg_set)).sec_data12, (((((((*(hdcp)).bcaps) as i32)) | (((((bstatus) as i32)) << (((8 as i32)) as u32))))) as u32), (((1 as i32)) as u32));
    } // label: end
    return rc;
    0 as i32
}

// source line 820
unsafe extern "C" fn sde_hdcp_1x_read_ksv_fifo(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut ksv_read_retry: u32 = (((20 as i32)) as u32);
    let mut ksv_bytes: u32 = 0 as u32;
    let mut rc: u32 = (0 as u32);
    let mut ksv_fifo: *mut u8 = (((&raw mut ((*(hdcp)).current_tp).ksv_list)) as *mut u8);
    if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_read_ksv_fifo\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    memset(((ksv_fifo) as *mut core::ffi::c_void), (0 as i32), (635u64));
    ksv_bytes = (((((5 as i32)).wrapping_mul(((((*(hdcp)).current_tp).dev_count) as i32)))) as u32);
    (((*(hdcp)).sink_addr).ksv_fifo).len = ksv_bytes;
    '__kf_loop_1: while (((ksv_bytes) != 0) && (({ let __old = ksv_read_retry; let __nv = (__old).wrapping_sub(1); ksv_read_retry = __nv; __nv }) != 0)) {
        rc = ((sde_hdcp_1x_read(hdcp, (((&raw mut ((*(hdcp)).sink_addr).ksv_fifo)) as *mut sde_hdcp_sink_addr), ksv_fifo, ((1 as i32)) != 0)) as u32);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: could not read ksv fifo (%d)\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_read_ksv_fifo\0".as_ptr()) as *const u8), ksv_read_retry) };
        } else {
            break '__kf_loop_1;
        }
    }
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading ksv_fifo\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_read_ksv_fifo\0".as_ptr()) as *const u8)) };
    }
    return ((rc) as i32);
}

// source line 852
unsafe extern "C" fn sde_hdcp_1x_write_ksv_fifo(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ksv_fifo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ksv_bytes: u32 = 0 as u32;
    let mut io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut sec_io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    let mut sha_status: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut __timeout_us: u64 = 0 as u64;
    let mut __sleep_us: u64 = 0 as u64;
    let mut __timeout: i64 = 0 as i64;
    let mut ___ret: i32 = 0 as i32;
    let mut __expired: bool = false;
    let mut __timeout_us__1: u64 = 0 as u64;
    let mut __sleep_us__2: u64 = 0 as u64;
    let mut __timeout__3: i64 = 0 as i64;
    let mut ___ret__4: i32 = 0 as i32;
    let mut __expired__5: bool = false;
    let mut __timeout_us__6: u64 = 0 as u64;
    let mut __sleep_us__7: u64 = 0 as u64;
    let mut __timeout__8: i64 = 0 as i64;
    let mut ___ret__9: i32 = 0 as i32;
    let mut __expired__10: bool = false;
    '__lbl_error: {
        rc = (0 as i32);
        ksv_fifo = (((&raw mut ((*(hdcp)).current_tp).ksv_list)) as *mut u8);
        ksv_bytes = (((*(hdcp)).sink_addr).ksv_fifo).len;
        io = ((*(hdcp)).init_data).dp_ahb;
        sec_io = ((*(hdcp)).init_data).hdcp_io;
        reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
        sha_status = (0 as u32);
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_write_ksv_fifo\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        dss_reg_w(sec_io, (*(reg_set)).sec_sha_ctrl, (((1 as i32)) as u32), (((1 as i32)) as u32));
        dss_reg_w(sec_io, (*(reg_set)).sec_sha_ctrl, (0 as u32), (((1 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((ksv_bytes).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
                dss_reg_w(sec_io, (*(reg_set)).sec_sha_data, (((((((*(ksv_fifo).wrapping_offset((i) as isize))) as i32)) << (((16 as i32)) as u32))) as u32), (0 as u32));
                if (((i) != 0) && ((!(({ let __a: i32 = ((i).wrapping_add((1 as i32))); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
                    rc = { let mut __timeout_us: u64 = (((2000000 as i32)) as u64);
let mut __sleep_us: u64 = (((20000 as i32)) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_102: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        sha_status = readl(((((((*(io)).base) as *mut u8).wrapping_offset(((*(reg_set)).sha_status) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (((((((sha_status) as u64)) & ((1 as u64)))) != 0) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
            ___ret = (0 as i32);
            break '__kf_loop_102;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_102;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: block not done\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_write_ksv_fifo\0".as_ptr()) as *const u8)) };
                        break '__lbl_error;
                    }
                }
            }
        }
        dss_reg_w(sec_io, (*(reg_set)).sec_sha_data, (((((((((*(ksv_fifo).wrapping_offset((((ksv_bytes).wrapping_sub((((1 as i32)) as u32)))) as isize))) as i32)) << (((16 as i32)) as u32))) | ((1 as i32)))) as u32), (0 as u32));
        rc = { let mut __timeout_us__1: u64 = (((2000000 as i32)) as u64);
let mut __sleep_us__2: u64 = (((20000 as i32)) as u64);
let mut __timeout__3: i64 = ktime_add_us(ktime_get(), __timeout_us__1);
let mut ___ret__4: i32 = 0 as i32;
{
    if ((__sleep_us__2) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_102: loop {
        let mut __expired__5: bool = (((__timeout_us__1) != 0) && (((ktime_compare(ktime_get(), __timeout__3)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        sha_status = readl(((((((*(io)).base) as *mut u8).wrapping_offset(((*(reg_set)).sha_status) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (((((((sha_status) as u64)) & ((16 as u64)))) != 0) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
            ___ret__4 = (0 as i32);
            break '__kf_loop_102;
        }
        if __expired__5 {
            ___ret__4 = ((110 as i32)).wrapping_neg();
            break '__kf_loop_102;
        }
        if (__sleep_us__2) != 0 {
            usleep_range(((((__sleep_us__2) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us__2);
        }
        cpu_relax();
    }
}
___ret__4 };
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: V computation not done\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_write_ksv_fifo\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        rc = { let mut __timeout_us__6: u64 = (((2000000 as i32)) as u64);
let mut __sleep_us__7: u64 = (((20000 as i32)) as u64);
let mut __timeout__8: i64 = ktime_add_us(ktime_get(), __timeout_us__6);
let mut ___ret__9: i32 = 0 as i32;
{
    if ((__sleep_us__7) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_102: loop {
        let mut __expired__10: bool = (((__timeout_us__6) != 0) && (((ktime_compare(ktime_get(), __timeout__8)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        status = readl(((((((*(io)).base) as *mut u8).wrapping_offset(((*(reg_set)).status) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if (((((((status) as u64)) & ((((1 as u64)) << (((*(reg_set)).v_offset) as u32))))) != 0) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
            ___ret__9 = (0 as i32);
            break '__kf_loop_102;
        }
        if __expired__10 {
            ___ret__9 = ((110 as i32)).wrapping_neg();
            break '__kf_loop_102;
        }
        if (__sleep_us__7) != 0 {
            usleep_range(((((__sleep_us__7) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us__7);
        }
        cpu_relax();
    }
}
___ret__9 };
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: V mismatch\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_write_ksv_fifo\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
        }
    } // label: error
    if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
    0 as i32
}

// source line 921
unsafe extern "C" fn sde_hdcp_1x_wait_for_ksv_ready(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut timeout: i32 = 0 as i32;
    let mut cp_buf: u8 = 0 as u8;
    let mut sink: *mut sde_hdcp_sink_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_sink_addr);
    let mut __x: i32 = 0 as i32;
    '__lbl_error: {
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_wait_for_ksv_ready\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        rc = sde_hdcp_1x_read(hdcp, (((&raw mut ((*(hdcp)).sink_addr).bcaps)) as *mut sde_hdcp_sink_addr), (((&raw mut (*(hdcp)).bcaps)) as *mut u8), ((0 as i32)) != 0);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading bcaps\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_wait_for_ksv_ready\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if ((((*(hdcp)).init_data).client_id) == ((0 as u32))) {
            timeout = (50 as i32);
            '__kf_loop_1: while (((!(((((((*(hdcp)).bcaps) as u64)) & ((32 as u64)))) != 0))) && (({ let __old = timeout; let __nv = (__old).wrapping_sub(1); timeout = __nv; __nv }) != 0)) {
                rc = sde_hdcp_1x_read(hdcp, (((&raw mut ((*(hdcp)).sink_addr).bcaps)) as *mut sde_hdcp_sink_addr), (((&raw mut (*(hdcp)).bcaps)) as *mut u8), ((0 as i32)) != 0);
                if (((rc) != 0) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
                    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading bcaps\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_wait_for_ksv_ready\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
                msleep((((100 as i32)) as u32));
            }
        } else {
            cp_buf = (0 as u8);
            sink = (((&raw mut ((*(hdcp)).sink_addr).cp_irq_status)) as *mut sde_hdcp_sink_addr);
            timeout = ((jiffies_to_msecs(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))) as i32);
            '__kf_loop_2: while ((1 as i32)) != 0 {
                rc = sde_hdcp_1x_read(hdcp, sink, (((&raw mut (cp_buf))) as *mut u8), ((0 as i32)) != 0);
                if (rc) != 0 {
                    break '__lbl_error;
                }
                if (((((cp_buf) as u64)) & ((1 as u64)))) != 0 {
                    break '__kf_loop_2;
                }
                if (({ let mut __x: i32 = ((((((timeout) as u32)).wrapping_sub(jiffies_to_msecs(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) > ((5000 as i32))) {
                    timeout = (0 as i32);
                    break '__kf_loop_2;
                }
                if ((((((((*(hdcp)).ksv_ready) as i32)) != 0) || (((((*(hdcp)).reauth) as i32)) != 0))) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
                    break '__kf_loop_2;
                }
                msleep((((20 as i32)) as u32));
            }
        }
        if (((((!((timeout) != 0))) || (((((*(hdcp)).reauth) as i32)) != 0))) || ((!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: DS KSV not ready\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_wait_for_ksv_ready\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
        } else {
            (*(hdcp)).ksv_ready = ((1 as i32)) != 0;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 996
unsafe extern "C" fn sde_hdcp_1x_authentication_ops_notify(mut hdcp: *mut sde_hdcp_1x, mut state: u32) {
    let mut topology: *mut hdcp1_topology = (*(hdcp)).tz_ops;
    if ((state) == ((((2 as i32)) as u32))) {
        (*(topology)).depth = ((((*(hdcp)).current_tp).depth) as u32);
        (*(topology)).device_count = ((((*(hdcp)).current_tp).dev_count) as u32);
        (*(topology)).max_devices_exceeded = ((*(hdcp)).current_tp).max_dev_exceeded;
        (*(topology)).max_cascade_exceeded = ((*(hdcp)).current_tp).max_cascade_exceeded;
        (*(topology)).hdcp2LegacyDeviceDownstream = (0 as u32);
        (*(topology)).hdcp1DeviceDownstream = (0 as u32);
        hdcp1_ops_notify((*(hdcp)).hdcp1_handle, ((topology) as *mut core::ffi::c_void), ((1 as i32)) != 0);
    } else {
        (*(topology)).depth = (0 as u32);
        (*(topology)).device_count = (0 as u32);
        (*(topology)).max_devices_exceeded = (0 as u32);
        (*(topology)).max_cascade_exceeded = (0 as u32);
        (*(topology)).hdcp2LegacyDeviceDownstream = (0 as u32);
        (*(topology)).hdcp1DeviceDownstream = (0 as u32);
        hdcp1_ops_notify((*(hdcp)).hdcp1_handle, ((topology) as *mut core::ffi::c_void), ((0 as i32)) != 0);
    }
    (0 as i32);
}

// source line 1022
unsafe extern "C" fn sde_hdcp_1x_authentication_part2(mut hdcp: *mut sde_hdcp_1x) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut v_retry: i32 = 0 as i32;
    '__lbl_error: {
        v_retry = (3 as i32);
        rc = sde_hdcp_1x_validate_downstream(hdcp);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = sde_hdcp_1x_read_ksv_fifo(hdcp);
        if (rc) != 0 {
            break '__lbl_error;
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                rc = sde_hdcp_1x_transfer_v_h(hdcp);
                if (rc) != 0 {
                    break '__lbl_error;
                }
                if (!((((*(hdcp)).current_tp).dev_count) != 0)) {
                    break '__lbl_error;
                }
                rc = sde_hdcp_1x_write_ksv_fifo(hdcp);
            }
            if !(((({ let __old = v_retry; let __nv = (__old).wrapping_sub(1); v_retry = __nv; __nv }) != 0) && ((rc) != 0))) { break '__kf_loop_1; }
        }
    } // label: error
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: %s: FAILED\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_authentication_part2\0".as_ptr()) as *const u8), sde_hdcp_state_name((*(hdcp)).hdcp_state)) };
    } else {
        (*(hdcp)).hdcp_state = (((2 as i32)) as u32);
        { {
}
_printk(((b"\x016[sde-hdcp1x] %s: SUCCESSFUL\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_authentication_part2\0".as_ptr()) as *const u8)) };
    }
    return rc;
    0 as i32
}

// source line 1058
unsafe extern "C" fn sde_hdcp_1x_update_auth_status(mut hdcp: *mut sde_hdcp_1x) {
    if ((((1 as i32)) != 0) && ((((*(hdcp)).hdcp_state) == ((((2 as i32)) as u32))))) {
        msm_hdcp_cache_repeater_topology(((*(hdcp)).init_data).msm_hdcp_dev, (((&raw mut (*(hdcp)).current_tp)) as *mut HDCP_V2V1_MSG_TOPOLOGY));
        msm_hdcp_notify_topology(((*(hdcp)).init_data).msm_hdcp_dev);
    }
    sde_hdcp_1x_authentication_ops_notify(hdcp, (*(hdcp)).hdcp_state);
    if (((((*(hdcp)).init_data).notify_status).is_some()) && ((!((((*(hdcp)).hdcp_state) == ((0 as u32))))))) {
        ((((*(hdcp)).init_data).notify_status).unwrap_unchecked())(((*(hdcp)).init_data).cb_data, (*(hdcp)).hdcp_state);
    }
}

// source line 1077
unsafe extern "C" fn sde_hdcp_1x_auth_work(mut work: *mut work_struct) {
    let mut rc: i32 = 0 as i32;
    let mut dw: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut hdcp: *mut sde_hdcp_1x = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_1x);
    let mut io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    '__lbl_end: {
        rc = (0 as i32);
        dw = to_delayed_work(work);
        hdcp = { {
}
(((((((dw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((704 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_hdcp_1x) };
        if (!(!(hdcp).is_null())) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_auth_work\0".as_ptr()) as *const u8)) };
            return;
        }
        if (!((((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_auth_work\0".as_ptr()) as *const u8)) };
            return;
        }
        if (atomic_read((((((&raw mut (*(hdcp)).abort)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(hdcp)).sink_r0_ready = ((0 as i32)) != 0;
        (*(hdcp)).reauth = ((0 as i32)) != 0;
        (*(hdcp)).ksv_ready = ((0 as i32)) != 0;
        io = ((*(hdcp)).init_data).core_io;
        if ((((*(hdcp)).init_data).client_id) == ((((1 as i32)) as u32))) {
            io = ((*(hdcp)).init_data).dp_aux;
            dss_reg_w(io, (((24 as i32)) as u32), (((65555 as i32)) as u32), (((1 as i32)) as u32));
        }
        if ((((((*(hdcp)).init_data).client_id) == ((0 as u32)))) || (((((*(hdcp)).force_encryption) as i32)) != 0)) {
            hdcp1_set_enc((*(hdcp)).hdcp1_handle, ((1 as i32)) != 0);
        }
        rc = sde_hdcp_1x_authentication_part1(hdcp);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if ((((*(hdcp)).current_tp).ds_type) == ((((2 as i32)) as u32))) {
            rc = sde_hdcp_1x_wait_for_ksv_ready(hdcp);
            if (rc) != 0 {
                break '__lbl_end;
            }
        } else {
            (*(hdcp)).hdcp_state = (((2 as i32)) as u32);
            break '__lbl_end;
        }
        (*(hdcp)).ksv_ready = ((0 as i32)) != 0;
        rc = sde_hdcp_1x_authentication_part2(hdcp);
        if (rc) != 0 {
            break '__lbl_end;
        }
    } // label: end
    if (((rc) != 0) && ((!((((*(hdcp)).hdcp_state) == ((0 as u32))))))) {
        (*(hdcp)).hdcp_state = (((3 as i32)) as u32);
    }
    sde_hdcp_1x_update_auth_status(hdcp);
}

// source line 1150
unsafe extern "C" fn sde_hdcp_1x_authenticate(mut input: *mut core::ffi::c_void) -> i32 {
    let mut hdcp: *mut sde_hdcp_1x = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_1x);
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        hdcp = ((input) as *mut sde_hdcp_1x);
        rc = (0 as i32);
        if (!(!(hdcp).is_null())) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_authenticate\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        flush_delayed_work((((&raw mut (*(hdcp)).hdcp_auth_work)) as *mut delayed_work));
        if (!((((*(hdcp)).hdcp_state) == ((0 as u32))))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_authenticate\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = hdcp1_start((*(hdcp)).hdcp1_handle, (((&raw mut (*(hdcp)).aksv_msb)) as *mut u32), (((&raw mut (*(hdcp)).aksv_lsb)) as *mut u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: hdcp1_start failed (%d)\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_authenticate\0".as_ptr()) as *const u8), rc) };
            break '__lbl_error;
        }
        if (!((sde_hdcp_1x_enable_hdcp_engine(input)) != 0)) {
            queue_delayed_work((*(hdcp)).workq, (((&raw mut (*(hdcp)).hdcp_auth_work)) as *mut delayed_work), (((150 as i32)) as u64));
        } else {
            (*(hdcp)).hdcp_state = (((3 as i32)) as u32);
            sde_hdcp_1x_update_auth_status(hdcp);
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1188
unsafe extern "C" fn sde_hdcp_1x_reauthenticate(mut input: *mut core::ffi::c_void) -> i32 {
    let mut hdcp: *mut sde_hdcp_1x = ((input) as *mut sde_hdcp_1x);
    let mut io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    let mut isr: *mut sde_hdcp_int_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_int_set);
    let mut reg: u32 = 0 as u32;
    if (((!(!(hdcp).is_null()))) || ((!(!(((*(hdcp)).init_data).dp_ahb).is_null())))) {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_reauthenticate\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    io = ((*(hdcp)).init_data).dp_ahb;
    reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
    isr = (((&raw mut (*(hdcp)).int_set)) as *mut sde_hdcp_int_set);
    if (!((((*(hdcp)).hdcp_state) == ((((3 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_reauthenticate\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    dss_reg_w(io, (*(isr)).int_reg, ((dss_reg_r(io, (*(isr)).int_reg, (((1 as i32)) as u32))) & ((!((((((((*(isr)).auth_success_mask) | ((*(isr)).auth_fail_mask))) | ((*(isr)).encryption_ready_mask))) | ((*(isr)).encryption_not_ready_mask)))))), (((1 as i32)) as u32));
    reg = dss_reg_r(io, (*(reg_set)).reset, (((1 as i32)) as u32));
    dss_reg_w(io, (*(reg_set)).reset, ((reg) | ((*(reg_set)).reset_bit)), (((1 as i32)) as u32));
    dss_reg_w(io, (*(reg_set)).ctrl, (0 as u32), (((1 as i32)) as u32));
    dss_reg_w(io, (*(reg_set)).reset, ((reg) & ((!((*(reg_set)).reset_bit)))), (((1 as i32)) as u32));
    (*(hdcp)).hdcp_state = (0 as u32);
    return sde_hdcp_1x_authenticate(((hdcp) as *mut core::ffi::c_void));
}

// source line 1226
unsafe extern "C" fn sde_hdcp_1x_off(mut input: *mut core::ffi::c_void) {
    let mut hdcp: *mut sde_hdcp_1x = ((input) as *mut sde_hdcp_1x);
    let mut io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    let mut isr: *mut sde_hdcp_int_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_int_set);
    let mut rc: i32 = (0 as i32);
    let mut reg: u32 = 0 as u32;
    if (((!(!(hdcp).is_null()))) || ((!(!(((*(hdcp)).init_data).dp_ahb).is_null())))) {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_off\0".as_ptr()) as *const u8)) };
        return;
    }
    io = ((*(hdcp)).init_data).dp_ahb;
    reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
    isr = (((&raw mut (*(hdcp)).int_set)) as *mut sde_hdcp_int_set);
    if (((*(hdcp)).hdcp_state) == ((0 as u32))) {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid state\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_off\0".as_ptr()) as *const u8)) };
        return;
    }
    dss_reg_w(io, (*(isr)).int_reg, ((dss_reg_r(io, (*(isr)).int_reg, (((1 as i32)) as u32))) & ((!((((((((*(isr)).auth_success_mask) | ((*(isr)).auth_fail_mask))) | ((*(isr)).encryption_ready_mask))) | ((*(isr)).encryption_not_ready_mask)))))), (((1 as i32)) as u32));
    (*(hdcp)).hdcp_state = (0 as u32);
    complete_all((((&raw mut (*(hdcp)).sink_r0_available)) as *mut completion));
    complete_all((((&raw mut (*(hdcp)).r0_checked)) as *mut completion));
    rc = ((cancel_delayed_work_sync((((&raw mut (*(hdcp)).hdcp_auth_work)) as *mut delayed_work))) as i32);
    if (rc) != 0 {
        (0 as i32);
    }
    if ((((((*(hdcp)).init_data).client_id) == ((0 as u32)))) || (((((*(hdcp)).force_encryption) as i32)) != 0)) {
        hdcp1_set_enc((*(hdcp)).hdcp1_handle, ((0 as i32)) != 0);
    }
    reg = dss_reg_r(io, (*(reg_set)).reset, (((1 as i32)) as u32));
    dss_reg_w(io, (*(reg_set)).reset, ((reg) | ((*(reg_set)).reset_bit)), (((1 as i32)) as u32));
    dss_reg_w(io, (*(reg_set)).ctrl, (0 as u32), (((1 as i32)) as u32));
    dss_reg_w(io, (*(reg_set)).reset, ((reg) & ((!((*(reg_set)).reset_bit)))), (((1 as i32)) as u32));
    (*(hdcp)).sink_r0_ready = ((0 as i32)) != 0;
    sde_hdcp_1x_authentication_ops_notify(hdcp, (*(hdcp)).hdcp_state);
    hdcp1_stop((*(hdcp)).hdcp1_handle);
    (0 as i32);
}

// source line 1292
unsafe extern "C" fn sde_hdcp_1x_isr(mut input: *mut core::ffi::c_void) -> i32 {
    let mut hdcp: *mut sde_hdcp_1x = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_1x);
    let mut rc: i32 = 0 as i32;
    let mut io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut hdcp_int_val: u32 = 0 as u32;
    let mut reg_set: *mut sde_hdcp_reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_reg_set);
    let mut isr: *mut sde_hdcp_int_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_int_set);
    let mut link_status: u32 = 0 as u32;
    '__lbl_error: {
        hdcp = ((input) as *mut sde_hdcp_1x);
        rc = (0 as i32);
        if (((!(!(hdcp).is_null()))) || ((!(!(((*(hdcp)).init_data).dp_ahb).is_null())))) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_isr\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        io = ((*(hdcp)).init_data).dp_ahb;
        reg_set = (((&raw mut (*(hdcp)).reg_set)) as *mut sde_hdcp_reg_set);
        isr = (((&raw mut (*(hdcp)).int_set)) as *mut sde_hdcp_int_set);
        hdcp_int_val = dss_reg_r(io, (*(isr)).int_reg, (((1 as i32)) as u32));
        if (((*(hdcp)).hdcp_state) == ((0 as u32))) {
            dss_reg_w(io, (*(isr)).int_reg, ((hdcp_int_val) | ((((((((((((((*(isr)).auth_success_ack) | ((*(isr)).auth_fail_ack))) | ((*(isr)).auth_fail_info_ack))) | ((*(isr)).tx_req_ack))) | ((*(isr)).encryption_ready_ack))) | ((*(isr)).encryption_not_ready_ack))) | ((*(isr)).tx_req_done_ack)))), (((1 as i32)) as u32));
            return (0 as i32);
        }
        if (((hdcp_int_val) & ((*(isr)).auth_success_int))) != 0 {
            dss_reg_w(io, (*(isr)).int_reg, ((hdcp_int_val) | ((*(isr)).auth_success_ack)), (((1 as i32)) as u32));
            (0 as i32);
            if (((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))) {
                complete_all((((&raw mut (*(hdcp)).r0_checked)) as *mut completion));
            }
        }
        if (((hdcp_int_val) & ((*(isr)).auth_fail_int))) != 0 {
            link_status = dss_reg_r(io, (*(reg_set)).status, (((1 as i32)) as u32));
            dss_reg_w(io, (*(isr)).int_reg, ((hdcp_int_val) | ((*(isr)).auth_fail_ack)), (((1 as i32)) as u32));
            (0 as i32);
            if (((*(hdcp)).hdcp_state) == ((((2 as i32)) as u32))) {
                (*(hdcp)).hdcp_state = (((3 as i32)) as u32);
                sde_hdcp_1x_update_auth_status(hdcp);
            } else {
                if (((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))) {
                    complete_all((((&raw mut (*(hdcp)).r0_checked)) as *mut completion));
                }
            }
            dss_reg_w(io, (*(isr)).int_reg, ((hdcp_int_val) | ((*(isr)).auth_fail_info_ack)), (((1 as i32)) as u32));
        }
        if (((hdcp_int_val) & ((*(isr)).tx_req_int))) != 0 {
            dss_reg_w(io, (*(isr)).int_reg, ((hdcp_int_val) | ((*(isr)).tx_req_ack)), (((1 as i32)) as u32));
            (0 as i32);
        }
        if (((hdcp_int_val) & ((*(isr)).tx_req_done_int))) != 0 {
            dss_reg_w(io, (*(isr)).int_reg, ((hdcp_int_val) | ((*(isr)).tx_req_done_ack)), (((1 as i32)) as u32));
            (0 as i32);
        }
        if (((hdcp_int_val) & ((*(isr)).encryption_ready))) != 0 {
            dss_reg_w(io, (*(isr)).int_reg, ((hdcp_int_val) | ((*(isr)).encryption_ready_ack)), (((1 as i32)) as u32));
            (0 as i32);
        }
        if (((hdcp_int_val) & ((*(isr)).encryption_not_ready))) != 0 {
            dss_reg_w(io, (*(isr)).int_reg, ((hdcp_int_val) | ((*(isr)).encryption_not_ready_ack)), (((1 as i32)) as u32));
            (0 as i32);
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1387
unsafe extern "C" fn sde_hdcp_1x_feature_supported(mut input: *mut core::ffi::c_void) -> bool {
    let mut hdcp: *mut sde_hdcp_1x = ((input) as *mut sde_hdcp_1x);
    let mut feature_supported: bool = ((0 as i32)) != 0;
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_feature_supported\0".as_ptr()) as *const u8)) };
        return (((22 as i32)).wrapping_neg()) != 0;
    }
    feature_supported = hdcp1_feature_supported((*(hdcp)).hdcp1_handle);
    (0 as i32);
    return feature_supported;
}

// source line 1404
unsafe extern "C" fn sde_hdcp_1x_force_encryption(mut input: *mut core::ffi::c_void, mut enable: bool) {
    let mut hdcp: *mut sde_hdcp_1x = ((input) as *mut sde_hdcp_1x);
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_force_encryption\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(hdcp)).force_encryption = enable;
    { {
}
_printk(((b"\x016[sde-hdcp1x] %s: force_encryption=%d\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_force_encryption\0".as_ptr()) as *const u8), (((*(hdcp)).force_encryption) as i32)) };
}

// source line 1416
unsafe extern "C" fn sde_hdcp_1x_sink_support(mut input: *mut core::ffi::c_void) -> bool {
    return ((1 as i32)) != 0;
}

// source line 1421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hdcp_1x_deinit(mut input: *mut core::ffi::c_void) {
    let mut hdcp: *mut sde_hdcp_1x = ((input) as *mut sde_hdcp_1x);
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_deinit\0".as_ptr()) as *const u8)) };
        return;
    }
    if !((*(hdcp)).workq).is_null() {
        destroy_workqueue((*(hdcp)).workq);
    }
    hdcp1_deinit((*(hdcp)).hdcp1_handle);
    kfree((((*(hdcp)).tz_ops) as *const core::ffi::c_void));
    kfree(((hdcp) as *const core::ffi::c_void));
}

// source line 1439
unsafe extern "C" fn sde_hdcp_1x_update_client_reg_set(mut hdcp: *mut sde_hdcp_1x) {
    if ((((*(hdcp)).init_data).client_id) == ((((1 as i32)) as u32))) {
        let mut reg_set: sde_hdcp_reg_set = { let mut __init: sde_hdcp_reg_set = core::mem::zeroed();
__init.status = (((164 as i32)) as u32);
__init.keys_offset = (((16 as i32)) as u32);
__init.r0_offset = (((14 as i32)) as u32);
__init.v_offset = (((13 as i32)) as u32);
__init.ctrl = (((160 as i32)) as u32);
__init.aksv_lsb = (((156 as i32)) as u32);
__init.aksv_msb = (((152 as i32)) as u32);
__init.entropy_ctrl0 = (((848 as i32)) as u32);
__init.entropy_ctrl1 = (((860 as i32)) as u32);
__init.sec_sha_ctrl = (((36 as i32)) as u32);
__init.sec_sha_data = (((40 as i32)) as u32);
__init.sha_status = (((200 as i32)) as u32);
__init.data2_0 = (((176 as i32)) as u32);
__init.data3 = (((164 as i32)) as u32);
__init.data4 = (((168 as i32)) as u32);
__init.data5 = (((192 as i32)) as u32);
__init.data6 = (((196 as i32)) as u32);
__init.sec_data0 = (((4 as i32)) as u32);
__init.sec_data1 = (((8 as i32)) as u32);
__init.sec_data7 = (((12 as i32)) as u32);
__init.sec_data8 = (((16 as i32)) as u32);
__init.sec_data9 = (((20 as i32)) as u32);
__init.sec_data10 = (((24 as i32)) as u32);
__init.sec_data11 = (((28 as i32)) as u32);
__init.sec_data12 = (((32 as i32)) as u32);
__init.reset = (((16 as i32)) as u32);
__init.reset_bit = (((2 as u64)) as u32);
__init.repeater = (((2 as u64)) as u32);
__init };
        let mut sink_addr: sde_hdcp_sink_addr_map = { let mut __init: sde_hdcp_sink_addr_map = core::mem::zeroed();
__init.bcaps.name = ((b"bcaps\0".as_ptr()) as *mut u8);
__init.bcaps.addr = (((426024 as i32)) as u32);
__init.bcaps.len = (((1 as i32)) as u32);
__init.bksv.name = ((b"bksv\0".as_ptr()) as *mut u8);
__init.bksv.addr = (((425984 as i32)) as u32);
__init.bksv.len = (((5 as i32)) as u32);
__init.r0.name = ((b"r0'\0".as_ptr()) as *mut u8);
__init.r0.addr = (((425989 as i32)) as u32);
__init.r0.len = (((2 as i32)) as u32);
__init.bstatus.name = ((b"binfo\0".as_ptr()) as *mut u8);
__init.bstatus.addr = (((426026 as i32)) as u32);
__init.bstatus.len = (((2 as i32)) as u32);
__init.cp_irq_status.name = ((b"cp_irq_status\0".as_ptr()) as *mut u8);
__init.cp_irq_status.addr = (((426025 as i32)) as u32);
__init.cp_irq_status.len = (((1 as i32)) as u32);
__init.ksv_fifo.name = ((b"ksv-fifo\0".as_ptr()) as *mut u8);
__init.ksv_fifo.addr = (((426028 as i32)) as u32);
__init.ksv_fifo.len = (0 as u32);
__init.v_h0.name = ((b"v_h0\0".as_ptr()) as *mut u8);
__init.v_h0.addr = (((426004 as i32)) as u32);
__init.v_h0.len = (((4 as i32)) as u32);
__init.v_h1.name = ((b"v_h1\0".as_ptr()) as *mut u8);
__init.v_h1.addr = (((426008 as i32)) as u32);
__init.v_h1.len = (((4 as i32)) as u32);
__init.v_h2.name = ((b"v_h2\0".as_ptr()) as *mut u8);
__init.v_h2.addr = (((426012 as i32)) as u32);
__init.v_h2.len = (((4 as i32)) as u32);
__init.v_h3.name = ((b"v_h3\0".as_ptr()) as *mut u8);
__init.v_h3.addr = (((426016 as i32)) as u32);
__init.v_h3.len = (((4 as i32)) as u32);
__init.v_h4.name = ((b"v_h4\0".as_ptr()) as *mut u8);
__init.v_h4.addr = (((426020 as i32)) as u32);
__init.v_h4.len = (((4 as i32)) as u32);
__init.an.name = ((b"an\0".as_ptr()) as *mut u8);
__init.an.addr = (((425996 as i32)) as u32);
__init.an.len = (((8 as i32)) as u32);
__init.aksv.name = ((b"aksv\0".as_ptr()) as *mut u8);
__init.aksv.addr = (((425991 as i32)) as u32);
__init.aksv.len = (((5 as i32)) as u32);
__init.ainfo.name = ((b"ainfo\0".as_ptr()) as *mut u8);
__init.ainfo.addr = (((426043 as i32)) as u32);
__init.ainfo.len = (((1 as i32)) as u32);
__init };
        let mut isr: sde_hdcp_int_set = { let mut __init: sde_hdcp_int_set = core::mem::zeroed();
__init.int_reg = (((36 as i32)) as u32);
__init.auth_success_mask = (((131072 as u64)) as u32);
__init.auth_fail_mask = (((1048576 as u64)) as u32);
__init.encryption_ready_mask = (((16777216 as u64)) as u32);
__init.encryption_not_ready_mask = (((134217728 as u64)) as u32);
__init.tx_req_mask = (0 as u32);
__init.tx_req_done_mask = (0 as u32);
__init.auth_success_ack = (((65536 as u64)) as u32);
__init.auth_fail_ack = (((524288 as u64)) as u32);
__init.auth_fail_info_ack = (((2097152 as u64)) as u32);
__init.encryption_ready_ack = (((8388608 as u64)) as u32);
__init.encryption_not_ready_ack = (((67108864 as u64)) as u32);
__init.tx_req_ack = (0 as u32);
__init.tx_req_done_ack = (0 as u32);
__init.auth_success_int = (((32768 as u64)) as u32);
__init.auth_fail_int = (((262144 as u64)) as u32);
__init.encryption_ready = (((4194304 as u64)) as u32);
__init.encryption_not_ready = (((33554432 as u64)) as u32);
__init.tx_req_int = (0 as u32);
__init.tx_req_done_int = (0 as u32);
__init };
        (*(hdcp)).reg_set = reg_set;
        (*(hdcp)).sink_addr = sink_addr;
        (*(hdcp)).int_set = isr;
    }
}

// source line 1452
unsafe extern "C" fn sde_hdcp_1x_is_cp_irq_raised(mut hdcp: *mut sde_hdcp_1x) -> bool {
    let mut ret: i32 = 0 as i32;
    let mut buf: u8 = (0 as u8);
    let mut sink: sde_hdcp_sink_addr = { let mut __init: sde_hdcp_sink_addr = core::mem::zeroed();
__init.name = ((b"irq\0".as_ptr()) as *mut u8);
__init.addr = (((513 as i32)) as u32);
__init.len = (((1 as i32)) as u32);
__init };
    ret = sde_hdcp_1x_read(hdcp, (((&raw mut (sink))) as *mut sde_hdcp_sink_addr), (((&raw mut (buf))) as *mut u8), ((0 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading irq_vector\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_is_cp_irq_raised\0".as_ptr()) as *const u8)) };
    }
    return ((if (((((buf) as u64)) & ((4 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 1465
unsafe extern "C" fn sde_hdcp_1x_clear_cp_irq(mut hdcp: *mut sde_hdcp_1x) {
    let mut ret: i32 = 0 as i32;
    let mut buf: u8 = (((4 as u64)) as u8);
    let mut sink: sde_hdcp_sink_addr = { let mut __init: sde_hdcp_sink_addr = core::mem::zeroed();
__init.name = ((b"irq\0".as_ptr()) as *mut u8);
__init.addr = (((513 as i32)) as u32);
__init.len = (((1 as i32)) as u32);
__init };
    ret = sde_hdcp_1x_write(hdcp, (((&raw mut (sink))) as *mut sde_hdcp_sink_addr), (((&raw mut (buf))) as *mut u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error clearing irq_vector\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_clear_cp_irq\0".as_ptr()) as *const u8)) };
    }
}

// source line 1476
unsafe extern "C" fn sde_hdcp_1x_cp_irq(mut input: *mut core::ffi::c_void) -> i32 {
    let mut hdcp: *mut sde_hdcp_1x = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_1x);
    let mut buf: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    '__lbl_irq_not_handled: {
        hdcp = ((input) as *mut sde_hdcp_1x);
        buf = (0 as u8);
        if (!(!(hdcp).is_null())) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_cp_irq\0".as_ptr()) as *const u8)) };
            break '__lbl_irq_not_handled;
        }
        if (!(sde_hdcp_1x_is_cp_irq_raised(hdcp))) {
            (0 as i32);
            break '__lbl_irq_not_handled;
        }
        ret = sde_hdcp_1x_read(hdcp, (((&raw mut ((*(hdcp)).sink_addr).cp_irq_status)) as *mut sde_hdcp_sink_addr), (((&raw mut (buf))) as *mut u8), ((0 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: error reading cp_irq_status\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_cp_irq\0".as_ptr()) as *const u8)) };
            break '__lbl_irq_not_handled;
        }
        if (((((((buf) as u64)) & ((4 as u64)))) != 0) || ((((((buf) as u64)) & ((8 as u64)))) != 0)) {
            { {
}
_printk(((b"\x013[sde-hdcp1x] %s: %s\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_cp_irq\0".as_ptr()) as *const u8), (if (((((buf) as u64)) & ((4 as u64)))) != 0 { ((b"LINK_INTEGRITY_FAILURE\0".as_ptr()) as *mut u8) } else { ((b"REAUTHENTICATION_REQUEST\0".as_ptr()) as *mut u8) })) };
            (*(hdcp)).reauth = ((1 as i32)) != 0;
            if (!((((*(hdcp)).hdcp_state) == ((0 as u32))))) {
                (*(hdcp)).hdcp_state = (((3 as i32)) as u32);
            }
            complete_all((((&raw mut (*(hdcp)).sink_r0_available)) as *mut completion));
            sde_hdcp_1x_update_auth_status(hdcp);
        } else {
            if (((((buf) as u64)) & ((2 as u64)))) != 0 {
                (0 as i32);
                (*(hdcp)).sink_r0_ready = ((1 as i32)) != 0;
                complete_all((((&raw mut (*(hdcp)).sink_r0_available)) as *mut completion));
            } else {
                if (((((buf) as u64)) & ((1 as u64)))) != 0 {
                    (0 as i32);
                    (*(hdcp)).ksv_ready = ((1 as i32)) != 0;
                } else {
                    (0 as i32);
                }
            }
        }
        sde_hdcp_1x_clear_cp_irq(hdcp);
        return (0 as i32);
    } // label: irq_not_handled
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1530
unsafe extern "C" fn sde_hdcp_1x_abort(mut data: *mut core::ffi::c_void, mut abort: bool) {
    let mut hdcp: *mut sde_hdcp_1x = ((data) as *mut sde_hdcp_1x);
    atomic_set((((&raw mut (*(hdcp)).abort)) as *mut atomic_t), ((abort) as i32));
    cancel_delayed_work_sync((((&raw mut (*(hdcp)).hdcp_auth_work)) as *mut delayed_work));
    { let mut _wq: *mut workqueue_struct = (*(hdcp)).workq;
__flush_workqueue(_wq);
 };
    if (((*(hdcp)).hdcp_state) == ((((1 as i32)) as u32))) {
        (*(hdcp)).hdcp_state = (((3 as i32)) as u32);
    }
}

// source line 1541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hdcp_1x_init(mut init_data: *mut sde_hdcp_init_data) -> *mut core::ffi::c_void {
    let mut hdcp: *mut sde_hdcp_1x = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_1x);
    let mut name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut ops: sde_hdcp_ops = unsafe { { let mut __init: sde_hdcp_ops = core::mem::zeroed();
__init.isr = Some(sde_hdcp_1x_isr);
__init.cp_irq = Some(sde_hdcp_1x_cp_irq);
__init.reauthenticate = Some(sde_hdcp_1x_reauthenticate);
__init.authenticate = Some(sde_hdcp_1x_authenticate);
__init.feature_supported = Some(sde_hdcp_1x_feature_supported);
__init.force_encryption = Some(sde_hdcp_1x_force_encryption);
__init.sink_support = Some(sde_hdcp_1x_sink_support);
__init.abort = Some(sde_hdcp_1x_abort);
__init.off = Some(sde_hdcp_1x_off);
__init } };
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        '__lbl_mem_error: {
            '__lbl_hdcp1_handle_error: {
                hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_1x);
                if (((((((!(!(init_data).is_null()))) || ((!(((*(init_data)).notify_status).is_some()))))) || ((!(!((*(init_data)).workq).is_null()))))) || ((!(!((*(init_data)).cb_data).is_null())))) {
                    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_init\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
                if ((((((*(init_data)).sec_access) as i32)) != 0) && ((!(!((*(init_data)).hdcp_io).is_null())))) {
                    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: hdcp_io required\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_init\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
                hdcp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1440u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1440u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hdcp_1x);
                if (!(!(hdcp).is_null())) {
                    break '__lbl_error;
                }
                (*(hdcp)).init_data = (*(init_data));
                (*(hdcp)).ops = (((&raw mut (ops))) as *mut sde_hdcp_ops);
                (*(hdcp)).tz_ops = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut hdcp1_topology);
                if (!(!((*(hdcp)).tz_ops).is_null())) {
                    break '__lbl_mem_error;
                }
                snprintf((((&raw mut (name))) as *mut u8), (20u64), ((b"hdcp_1x_%d\0".as_ptr()) as *const u8), ((*(hdcp)).init_data).client_id);
                (*(hdcp)).workq = { { let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((262408 as i32)) as u32), (1 as i32), (((&raw mut (name))) as *mut u8));
    {
    }
} else {
    _res__3 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((262408 as i32)) as u32), (1 as i32), (((&raw mut (name))) as *mut u8));
}
_res__3 } };
                if (!(!((*(hdcp)).workq).is_null())) {
                    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: Error creating workqueue\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_init\0".as_ptr()) as *const u8)) };
                    break '__lbl_mem_error;
                }
                (*(hdcp)).hdcp1_handle = hdcp1_init();
                if (!(!((*(hdcp)).hdcp1_handle).is_null())) {
                    { {
}
_printk(((b"\x013[sde-hdcp1x] %s: Error creating HDCP 1.x handle\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_1x_init\0".as_ptr()) as *const u8)) };
                    break '__lbl_hdcp1_handle_error;
                }
                sde_hdcp_1x_update_client_reg_set(hdcp);
                {
                    {
                        {
                            __init_work((((&raw mut (*((((&raw mut (*(hdcp)).hdcp_auth_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                            (*((((&raw mut (*((((&raw mut (*(hdcp)).hdcp_auth_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(hdcp)).hdcp_auth_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                            (*((((&raw mut (*((((&raw mut (*(hdcp)).hdcp_auth_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(sde_hdcp_1x_auth_work);
                        }
                    }
                    timer_init_key((((&raw mut (*((((&raw mut (*(hdcp)).hdcp_auth_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                }
                (*(hdcp)).hdcp_state = (0 as u32);
                init_completion((((&raw mut (*(hdcp)).r0_checked)) as *mut completion));
                init_completion((((&raw mut (*(hdcp)).sink_r0_available)) as *mut completion));
                (*(hdcp)).force_encryption = ((0 as i32)) != 0;
                (0 as i32);
                return ((hdcp) as *mut core::ffi::c_void);
            } // label: hdcp1_handle_error
            destroy_workqueue((*(hdcp)).workq);
        } // label: mem_error
        kfree((((*(hdcp)).tz_ops) as *const core::ffi::c_void));
        kfree(((hdcp) as *const core::ffi::c_void));
    } // label: error
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hdcp_1x_get(mut input: *mut core::ffi::c_void) -> *mut sde_hdcp_ops {
    return (*(((input) as *mut sde_hdcp_1x))).ops;
}

