// ===========================================================================
// LAYER 1: Module Core Logic — focaltech_i2c
// Source: qcom/opensource/touch-drivers/focaltech_touch/focaltech_i2c.c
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
    pub static mut ts_data: *mut fts_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
}
use __globals::ts_data;

// source line 66
unsafe extern "C" fn fts_i2c_read(mut cmd: *mut u8, mut cmdlen: u32, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut msg_list: [i2c_msg; 2] = core::mem::zeroed::<[i2c_msg; 2]>();
    let mut msg: *mut i2c_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_msg);
    let mut msg_num: i32 = (0 as i32);
    if (((((((((((!(!(ts_data).is_null()))) || ((!(!((*(ts_data)).client).is_null()))))) || ((!(!(data).is_null()))))) || ((!((datalen) != 0))))) || (((datalen) >= ((((256 as i32)) as u32)))))) || (((cmdlen) >= ((((256 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fts_data/client/cmdlen(%d)/data/datalen(%d) is invalid\n\0".as_ptr()) as *const u8), ((b"fts_i2c_read\0".as_ptr()) as *const u8), cmdlen, datalen) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ts_data)).bus_lock)) as *mut mutex));
    memset((((((((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))) as *mut i2c_msg)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memset((((((((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))) as *mut i2c_msg)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memcpy((((*(ts_data)).bus_tx_buf) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), ((cmdlen) as u64));
    ((*((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = (*((*(ts_data)).client)).addr;
    ((*((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = (0 as u16);
    ((*((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = ((cmdlen) as u16);
    ((*((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = (*(ts_data)).bus_tx_buf;
    ((*((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).addr = (*((*(ts_data)).client)).addr;
    ((*((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).flags = (((1 as i32)) as u16);
    ((*((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).len = ((datalen) as u16);
    ((*((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf = (*(ts_data)).bus_rx_buf;
    if ((!(cmd).is_null()) && ((cmdlen) != 0)) {
        msg = (((((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))) as *mut i2c_msg);
        msg_num = (2 as i32);
    } else {
        msg = (((((((&raw mut (msg_list))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))) as *mut i2c_msg);
        msg_num = (1 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            ret = i2c_transfer((*((*(ts_data)).client)).adapter, msg, msg_num);
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:i2c_transfer(read) fail,ret:%d\n\0".as_ptr()) as *const u8), ((b"fts_i2c_read\0".as_ptr()) as *const u8), ret) };
                }
            } else {
                memcpy(((data) as *mut core::ffi::c_void), (((*(ts_data)).bus_rx_buf) as *const core::ffi::c_void), ((datalen) as u64));
                break '__kf_loop_1;
            }
        }
    }
    if ((ret) < ((0 as i32))) {
    }
    mutex_unlock((((&raw mut (*(ts_data)).bus_lock)) as *mut mutex));
    return ret;
}

// source line 137
unsafe extern "C" fn fts_i2c_write(mut writebuf: *mut u8, mut writelen: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut msgs: i2c_msg = core::mem::zeroed::<i2c_msg>();
    if (((((((((!(!(ts_data).is_null()))) || ((!(!((*(ts_data)).client).is_null()))))) || ((!(!(writebuf).is_null()))))) || ((!((writelen) != 0))))) || (((writelen) >= ((((256 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fts_data/client/data/datalen(%d) is invalid\n\0".as_ptr()) as *const u8), ((b"fts_i2c_write\0".as_ptr()) as *const u8), writelen) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ts_data)).bus_lock)) as *mut mutex));
    memset((((((&raw mut (msgs))) as *mut i2c_msg)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memcpy((((*(ts_data)).bus_tx_buf) as *mut core::ffi::c_void), ((writebuf) as *const core::ffi::c_void), ((writelen) as u64));
    (msgs).addr = (*((*(ts_data)).client)).addr;
    (msgs).flags = (0 as u16);
    (msgs).len = ((writelen) as u16);
    (msgs).buf = (*(ts_data)).bus_tx_buf;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            ret = i2c_transfer((*((*(ts_data)).client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), (1 as i32));
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:i2c_transfer(write) fail,ret:%d\n\0".as_ptr()) as *const u8), ((b"fts_i2c_write\0".as_ptr()) as *const u8), ret) };
                }
            } else {
                break '__kf_loop_1;
            }
        }
    }
    if ((ret) < ((0 as i32))) {
    }
    mutex_unlock((((&raw mut (*(ts_data)).bus_lock)) as *mut mutex));
    return ret;
}

// source line 189
unsafe extern "C" fn fts_i2c_init(mut __loc_ts_data: *mut fts_ts_data) -> i32 {
    (*(__loc_ts_data)).bus_tx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(__loc_ts_data)).bus_tx_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:failed to allocate memory for bus_tx_buf\n\0".as_ptr()) as *const u8), ((b"fts_i2c_init\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(__loc_ts_data)).bus_rx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(__loc_ts_data)).bus_rx_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:failed to allocate memory for bus_rx_buf\n\0".as_ptr()) as *const u8), ((b"fts_i2c_init\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 207
unsafe extern "C" fn fts_i2c_exit(mut __loc_ts_data: *mut fts_ts_data) -> i32 {
    if ((!(__loc_ts_data).is_null()) && (!((*(__loc_ts_data)).bus_tx_buf).is_null())) {
        kfree((((*(__loc_ts_data)).bus_tx_buf) as *const core::ffi::c_void));
        (*(__loc_ts_data)).bus_tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if ((!(__loc_ts_data).is_null()) && (!((*(__loc_ts_data)).bus_rx_buf).is_null())) {
        kfree((((*(__loc_ts_data)).bus_rx_buf) as *const core::ffi::c_void));
        (*(__loc_ts_data)).bus_rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return (0 as i32);
}

// source line 241
unsafe extern "C" fn fts_spi_transfer(mut tx_buf: *mut u8, mut rx_buf: *mut u8, mut len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut spi: *mut spi_device = (*(fts_data)).spi;
    let mut msg: spi_message = core::mem::zeroed::<spi_message>();
    let mut xfer: spi_transfer = { let mut __init: spi_transfer = core::mem::zeroed();
__init.tx_buf = ((tx_buf) as *const core::ffi::c_void);
__init.rx_buf = ((rx_buf) as *mut core::ffi::c_void);
__init.len = len;
__init };
    spi_message_init((((&raw mut (msg))) as *mut spi_message));
    spi_message_add_tail((((&raw mut (xfer))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
    ret = spi_sync(spi, (((&raw mut (msg))) as *mut spi_message));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:spi_sync fail,ret:%d\n\0".as_ptr()) as *const u8), ((b"fts_spi_transfer\0".as_ptr()) as *const u8), ret) };
        }
        return ret;
    }
    return ret;
}

// source line 264
unsafe extern "C" fn crckermit(mut data: *mut u8, mut len: u32, mut crc_out: *mut u16) {
    let mut i: u32 = (0 as u32);
    let mut j: u32 = (0 as u32);
    let mut crc: u16 = (((65535 as i32)) as u16);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            { let __old = crc; let __nv = (__old ^ ((((((*(data).wrapping_offset((i) as isize))) as i32)) as u16))); crc = __nv; __nv };
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((8 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (((((crc) as i32)) & ((1 as i32)))) != 0 {
                        crc = ((((((((crc) as i32)) >> (((1 as i32)) as u32))) ^ ((33800 as i32)))) as u16);
                    } else {
                        crc = ((((((crc) as i32)) >> (((1 as i32)) as u32))) as u16);
                    }
                }
            }
        }
    }
    (*(crc_out)) = crc;
}

// source line 283
unsafe extern "C" fn rdata_check(mut rdata: *mut u8, mut rlen: u32) -> i32 {
    let mut crc_calc: u16 = (0 as u16);
    let mut crc_read: u16 = (0 as u16);
    crckermit(rdata, ((rlen).wrapping_sub((((2 as i32)) as u32))), (((&raw mut (crc_calc))) as *mut u16));
    crc_read = (((((((((((((*(rdata).wrapping_offset((((rlen).wrapping_sub((((1 as i32)) as u32)))) as isize))) as i32)) << (((8 as i32)) as u32))) as u16)) as i32)).wrapping_add((((*(rdata).wrapping_offset((((rlen).wrapping_sub((((2 as i32)) as u32)))) as isize))) as i32)))) as u16);
    if ((((crc_calc) as i32)) != (((crc_read) as i32))) {
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 296
unsafe extern "C" fn fts_spi_write(mut writebuf: *mut u8, mut writelen: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut __loc_ts_data: *mut fts_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
    let mut txbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rxbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut txlen: u32 = 0 as u32;
    let mut txlen_need: u32 = 0 as u32;
    let mut datalen: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_write: {
        ret = (0 as i32);
        i = (0 as i32);
        __loc_ts_data = fts_data;
        txbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        rxbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        txlen = (0 as u32);
        txlen_need = ((((writelen).wrapping_add((((6 as i32)) as u32)))).wrapping_add((((*(__loc_ts_data)).dummy_byte) as u32)));
        datalen = ((writelen).wrapping_sub((((1 as i32)) as u32)));
        if (((!(!(writebuf).is_null()))) || ((!((writelen) != 0)))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:writebuf/len is invalid\n\0".as_ptr()) as *const u8), ((b"fts_spi_write\0".as_ptr()) as *const u8)) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(__loc_ts_data)).bus_lock)) as *mut mutex));
        if ((txlen_need) > ((((256 as i32)) as u32))) {
            txbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((txlen_need) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((txlen_need) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if ((txbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:txbuf malloc fail\n\0".as_ptr()) as *const u8), ((b"fts_spi_write\0".as_ptr()) as *const u8)) };
                }
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err_write;
            }
            rxbuf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((txlen_need) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((txlen_need) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
            if ((rxbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:rxbuf malloc fail\n\0".as_ptr()) as *const u8), ((b"fts_spi_write\0".as_ptr()) as *const u8)) };
                }
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err_write;
            }
        } else {
            txbuf = (*(__loc_ts_data)).bus_tx_buf;
            rxbuf = (*(__loc_ts_data)).bus_rx_buf;
            memset(((txbuf) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
            memset(((rxbuf) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
        }
        (*(txbuf).wrapping_offset(({ let __old = txlen; let __nv = (__old).wrapping_add(1); txlen = __nv; __old }) as isize)) = (*(writebuf).wrapping_offset(((0 as i32)) as isize));
        (*(txbuf).wrapping_offset(({ let __old = txlen; let __nv = (__old).wrapping_add(1); txlen = __nv; __old }) as isize)) = (0 as u8);
        (*(txbuf).wrapping_offset(({ let __old = txlen; let __nv = (__old).wrapping_add(1); txlen = __nv; __old }) as isize)) = ((((((datalen) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(txbuf).wrapping_offset(({ let __old = txlen; let __nv = (__old).wrapping_add(1); txlen = __nv; __old }) as isize)) = ((((datalen) & ((((255 as i32)) as u32)))) as u8);
        if ((datalen) > ((0 as u32))) {
            txlen = ((txlen).wrapping_add((((3 as i32)) as u32)));
            memcpy(((((((txbuf).wrapping_offset((txlen) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((((writebuf).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((datalen) as u64));
            txlen = ((txlen).wrapping_add(datalen));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                ret = fts_spi_transfer(txbuf, rxbuf, txlen);
                if ((((ret) == ((0 as i32)))) && ((((((((*(rxbuf).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((160 as i32)))) == ((0 as i32))))) {
                    break '__kf_loop_1;
                }
                ret = ((5 as i32)).wrapping_neg();
                udelay((((150 as i32)) as u64));
            }
        }
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:data write(addr:%x) fail,status:%x,ret:%d\n\0".as_ptr()) as *const u8), ((b"fts_spi_write\0".as_ptr()) as *const u8), (((*(writebuf).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(rxbuf).wrapping_offset(((3 as i32)) as isize))) as i32), ret) };
            }
        }
    } // label: err_write
    if ((txlen_need) > ((((256 as i32)) as u32))) {
        kfree(((txbuf) as *const core::ffi::c_void));
        kfree(((rxbuf) as *const core::ffi::c_void));
    }
    udelay((((150 as i32)) as u64));
    mutex_unlock((((&raw mut (*(__loc_ts_data)).bus_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 371
unsafe extern "C" fn fts_spi_read(mut cmd: *mut u8, mut cmdlen: u32, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut txbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rxbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut txlen: u32 = 0 as u32;
    let mut txlen_need: u32 = 0 as u32;
    let mut ctrl: u8 = 0 as u8;
    let mut dp: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_read: {
        ret = (0 as i32);
        i = (0 as i32);
        txbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        rxbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        txlen = (0 as u32);
        txlen_need = ((((datalen).wrapping_add((((6 as i32)) as u32)))).wrapping_add((((*(ts_data)).dummy_byte) as u32)));
        ctrl = (((160 as i32)) as u8);
        dp = (0 as u32);
        if (((((((!(!(cmd).is_null()))) || ((!((cmdlen) != 0))))) || ((!(!(data).is_null()))))) || ((!((datalen) != 0)))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:cmd/cmdlen/data/datalen is invalid\n\0".as_ptr()) as *const u8), ((b"fts_spi_read\0".as_ptr()) as *const u8)) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ts_data)).bus_lock)) as *mut mutex));
        if ((txlen_need) > ((((256 as i32)) as u32))) {
            txbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((txlen_need) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((txlen_need) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if ((txbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:txbuf malloc fail\n\0".as_ptr()) as *const u8), ((b"fts_spi_read\0".as_ptr()) as *const u8)) };
                }
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err_read;
            }
            rxbuf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((txlen_need) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((txlen_need) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
            if ((rxbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:rxbuf malloc fail\n\0".as_ptr()) as *const u8), ((b"fts_spi_read\0".as_ptr()) as *const u8)) };
                }
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err_read;
            }
        } else {
            txbuf = (*(ts_data)).bus_tx_buf;
            rxbuf = (*(ts_data)).bus_rx_buf;
            memset(((txbuf) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
            memset(((rxbuf) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
        }
        (*(txbuf).wrapping_offset(({ let __old = txlen; let __nv = (__old).wrapping_add(1); txlen = __nv; __old }) as isize)) = (*(cmd).wrapping_offset(((0 as i32)) as isize));
        (*(txbuf).wrapping_offset(({ let __old = txlen; let __nv = (__old).wrapping_add(1); txlen = __nv; __old }) as isize)) = ctrl;
        (*(txbuf).wrapping_offset(({ let __old = txlen; let __nv = (__old).wrapping_add(1); txlen = __nv; __old }) as isize)) = ((((((datalen) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(txbuf).wrapping_offset(({ let __old = txlen; let __nv = (__old).wrapping_add(1); txlen = __nv; __old }) as isize)) = ((((datalen) & ((((255 as i32)) as u32)))) as u8);
        dp = ((txlen).wrapping_add((((3 as i32)) as u32)));
        txlen = ((dp).wrapping_add(datalen));
        if (((((ctrl) as i32)) & ((32 as i32)))) != 0 {
            txlen = ((txlen).wrapping_add((((2 as i32)) as u32)));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                ret = fts_spi_transfer(txbuf, rxbuf, txlen);
                if ((((ret) == ((0 as i32)))) && ((((((((*(rxbuf).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((160 as i32)))) == ((0 as i32))))) {
                    memcpy(((data) as *mut core::ffi::c_void), ((((((rxbuf).wrapping_offset((dp) as isize))) as *mut u8)) as *const core::ffi::c_void), ((datalen) as u64));
                    if (((((ctrl) as i32)) & ((32 as i32)))) != 0 {
                        ret = rdata_check(((((rxbuf).wrapping_offset((dp) as isize))) as *mut u8), ((txlen).wrapping_sub(dp)));
                        if ((ret) < ((0 as i32))) {
                            udelay((((150 as i32)) as u64));
                            continue '__kf_loop_1;
                        }
                    }
                    break '__kf_loop_1;
                }
                ret = ((5 as i32)).wrapping_neg();
                udelay((((150 as i32)) as u64));
            }
        }
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:data read(addr:%x) %s,status:%x,ret:%d\n\0".as_ptr()) as *const u8), ((b"fts_spi_read\0".as_ptr()) as *const u8), (((*(cmd).wrapping_offset(((0 as i32)) as isize))) as i32), (if ((i) >= ((3 as i32))) { ((b"crc abnormal\0".as_ptr()) as *mut u8) } else { ((b"fail\0".as_ptr()) as *mut u8) }), (((*(rxbuf).wrapping_offset(((3 as i32)) as isize))) as i32), ret) };
            }
        }
    } // label: err_read
    if ((txlen_need) > ((((256 as i32)) as u32))) {
        kfree(((txbuf) as *const core::ffi::c_void));
        kfree(((rxbuf) as *const core::ffi::c_void));
    }
    udelay((((150 as i32)) as u64));
    mutex_unlock((((&raw mut (*(ts_data)).bus_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 458
unsafe extern "C" fn fts_spi_init(mut __loc_ts_data: *mut fts_ts_data) -> i32 {
    (*(__loc_ts_data)).bus_tx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(__loc_ts_data)).bus_tx_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:failed to allocate memory for bus_tx_buf\n\0".as_ptr()) as *const u8), ((b"fts_spi_init\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(__loc_ts_data)).bus_rx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(__loc_ts_data)).bus_rx_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:failed to allocate memory for bus_rx_buf\n\0".as_ptr()) as *const u8), ((b"fts_spi_init\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(__loc_ts_data)).dummy_byte = (3 as i32);
    return (0 as i32);
}

// source line 478
unsafe extern "C" fn fts_spi_exit(mut __loc_ts_data: *mut fts_ts_data) -> i32 {
    if ((!(__loc_ts_data).is_null()) && (!((*(__loc_ts_data)).bus_tx_buf).is_null())) {
        kfree((((*(__loc_ts_data)).bus_tx_buf) as *const core::ffi::c_void));
        (*(__loc_ts_data)).bus_tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if ((!(__loc_ts_data).is_null()) && (!((*(__loc_ts_data)).bus_rx_buf).is_null())) {
        kfree((((*(__loc_ts_data)).bus_rx_buf) as *const core::ffi::c_void));
        (*(__loc_ts_data)).bus_rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return (0 as i32);
}

// source line 494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_read(mut cmd: *mut u8, mut cmdlen: u32, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((*(ts_data)).bus_type) == ((1 as i32))) {
        ret = fts_i2c_read(cmd, cmdlen, data, datalen);
    } else {
        ret = fts_spi_read(cmd, cmdlen, data, datalen);
    }
    return ret;
}

// source line 506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_write(mut writebuf: *mut u8, mut writelen: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((*(ts_data)).bus_type) == ((1 as i32))) {
        ret = fts_i2c_write(writebuf, writelen);
    } else {
        ret = fts_spi_write(writebuf, writelen);
    }
    return ret;
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_read_reg(mut addr: u8, mut value: *mut u8) -> i32 {
    return fts_read((((&raw mut (addr))) as *mut u8), (((1 as i32)) as u32), value, (((1 as i32)) as u32));
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_write_reg(mut addr: u8, mut value: u8) -> i32 {
    let mut buf: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = addr;
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = value;
    return fts_write((((&raw mut (buf))) as *mut u8), (((2u64)) as u32));
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_bus_init(mut _ts_data: *mut fts_ts_data) -> i32 {
    ts_data = _ts_data;
    if (((*(ts_data)).bus_type) == ((1 as i32))) {
        return fts_i2c_init(ts_data);
    }
    return fts_spi_init(ts_data);
}

// source line 542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_bus_exit(mut __loc_ts_data: *mut fts_ts_data) -> i32 {
    if (((*(__loc_ts_data)).bus_type) == ((1 as i32))) {
        return fts_i2c_exit(__loc_ts_data);
    }
    return fts_spi_exit(__loc_ts_data);
}

