// ===========================================================================
// LAYER 1: Module Core Logic — goodix_brl_spi
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_brl_spi.c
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
    pub static mut goodix_pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    #[unsafe(no_mangle)]
    pub static mut goodix_spi_bus: [goodix_bus_interface; 2] = [unsafe { core::mem::zeroed() }; 2];
    pub static spi_matchs: [of_device_id; 6] = unsafe { { let mut __init: [of_device_id; 6] = core::mem::zeroed();
__init[0].compatible[0] = 103u8;
__init[0].compatible[1] = 111u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 100u8;
__init[0].compatible[4] = 105u8;
__init[0].compatible[5] = 120u8;
__init[0].compatible[6] = 44u8;
__init[0].compatible[7] = 103u8;
__init[0].compatible[8] = 116u8;
__init[0].compatible[9] = 57u8;
__init[0].compatible[10] = 56u8;
__init[0].compatible[11] = 57u8;
__init[0].compatible[12] = 55u8;
__init[0].compatible[13] = 83u8;
__init[1].compatible[0] = 103u8;
__init[1].compatible[1] = 111u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 100u8;
__init[1].compatible[4] = 105u8;
__init[1].compatible[5] = 120u8;
__init[1].compatible[6] = 44u8;
__init[1].compatible[7] = 103u8;
__init[1].compatible[8] = 116u8;
__init[1].compatible[9] = 57u8;
__init[1].compatible[10] = 56u8;
__init[1].compatible[11] = 57u8;
__init[1].compatible[12] = 55u8;
__init[1].compatible[13] = 84u8;
__init[2].compatible[0] = 103u8;
__init[2].compatible[1] = 111u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 100u8;
__init[2].compatible[4] = 105u8;
__init[2].compatible[5] = 120u8;
__init[2].compatible[6] = 44u8;
__init[2].compatible[7] = 103u8;
__init[2].compatible[8] = 116u8;
__init[2].compatible[9] = 57u8;
__init[2].compatible[10] = 57u8;
__init[2].compatible[11] = 54u8;
__init[2].compatible[12] = 54u8;
__init[2].compatible[13] = 83u8;
__init[3].compatible[0] = 103u8;
__init[3].compatible[1] = 111u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 100u8;
__init[3].compatible[4] = 105u8;
__init[3].compatible[5] = 120u8;
__init[3].compatible[6] = 44u8;
__init[3].compatible[7] = 103u8;
__init[3].compatible[8] = 116u8;
__init[3].compatible[9] = 57u8;
__init[3].compatible[10] = 57u8;
__init[3].compatible[11] = 49u8;
__init[3].compatible[12] = 54u8;
__init[3].compatible[13] = 83u8;
__init[4].compatible[0] = 103u8;
__init[4].compatible[1] = 111u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 100u8;
__init[4].compatible[4] = 105u8;
__init[4].compatible[5] = 120u8;
__init[4].compatible[6] = 44u8;
__init[4].compatible[7] = 103u8;
__init[4].compatible[8] = 116u8;
__init[4].compatible[9] = 57u8;
__init[4].compatible[10] = 57u8;
__init[4].compatible[11] = 49u8;
__init[4].compatible[12] = 54u8;
__init[4].compatible[13] = 83u8;
__init[4].compatible[14] = 50u8;
__init } };
    pub static spi_id_table: [spi_device_id; 2] = unsafe { { let mut __init: [spi_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 103u8;
__init[0].name[1] = 116u8;
__init[0].name[2] = 120u8;
__init[0].name[3] = 56u8;
__init[0].name[4] = 95u8;
__init[0].name[5] = 115u8;
__init[0].name[6] = 112u8;
__init[0].name[7] = 105u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static mut goodix_spi_driver: spi_driver = unsafe { { let mut __init: spi_driver = core::mem::zeroed();
__init.driver.name = ((b"gtx8_spi\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (spi_matchs))) as *const of_device_id);
__init.id_table = (((&raw const (spi_id_table))) as *const spi_device_id);
__init.probe = Some(goodix_spi_probe);
__init.remove = Some(goodix_spi_remove);
__init } };
}
use __globals::goodix_pdev;
pub use __globals::goodix_spi_bus;
use __globals::spi_matchs;
use __globals::spi_id_table;
use __globals::goodix_spi_driver;

// source line 46
unsafe extern "C" fn goodix_spi_read_bra(mut dev: *mut device, mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut spi: *mut spi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spi_device);
    let mut rx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut xfers: spi_transfer = core::mem::zeroed::<spi_transfer>();
    let mut spi_msg: spi_message = core::mem::zeroed::<spi_message>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        spi = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut spi_device) };
        rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        rx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((((9 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((((9 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        tx_buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((((((9 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((((((9 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if (((!(!(rx_buf).is_null()))) || ((!(!(tx_buf).is_null())))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] alloc tx/rx_buf failed, size:%d\n\0".as_ptr()) as *const u8), ((b"goodix_spi_read_bra\0".as_ptr()) as *const u8), (60 as i32), (((((9 as i32)) as u32)).wrapping_add(len))) };
            return ((12 as i32)).wrapping_neg();
        }
        spi_message_init((((&raw mut (spi_msg))) as *mut spi_message));
        memset((((((&raw mut (xfers))) as *mut spi_transfer)) as *mut core::ffi::c_void), (0 as i32), (136u64));
        (*(tx_buf).wrapping_offset(((0 as i32)) as isize)) = (((241 as i32)) as u8);
        (*(tx_buf).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(tx_buf).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(tx_buf).wrapping_offset(((3 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(tx_buf).wrapping_offset(((4 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
        (*(tx_buf).wrapping_offset(((5 as i32)) as isize)) = (((255 as i32)) as u8);
        (*(tx_buf).wrapping_offset(((6 as i32)) as isize)) = (((255 as i32)) as u8);
        (*(tx_buf).wrapping_offset(((7 as i32)) as isize)) = (((255 as i32)) as u8);
        (*(tx_buf).wrapping_offset(((8 as i32)) as isize)) = (((255 as i32)) as u8);
        (xfers).tx_buf = ((tx_buf) as *const core::ffi::c_void);
        (xfers).rx_buf = ((rx_buf) as *mut core::ffi::c_void);
        (xfers).len = (((((9 as i32)) as u32)).wrapping_add(len));
        spi_transfer::__bf_set_cs_change((((&raw mut (xfers))) as *mut spi_transfer), (0 as u32));
        spi_message_add_tail((((&raw mut (xfers))) as *mut spi_transfer), (((&raw mut (spi_msg))) as *mut spi_message));
        ret = spi_sync(spi, (((&raw mut (spi_msg))) as *mut spi_message));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] spi transfer error:%d\n\0".as_ptr()) as *const u8), ((b"goodix_spi_read_bra\0".as_ptr()) as *const u8), (85 as i32), ret) };
            break '__lbl_exit;
        }
        memcpy(((data) as *mut core::ffi::c_void), ((((((rx_buf).wrapping_offset(((9 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
    } // label: exit
    kfree(((rx_buf) as *const core::ffi::c_void));
    kfree(((tx_buf) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 96
unsafe extern "C" fn goodix_spi_read(mut dev: *mut device, mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut spi: *mut spi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spi_device);
    let mut rx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut xfers: spi_transfer = core::mem::zeroed::<spi_transfer>();
    let mut spi_msg: spi_message = core::mem::zeroed::<spi_message>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        spi = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut spi_device) };
        rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        rx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((((8 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((((8 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        tx_buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((((((8 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((((((8 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if (((!(!(rx_buf).is_null()))) || ((!(!(tx_buf).is_null())))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] alloc tx/rx_buf failed, size:%d\n\0".as_ptr()) as *const u8), ((b"goodix_spi_read\0".as_ptr()) as *const u8), (110 as i32), (((((8 as i32)) as u32)).wrapping_add(len))) };
            return ((12 as i32)).wrapping_neg();
        }
        spi_message_init((((&raw mut (spi_msg))) as *mut spi_message));
        memset((((((&raw mut (xfers))) as *mut spi_transfer)) as *mut core::ffi::c_void), (0 as i32), (136u64));
        (*(tx_buf).wrapping_offset(((0 as i32)) as isize)) = (((241 as i32)) as u8);
        (*(tx_buf).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(tx_buf).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(tx_buf).wrapping_offset(((3 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(tx_buf).wrapping_offset(((4 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
        (*(tx_buf).wrapping_offset(((5 as i32)) as isize)) = (((255 as i32)) as u8);
        (*(tx_buf).wrapping_offset(((6 as i32)) as isize)) = (((255 as i32)) as u8);
        (*(tx_buf).wrapping_offset(((7 as i32)) as isize)) = (((255 as i32)) as u8);
        (xfers).tx_buf = ((tx_buf) as *const core::ffi::c_void);
        (xfers).rx_buf = ((rx_buf) as *mut core::ffi::c_void);
        (xfers).len = (((((8 as i32)) as u32)).wrapping_add(len));
        spi_transfer::__bf_set_cs_change((((&raw mut (xfers))) as *mut spi_transfer), (0 as u32));
        spi_message_add_tail((((&raw mut (xfers))) as *mut spi_transfer), (((&raw mut (spi_msg))) as *mut spi_message));
        ret = spi_sync(spi, (((&raw mut (spi_msg))) as *mut spi_message));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] spi transfer error:%d\n\0".as_ptr()) as *const u8), ((b"goodix_spi_read\0".as_ptr()) as *const u8), (134 as i32), ret) };
            break '__lbl_exit;
        }
        memcpy(((data) as *mut core::ffi::c_void), ((((((rx_buf).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
    } // label: exit
    kfree(((rx_buf) as *const core::ffi::c_void));
    kfree(((tx_buf) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 153
unsafe extern "C" fn goodix_spi_write(mut dev: *mut device, mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut spi: *mut spi_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut spi_device) };
    let mut tx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut xfers: spi_transfer = core::mem::zeroed::<spi_transfer>();
    let mut spi_msg: spi_message = core::mem::zeroed::<spi_message>();
    let mut ret: i32 = (0 as i32);
    tx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((((5 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((((5 as i32)) as u32)).wrapping_add(len))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(tx_buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    spi_message_init((((&raw mut (spi_msg))) as *mut spi_message));
    memset((((((&raw mut (xfers))) as *mut spi_transfer)) as *mut core::ffi::c_void), (0 as i32), (136u64));
    (*(tx_buf).wrapping_offset(((0 as i32)) as isize)) = (((240 as i32)) as u8);
    (*(tx_buf).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(tx_buf).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(tx_buf).wrapping_offset(((3 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(tx_buf).wrapping_offset(((4 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
    memcpy(((((((tx_buf).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((len) as u64));
    (xfers).tx_buf = ((tx_buf) as *const core::ffi::c_void);
    (xfers).len = (((((5 as i32)) as u32)).wrapping_add(len));
    spi_transfer::__bf_set_cs_change((((&raw mut (xfers))) as *mut spi_transfer), (0 as u32));
    spi_message_add_tail((((&raw mut (xfers))) as *mut spi_transfer), (((&raw mut (spi_msg))) as *mut spi_message));
    ret = spi_sync(spi, (((&raw mut (spi_msg))) as *mut spi_message));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] spi transfer error:%d\n\0".as_ptr()) as *const u8), ((b"goodix_spi_write\0".as_ptr()) as *const u8), (181 as i32), ret) };
    }
    kfree(((tx_buf) as *const core::ffi::c_void));
    return ret;
}

// source line 187
unsafe extern "C" fn goodix_pdev_release(mut dev: *mut device) {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] goodix pdev released\n\0".as_ptr()) as *const u8), ((b"goodix_pdev_release\0".as_ptr()) as *const u8), (189 as i32)) };
    kfree(((goodix_pdev) as *const core::ffi::c_void));
}

// source line 193
unsafe extern "C" fn goodix_spi_probe(mut spi: *mut spi_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_pdev: {
        ret = (0 as i32);
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] goodix spi probe in\n\0".as_ptr()) as *const u8), ((b"goodix_spi_probe\0".as_ptr()) as *const u8), (197 as i32)) };
        (*(spi)).mode = (0 as u32);
        (*(spi)).bits_per_word = (((8 as i32)) as u8);
        ret = spi_setup(spi);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed set spi mode, %d\n\0".as_ptr()) as *const u8), ((b"goodix_spi_probe\0".as_ptr()) as *const u8), (205 as i32), ret) };
            return ret;
        }
        ret = goodix_get_ic_type(((*(spi)).dev).of_node);
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        idx = goodix_get_touch_type(((*(spi)).dev).of_node);
        if ((((idx) < ((0 as i32)))) || (((idx) >= ((2 as i32))))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] unsupported touch type idx:%d\n\0".as_ptr()) as *const u8), ((b"goodix_spi_probe\0".as_ptr()) as *const u8), (216 as i32), idx) };
            return ((19 as i32)).wrapping_neg();
        }
        ((*((((&raw mut (goodix_spi_bus))) as *mut goodix_bus_interface)).wrapping_offset((idx) as isize))).ic_type = ret;
        ((*((((&raw mut (goodix_spi_bus))) as *mut goodix_bus_interface)).wrapping_offset((idx) as isize))).bus_type = (1 as i32);
        ((*((((&raw mut (goodix_spi_bus))) as *mut goodix_bus_interface)).wrapping_offset((idx) as isize))).dev = (((&raw mut (*(spi)).dev)) as *mut device);
        if ((((*((((&raw mut (goodix_spi_bus))) as *mut goodix_bus_interface)).wrapping_offset((idx) as isize))).ic_type) == ((4 as i32))) {
            ((*((((&raw mut (goodix_spi_bus))) as *mut goodix_bus_interface)).wrapping_offset((idx) as isize))).read = Some(goodix_spi_read_bra);
        } else {
            ((*((((&raw mut (goodix_spi_bus))) as *mut goodix_bus_interface)).wrapping_offset((idx) as isize))).read = Some(goodix_spi_read);
        }
        ((*((((&raw mut (goodix_spi_bus))) as *mut goodix_bus_interface)).wrapping_offset((idx) as isize))).write = Some(goodix_spi_write);
        goodix_pdev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((896u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((896u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut platform_device);
        if (!(!(goodix_pdev).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (idx) != 0 {
            (*(goodix_pdev)).name = ((b"goodix_ts2\0".as_ptr()) as *const u8);
        } else {
            (*(goodix_pdev)).name = ((b"goodix_ts\0".as_ptr()) as *const u8);
        }
        (*(goodix_pdev)).id = (0 as i32);
        (*(goodix_pdev)).num_resources = (0 as u32);
        ((*(goodix_pdev)).dev).platform_data = (((((((((&raw mut (goodix_spi_bus))) as *mut goodix_bus_interface)).wrapping_offset((idx) as isize))) as *mut goodix_bus_interface)) as *mut core::ffi::c_void);
        ((*(goodix_pdev)).dev).release = Some(goodix_pdev_release);
        ret = platform_device_register(goodix_pdev);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed register goodix platform device, %d\n\0".as_ptr()) as *const u8), ((b"goodix_spi_probe\0".as_ptr()) as *const u8), (254 as i32), ret) };
            break '__lbl_err_pdev;
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] spi probe out\n\0".as_ptr()) as *const u8), ((b"goodix_spi_probe\0".as_ptr()) as *const u8), (257 as i32)) };
        return (0 as i32);
    } // label: err_pdev
    kfree(((goodix_pdev) as *const core::ffi::c_void));
    goodix_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] spi probe out, %d\n\0".as_ptr()) as *const u8), ((b"goodix_spi_probe\0".as_ptr()) as *const u8), (263 as i32), ret) };
    return ret;
    0 as i32
}

// source line 268
unsafe extern "C" fn goodix_spi_remove(mut spi: *mut spi_device) {
    platform_device_unregister(goodix_pdev);
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_spi_bus_init() -> i32 {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Goodix spi driver init\n\0".as_ptr()) as *const u8), ((b"goodix_spi_bus_init\0".as_ptr()) as *const u8), (309 as i32)) };
    return __spi_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (goodix_spi_driver))) as *mut spi_driver));
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_spi_bus_exit() {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Goodix spi driver exit\n\0".as_ptr()) as *const u8), ((b"goodix_spi_bus_exit\0".as_ptr()) as *const u8), (315 as i32)) };
    spi_unregister_driver((((&raw mut (goodix_spi_driver))) as *mut spi_driver));
}

