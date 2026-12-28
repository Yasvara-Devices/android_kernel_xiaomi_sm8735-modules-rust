// ===========================================================================
// LAYER 1: Module Core Logic — ftsIO
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsIO.c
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
    pub static mut I2CSAD: [u16; 2] = [0 as u16; 2];
    #[unsafe(no_mangle)]
    pub static mut gClient: [client_info; 2] = [unsafe { core::mem::zeroed() }; 2];
}
use __globals::I2CSAD;
pub use __globals::gClient;

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn openChannel(mut ctl: *mut core::ffi::c_void) -> i32 {
    let mut info: *mut fts_ts_info = ((ctl) as *mut fts_ts_info);
    let mut idx: i32 = (0 as i32);
    if (*(info)).is_primary {
        idx = (0 as i32);
    } else {
        idx = (1 as i32);
    }
    ((*((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((idx) as isize))).irq = (*(info)).irq;
    ((*((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((idx) as isize))).dev = (*(info)).dev;
    ((*((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((idx) as isize))).bus_type = (*(info)).bus_type;
    if (((((*(info)).bus_type) as i32)) == ((24 as i32))) {
        ((*((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((idx) as isize))).client = (((*(info)).i2c_client) as *mut core::ffi::c_void);
        (*((((&raw mut (I2CSAD))) as *mut u16)).wrapping_offset((idx) as isize)) = (*((*(info)).i2c_client)).addr;
        logError((1 as i32), ((b"%s %s: SAD: %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"openChannel\0".as_ptr()) as *const u8), (((*((((&raw mut (I2CSAD))) as *mut u16)).wrapping_offset((idx) as isize))) as i32));
    } else {
        if (((((*(info)).bus_type) as i32)) == ((28 as i32))) {
            ((*((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((idx) as isize))).client = (((*(info)).spi_client) as *mut core::ffi::c_void);
            logError((1 as i32), ((b"%s %s: spi_master: flags = %04X !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"openChannel\0".as_ptr()) as *const u8), (((*((*((*(info)).spi_client)).controller)).flags) as i32));
            logError((1 as i32), ((b"%s %s: spi_device: max_speed = %d chip select = %02X bits_per_words = %d mode = %04X !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"openChannel\0".as_ptr()) as *const u8), (*((*(info)).spi_client)).max_speed_hz, (((&raw mut (*((*(info)).spi_client)).chip_select)) as *mut u8), (((*((*(info)).spi_client)).bits_per_word) as i32), (*((*(info)).spi_client)).mode);
            logError((1 as i32), ((b"%s %s: completed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"openChannel\0".as_ptr()) as *const u8));
        }
    }
    return (0 as i32);
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn changeSAD(mut info: *mut fts_ts_info, mut sad: u8) -> i32 {
    let mut idx: i32 = (0 as i32);
    if (*(info)).is_primary {
        idx = (0 as i32);
    } else {
        idx = (1 as i32);
    }
    (*((((&raw mut (I2CSAD))) as *mut u16)).wrapping_offset((idx) as isize)) = ((sad) as u16);
    return (0 as i32);
}

// source line 128
unsafe extern "C" fn getI2CSAD(mut info: *mut fts_ts_info) -> u16 {
    let mut idx: i32 = (0 as i32);
    if (*(info)).is_primary {
        idx = (0 as i32);
    } else {
        idx = (1 as i32);
    }
    return (*((((&raw mut (I2CSAD))) as *mut u16)).wrapping_offset((idx) as isize));
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getPrimaryDev() -> *mut device {
    let mut info: *mut fts_ts_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_info);
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            info = ((dev_get_drvdata((((*((((((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((i) as isize))) as *mut client_info))).dev) as *const device))) as *mut fts_ts_info);
            if (*(info)).is_primary {
                return (*((((((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((i) as isize))) as *mut client_info))).dev;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getDev(mut info: *mut fts_ts_info) -> *mut device {
    if !(getClient(info)).is_null() {
        return (*(getClient(info))).dev;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getClient(mut info: *mut fts_ts_info) -> *mut client_info {
    let mut idx: i32 = (0 as i32);
    if (*(info)).is_primary {
        idx = (0 as i32);
    } else {
        idx = (1 as i32);
    }
    if ((((((*((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((idx) as isize))).client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) || (((((((((*((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((idx) as isize))).bus_type) as i32)) != ((24 as i32)))) && (((((((*((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((idx) as isize))).bus_type) as i32)) != ((28 as i32))))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info);
    } else {
        return (((((((&raw mut (gClient))) as *mut client_info)).wrapping_offset((idx) as isize))) as *mut client_info);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info)
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn toI2CClient(mut info: *mut fts_ts_info) -> *mut i2c_client {
    if ((!(getClient(info)).is_null()) && ((((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))))) {
        return (((*(getClient(info))).client) as *mut i2c_client);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn toSPIClient(mut info: *mut fts_ts_info) -> *mut spi_device {
    if ((!(getClient(info)).is_null()) && ((((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))))) {
        return (((*(getClient(info))).client) as *mut spi_device);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut spi_device);
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn remap_reg(mut reg: u8, mut bus_type: u16) -> u8 {
    if ((((bus_type) as i32)) != ((24 as i32))) {
        return reg;
    }
    if ((((reg) as i32)) == ((251 as i32))) {
        return (((250 as i32)) as u8);
    }
    if ((((reg) as i32)) == ((250 as i32))) {
        return (((250 as i32)) as u8);
    }
    if ((((reg) as i32)) == ((166 as i32))) {
        return (((166 as i32)) as u8);
    }
    if ((((reg) as i32)) == ((167 as i32))) {
        return (((166 as i32)) as u8);
    }
    if ((((reg) as i32)) == ((169 as i32))) {
        return (((168 as i32)) as u8);
    }
    if ((((reg) as i32)) == ((168 as i32))) {
        return (((168 as i32)) as u8);
    }
    if ((((reg) as i32)) == ((135 as i32))) {
        return (((134 as i32)) as u8);
    }
    return reg;
}

// source line 222
unsafe extern "C" fn remap_dummy_byte(mut dymmy_byte: i32, mut bus_type: u16) -> i32 {
    if ((((bus_type) as i32)) != ((24 as i32))) {
        return dymmy_byte;
    }
    if ((dymmy_byte) == ((1 as i32))) {
        return (0 as i32);
    } else {
        if ((dymmy_byte) == ((1 as i32))) {
            return (0 as i32);
        } else {
            if ((dymmy_byte) == ((1 as i32))) {
                return (0 as i32);
            } else {
                if ((dymmy_byte) == ((1 as i32))) {
                    return (0 as i32);
                }
            }
        }
    }
    return dymmy_byte;
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_read(mut info: *mut fts_ts_info, mut outBuf: *mut u8, mut byteToRead: i32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retry: i32 = (0 as i32);
    let mut rx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut I2CMsg: [i2c_msg; 1] = core::mem::zeroed::<[i2c_msg; 1]>();
    let mut msg: spi_message = core::mem::zeroed::<spi_message>();
    let mut transfer: [spi_transfer; 1] = { let mut __init: [spi_transfer; 1] = core::mem::zeroed();
__init[0].tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init };
    rx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((byteToRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((byteToRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(rx_buf).is_null())) {
        logError((1 as i32), ((b"alloc rx_buf failed\n\0".as_ptr()) as *const u8));
        return (((2147483649 as u32)) as i32);
    }
    if ((getClient(info)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info))) {
        kfree(((rx_buf) as *const core::ffi::c_void));
        return (((2147483653 as u32)) as i32);
    }
    if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = getI2CSAD(info);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = (((1 as i32)) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = ((byteToRead) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = rx_buf;
    } else {
        if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
            spi_message_init((((&raw mut (msg))) as *mut spi_message));
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).len = ((byteToRead) as u32);
            (((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).delay).value = (((10 as i32)) as u16);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).rx_buf = ((rx_buf) as *mut core::ffi::c_void);
            spi_message_add_tail((((((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
        }
    }
    '__kf_loop_1: while ((((retry) < ((3 as i32)))) && (((ret) < ((0 as i32))))) {
        if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
            ret = i2c_transfer((*(toI2CClient(info))).adapter, (((&raw mut (I2CMsg))) as *mut i2c_msg), (1 as i32));
        } else {
            if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
                ret = spi_sync(toSPIClient(info), (((&raw mut (msg))) as *mut spi_message));
            }
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if ((ret) < ((0 as i32))) {
            msleep((((2 as i32)) as u32));
        }
    }
    if ((ret) < ((0 as i32))) {
        kfree(((rx_buf) as *const core::ffi::c_void));
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_read\0".as_ptr()) as *const u8), (((2147483650 as u32)) as i32));
        return (((2147483650 as u32)) as i32);
    }
    memcpy(((outBuf) as *mut core::ffi::c_void), ((rx_buf) as *const core::ffi::c_void), ((byteToRead) as u64));
    kfree(((rx_buf) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_writeRead(mut info: *mut fts_ts_info, mut cmd: *mut u8, mut cmdLength: i32, mut outBuf: *mut u8, mut byteToRead: i32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retry: i32 = (0 as i32);
    let mut tx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut I2CMsg: [i2c_msg; 2] = core::mem::zeroed::<[i2c_msg; 2]>();
    let mut msg: spi_message = core::mem::zeroed::<spi_message>();
    let mut transfer: [spi_transfer; 2] = { let mut __init: [spi_transfer; 2] = core::mem::zeroed();
__init[0].tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init[1].tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init };
    if ((((getClient(info)) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info)))) && ((((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))))) {
        let mut total: i32 = ((cmdLength).wrapping_add(byteToRead));
        if ((total) > ((1088 as i32))) {
            logError((1 as i32), ((b"%s %s: transfer %d exceeds FTS_IO_BUF_SIZE\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeRead\0".as_ptr()) as *const u8), total);
            return (((2147483649 as u32)) as i32);
        }
        mutex_lock((((&raw mut (*(info)).io_lock)) as *mut mutex));
        memset((((*(info)).io_tx) as *mut core::ffi::c_void), (0 as i32), ((total) as u64));
        memcpy((((*(info)).io_tx) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), ((cmdLength) as u64));
        spi_message_init((((&raw mut (msg))) as *mut spi_message));
        ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).len = ((total) as u32);
        ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).tx_buf = (((*(info)).io_tx) as *const core::ffi::c_void);
        ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).rx_buf = (((*(info)).io_rx) as *mut core::ffi::c_void);
        spi_message_add_tail((((((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
        ret = spi_sync(toSPIClient(info), (((&raw mut (msg))) as *mut spi_message));
        if ((ret) >= ((0 as i32))) {
            memcpy(((outBuf) as *mut core::ffi::c_void), ((((*(info)).io_rx).wrapping_offset((cmdLength) as isize)) as *const core::ffi::c_void), ((byteToRead) as u64));
        }
        mutex_unlock((((&raw mut (*(info)).io_lock)) as *mut mutex));
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeRead\0".as_ptr()) as *const u8), (((2147483652 as u32)) as i32));
            return (((2147483652 as u32)) as i32);
        }
        return (0 as i32);
    }
    tx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((cmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((cmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    rx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((byteToRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((byteToRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((!(!(rx_buf).is_null()))) || ((!(!(tx_buf).is_null())))) {
        logError((1 as i32), ((b"alloc tx/rx_buf failed\n\0".as_ptr()) as *const u8));
        return (((2147483649 as u32)) as i32);
    }
    if ((getClient(info)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info))) {
        kfree(((tx_buf) as *const core::ffi::c_void));
        kfree(((rx_buf) as *const core::ffi::c_void));
        return (((2147483653 as u32)) as i32);
    }
    memcpy(((tx_buf) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), ((cmdLength) as u64));
    if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = getI2CSAD(info);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = (0 as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = ((cmdLength) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = tx_buf;
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).addr = getI2CSAD(info);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).flags = (((1 as i32)) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).len = ((byteToRead) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf = rx_buf;
    } else {
        if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
            spi_message_init((((&raw mut (msg))) as *mut spi_message));
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).len = ((cmdLength) as u32);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).tx_buf = ((tx_buf) as *const core::ffi::c_void);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            spi_message_add_tail((((((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((1 as i32)) as isize))).len = ((byteToRead) as u32);
            (((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((1 as i32)) as isize))).delay).value = (((10 as i32)) as u16);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((1 as i32)) as isize))).tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((1 as i32)) as isize))).rx_buf = ((rx_buf) as *mut core::ffi::c_void);
            spi_message_add_tail((((((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((1 as i32)) as isize))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
        }
    }
    '__kf_loop_1: while ((((retry) < ((3 as i32)))) && (((ret) < ((0 as i32))))) {
        if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
            ret = i2c_transfer((*(toI2CClient(info))).adapter, (((&raw mut (I2CMsg))) as *mut i2c_msg), (2 as i32));
        } else {
            if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
                ret = spi_sync(toSPIClient(info), (((&raw mut (msg))) as *mut spi_message));
            }
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if ((ret) < ((0 as i32))) {
            msleep((((2 as i32)) as u32));
        }
    }
    if ((ret) < ((0 as i32))) {
        kfree(((tx_buf) as *const core::ffi::c_void));
        kfree(((rx_buf) as *const core::ffi::c_void));
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeRead\0".as_ptr()) as *const u8), (((2147483652 as u32)) as i32));
        return (((2147483652 as u32)) as i32);
    }
    if !(rx_buf).is_null() {
        memcpy(((outBuf) as *mut core::ffi::c_void), ((rx_buf) as *const core::ffi::c_void), ((byteToRead) as u64));
    }
    kfree(((tx_buf) as *const core::ffi::c_void));
    kfree(((rx_buf) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_write(mut info: *mut fts_ts_info, mut cmd: *mut u8, mut cmdLength: i32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retry: i32 = (0 as i32);
    let mut tx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut I2CMsg: [i2c_msg; 1] = core::mem::zeroed::<[i2c_msg; 1]>();
    let mut msg: spi_message = core::mem::zeroed::<spi_message>();
    let mut transfer: [spi_transfer; 1] = { let mut __init: [spi_transfer; 1] = core::mem::zeroed();
__init[0].tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init };
    tx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((cmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((cmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(tx_buf).is_null())) {
        logError((1 as i32), ((b"alloc tx failed\n\0".as_ptr()) as *const u8));
        return (((2147483649 as u32)) as i32);
    }
    if ((getClient(info)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info))) {
        kfree(((tx_buf) as *const core::ffi::c_void));
        return (((2147483653 as u32)) as i32);
    }
    memcpy(((tx_buf) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), ((cmdLength) as u64));
    if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = getI2CSAD(info);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = (0 as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = ((cmdLength) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = tx_buf;
    } else {
        if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
            spi_message_init((((&raw mut (msg))) as *mut spi_message));
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).len = ((cmdLength) as u32);
            (((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).delay).value = (((10 as i32)) as u16);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).tx_buf = ((tx_buf) as *const core::ffi::c_void);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            spi_message_add_tail((((((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
        }
    }
    '__kf_loop_1: while ((((retry) < ((3 as i32)))) && (((ret) < ((0 as i32))))) {
        if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
            ret = i2c_transfer((*(toI2CClient(info))).adapter, (((&raw mut (I2CMsg))) as *mut i2c_msg), (1 as i32));
        } else {
            if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
                ret = spi_sync(toSPIClient(info), (((&raw mut (msg))) as *mut spi_message));
            }
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if ((ret) < ((0 as i32))) {
            msleep((((2 as i32)) as u32));
        }
    }
    if ((ret) < ((0 as i32))) {
        kfree(((tx_buf) as *const core::ffi::c_void));
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_write\0".as_ptr()) as *const u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    kfree(((tx_buf) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_writeFwCmd(mut info: *mut fts_ts_info, mut cmd: *mut u8, mut cmdLength: i32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut ret2: i32 = ((1 as i32)).wrapping_neg();
    let mut retry: i32 = (0 as i32);
    let mut tx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut I2CMsg: [i2c_msg; 1] = core::mem::zeroed::<[i2c_msg; 1]>();
    let mut msg: spi_message = core::mem::zeroed::<spi_message>();
    let mut transfer: [spi_transfer; 1] = { let mut __init: [spi_transfer; 1] = core::mem::zeroed();
__init[0].tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init };
    tx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((cmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((cmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(tx_buf).is_null())) {
        logError((1 as i32), ((b"alloc tx_buf failed\n\0".as_ptr()) as *const u8));
        return (((2147483649 as u32)) as i32);
    }
    if ((getClient(info)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info))) {
        kfree(((tx_buf) as *const core::ffi::c_void));
        return (((2147483653 as u32)) as i32);
    }
    memcpy(((tx_buf) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), ((cmdLength) as u64));
    if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = getI2CSAD(info);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = (0 as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = ((cmdLength) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = tx_buf;
    } else {
        if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
            spi_message_init((((&raw mut (msg))) as *mut spi_message));
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).len = ((cmdLength) as u32);
            (((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).delay).value = (((10 as i32)) as u16);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).tx_buf = ((tx_buf) as *const core::ffi::c_void);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            spi_message_add_tail((((((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
        }
    }
    resetErrorList();
    '__kf_loop_1: while ((((retry) < ((3 as i32)))) && (((((ret) < ((0 as i32)))) || (((ret2) < ((0 as i32))))))) {
        if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
            ret = i2c_transfer((*(toI2CClient(info))).adapter, (((&raw mut (I2CMsg))) as *mut i2c_msg), (1 as i32));
        } else {
            if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
                ret = spi_sync(toSPIClient(info), (((&raw mut (msg))) as *mut spi_message));
            }
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if ((ret) >= ((0 as i32))) {
            ret2 = checkEcho(info, cmd, cmdLength);
        }
        if ((((ret) < ((0 as i32)))) || (((ret2) < ((0 as i32))))) {
            msleep((((2 as i32)) as u32));
        }
    }
    if ((ret) < ((0 as i32))) {
        kfree(((tx_buf) as *const core::ffi::c_void));
        logError((1 as i32), ((b"%s fts_writeFwCmd: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    if ((ret2) < ((0 as i32))) {
        kfree(((tx_buf) as *const core::ffi::c_void));
        logError((1 as i32), ((b"%s fts_writeFwCmd: check echo ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret2);
        return ret2;
    }
    kfree(((tx_buf) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_writeThenWriteRead(mut info: *mut fts_ts_info, mut writeCmd1: *mut u8, mut writeCmdLength: i32, mut readCmd1: *mut u8, mut readCmdLength: i32, mut outBuf: *mut u8, mut byteToRead: i32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retry: i32 = (0 as i32);
    let mut tx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tx_buf1: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut I2CMsg: [i2c_msg; 3] = core::mem::zeroed::<[i2c_msg; 3]>();
    let mut msg: spi_message = core::mem::zeroed::<spi_message>();
    let mut transfer: [spi_transfer; 3] = { let mut __init: [spi_transfer; 3] = core::mem::zeroed();
__init[0].tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init[1].tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init[2].tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init };
    tx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((writeCmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((writeCmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    tx_buf1 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((readCmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((readCmdLength) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    rx_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((byteToRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((byteToRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((((!(!(tx_buf).is_null()))) || ((!(!(tx_buf1).is_null()))))) || ((!(!(rx_buf).is_null())))) {
        logError((1 as i32), ((b"alloc tx/rx_buf failed\n\0".as_ptr()) as *const u8));
        return (((2147483649 as u32)) as i32);
    }
    if ((getClient(info)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info))) {
        kfree(((tx_buf) as *const core::ffi::c_void));
        kfree(((tx_buf1) as *const core::ffi::c_void));
        kfree(((rx_buf) as *const core::ffi::c_void));
        return (((2147483653 as u32)) as i32);
    }
    memcpy(((tx_buf) as *mut core::ffi::c_void), ((writeCmd1) as *const core::ffi::c_void), ((writeCmdLength) as u64));
    memcpy(((tx_buf1) as *mut core::ffi::c_void), ((readCmd1) as *const core::ffi::c_void), ((readCmdLength) as u64));
    if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = getI2CSAD(info);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = (0 as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = ((writeCmdLength) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = tx_buf;
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).addr = getI2CSAD(info);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).flags = (0 as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).len = ((readCmdLength) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf = tx_buf1;
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((2 as i32)) as isize))).addr = getI2CSAD(info);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((2 as i32)) as isize))).flags = (((1 as i32)) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((2 as i32)) as isize))).len = ((byteToRead) as u16);
        ((*((((&raw mut (I2CMsg))) as *mut i2c_msg)).wrapping_offset(((2 as i32)) as isize))).buf = rx_buf;
    } else {
        if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
            spi_message_init((((&raw mut (msg))) as *mut spi_message));
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).len = ((writeCmdLength) as u32);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).tx_buf = ((tx_buf) as *const core::ffi::c_void);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))).rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            spi_message_add_tail((((((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((0 as i32)) as isize))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((1 as i32)) as isize))).len = ((readCmdLength) as u32);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((1 as i32)) as isize))).tx_buf = ((tx_buf1) as *const core::ffi::c_void);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((1 as i32)) as isize))).rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            spi_message_add_tail((((((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((1 as i32)) as isize))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((2 as i32)) as isize))).len = ((byteToRead) as u32);
            (((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((2 as i32)) as isize))).delay).value = (((10 as i32)) as u16);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((2 as i32)) as isize))).tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
            ((*((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((2 as i32)) as isize))).rx_buf = ((rx_buf) as *mut core::ffi::c_void);
            spi_message_add_tail((((((((&raw mut (transfer))) as *mut spi_transfer)).wrapping_offset(((2 as i32)) as isize))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
        }
    }
    '__kf_loop_1: while ((((retry) < ((3 as i32)))) && (((ret) < ((0 as i32))))) {
        if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
            ret = i2c_transfer((*(toI2CClient(info))).adapter, (((&raw mut (I2CMsg))) as *mut i2c_msg), (3 as i32));
        } else {
            if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
                ret = spi_sync(toSPIClient(info), (((&raw mut (msg))) as *mut spi_message));
            }
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if ((ret) < ((0 as i32))) {
            msleep((((2 as i32)) as u32));
        }
    }
    if ((ret) < ((0 as i32))) {
        kfree(((tx_buf) as *const core::ffi::c_void));
        kfree(((tx_buf1) as *const core::ffi::c_void));
        kfree(((rx_buf) as *const core::ffi::c_void));
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeThenWriteRead\0".as_ptr()) as *const u8), (((2147483652 as u32)) as i32));
        return (((2147483652 as u32)) as i32);
    }
    memcpy(((outBuf) as *mut core::ffi::c_void), ((rx_buf) as *const core::ffi::c_void), ((byteToRead) as u64));
    kfree(((tx_buf) as *const core::ffi::c_void));
    kfree(((tx_buf1) as *const core::ffi::c_void));
    kfree(((rx_buf) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_writeU8UX(mut info: *mut fts_ts_info, mut cmd: u8, mut addrSize: u32, mut address: u64, mut data: *mut u8, mut dataSize: i32) -> i32 {
    let mut finalCmd: [u8; 1040] = core::mem::zeroed::<[u8; 1040]>();
    let mut remaining: i32 = dataSize;
    let mut toWrite: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    cmd = remap_reg(cmd, (*(getClient(info))).bus_type);
    if ((((addrSize) as u64)) <= ((8u64))) {
        '__kf_loop_1: while ((remaining) > ((0 as i32))) {
            if ((remaining) >= ((1024 as i32))) {
                toWrite = (1024 as i32);
                { let __old = remaining; let __nv = __old.wrapping_sub((1024 as i32)); remaining = __nv; __nv };
            } else {
                toWrite = remaining;
                remaining = (0 as i32);
            }
            (*((((&raw mut (finalCmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = cmd;
            logError((0 as i32), ((b"%s %s: addrSize = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeU8UX\0".as_ptr()) as *const u8), addrSize);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (addrSize))) { break '__kf_loop_2; }
                    (*((((&raw mut (finalCmd))) as *mut u8)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)) = ((((((address) >> ((((((((addrSize).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((i) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u32))) & ((((255 as i32)) as u64)))) as u8);
                    logError((1 as i32), ((b"%s %s: cmd[%d] = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeU8UX\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))), (((*((((&raw mut (finalCmd))) as *mut u8)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as i32));
                }
            }
            memcpy((((((((((&raw mut (finalCmd))) as *mut u8)).wrapping_offset((((addrSize).wrapping_add((((1 as i32)) as u32)))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((toWrite) as u64));
            if ((fts_write(info, (((&raw mut (finalCmd))) as *mut u8), (((((((((1 as i32)) as u32)).wrapping_add(addrSize))).wrapping_add(((toWrite) as u32)))) as i32))) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeU8UX\0".as_ptr()) as *const u8), (((2147483651 as u32)) as i32));
                return (((2147483651 as u32)) as i32);
            }
            { let __old = address; let __nv = __old.wrapping_add(((toWrite) as u64)); address = __nv; __nv };
            { let __old = data; let __nv = __old.wrapping_offset((toWrite) as isize); data = __nv; __nv };
        }
    } else {
        logError((1 as i32), ((b"%s %s: address size bigger than max allowed %ld... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeU8UX\0".as_ptr()) as *const u8), (8u64), (((2147483654 as u32)) as i32));
    }
    return (0 as i32);
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_writeReadU8UX(mut info: *mut fts_ts_info, mut cmd: u8, mut addrSize: u32, mut address: u64, mut outBuf: *mut u8, mut byteToRead: i32, mut hasDummyByte: i32) -> i32 {
    let mut finalCmd: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut buff: [u8; 1025] = core::mem::zeroed::<[u8; 1025]>();
    let mut remaining: i32 = byteToRead;
    let mut toRead: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    hasDummyByte = remap_dummy_byte(hasDummyByte, (*(getClient(info))).bus_type);
    cmd = remap_reg(cmd, (*(getClient(info))).bus_type);
    '__kf_loop_1: while ((remaining) > ((0 as i32))) {
        if ((remaining) >= ((1024 as i32))) {
            toRead = (1024 as i32);
            { let __old = remaining; let __nv = __old.wrapping_sub((1024 as i32)); remaining = __nv; __nv };
        } else {
            toRead = remaining;
            remaining = (0 as i32);
        }
        (*((((&raw mut (finalCmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = cmd;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (addrSize))) { break '__kf_loop_2; }
                (*((((&raw mut (finalCmd))) as *mut u8)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)) = ((((((address) >> ((((((((addrSize).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((i) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u32))) & ((((255 as i32)) as u64)))) as u8);
            }
        }
        if ((hasDummyByte) == ((1 as i32))) {
            if ((fts_writeRead(info, (((&raw mut (finalCmd))) as *mut u8), (((((((1 as i32)) as u32)).wrapping_add(addrSize))) as i32), (((&raw mut (buff))) as *mut u8), ((toRead).wrapping_add((1 as i32))))) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: read error... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeReadU8UX\0".as_ptr()) as *const u8), (((2147483652 as u32)) as i32));
                return (((2147483652 as u32)) as i32);
            }
            memcpy(((outBuf) as *mut core::ffi::c_void), ((((((&raw mut (buff))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((toRead) as u64));
        } else {
            if ((fts_writeRead(info, (((&raw mut (finalCmd))) as *mut u8), (((((((1 as i32)) as u32)).wrapping_add(addrSize))) as i32), (((&raw mut (buff))) as *mut u8), toRead)) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: read error... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeReadU8UX\0".as_ptr()) as *const u8), (((2147483652 as u32)) as i32));
                return (((2147483652 as u32)) as i32);
            }
            memcpy(((outBuf) as *mut core::ffi::c_void), (((((&raw mut (buff))) as *mut u8)) as *const core::ffi::c_void), ((toRead) as u64));
        }
        { let __old = address; let __nv = __old.wrapping_add(((toRead) as u64)); address = __nv; __nv };
        { let __old = outBuf; let __nv = __old.wrapping_offset((toRead) as isize); outBuf = __nv; __nv };
    }
    return (0 as i32);
}

// source line 841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_writeU8UXthenWriteU8UX(mut info: *mut fts_ts_info, mut cmd1: u8, mut addrSize1: u32, mut cmd2: u8, mut addrSize2: u32, mut address: u64, mut data: *mut u8, mut dataSize: i32) -> i32 {
    let mut finalCmd1: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut finalCmd2: [u8; 1040] = core::mem::zeroed::<[u8; 1040]>();
    let mut remaining: i32 = dataSize;
    let mut toWrite: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    '__kf_loop_1: while ((remaining) > ((0 as i32))) {
        if ((remaining) >= ((1024 as i32))) {
            toWrite = (1024 as i32);
            { let __old = remaining; let __nv = __old.wrapping_sub((1024 as i32)); remaining = __nv; __nv };
        } else {
            toWrite = remaining;
            remaining = (0 as i32);
        }
        (*((((&raw mut (finalCmd1))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = cmd1;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (addrSize1))) { break '__kf_loop_2; }
                (*((((&raw mut (finalCmd1))) as *mut u8)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)) = ((((((address) >> ((((((((((addrSize1).wrapping_add(addrSize2))).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((i) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u32))) & ((((255 as i32)) as u64)))) as u8);
            }
        }
        (*((((&raw mut (finalCmd2))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = cmd2;
        {
            i = ((addrSize1) as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((addrSize1).wrapping_add(addrSize2))))) { break '__kf_loop_3; }
                (*((((&raw mut (finalCmd2))) as *mut u8)).wrapping_offset((((((((i) as u32)).wrapping_sub(addrSize1))).wrapping_add((((1 as i32)) as u32)))) as isize)) = ((((((address) >> ((((((((((addrSize1).wrapping_add(addrSize2))).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((i) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u32))) & ((((255 as i32)) as u64)))) as u8);
            }
        }
        memcpy((((((((((&raw mut (finalCmd2))) as *mut u8)).wrapping_offset((((addrSize2).wrapping_add((((1 as i32)) as u32)))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((toWrite) as u64));
        if ((fts_write(info, (((&raw mut (finalCmd1))) as *mut u8), (((((((1 as i32)) as u32)).wrapping_add(addrSize1))) as i32))) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: first write error... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeU8UXthenWriteU8UX\0".as_ptr()) as *const u8), (((2147483651 as u32)) as i32));
            return (((2147483651 as u32)) as i32);
        }
        if ((fts_write(info, (((&raw mut (finalCmd2))) as *mut u8), (((((((((1 as i32)) as u32)).wrapping_add(addrSize2))).wrapping_add(((toWrite) as u32)))) as i32))) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: second write error... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeU8UXthenWriteU8UX\0".as_ptr()) as *const u8), (((2147483651 as u32)) as i32));
            return (((2147483651 as u32)) as i32);
        }
        { let __old = address; let __nv = __old.wrapping_add(((toWrite) as u64)); address = __nv; __nv };
        { let __old = data; let __nv = __old.wrapping_offset((toWrite) as isize); data = __nv; __nv };
    }
    return (0 as i32);
}

// source line 919
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_writeU8UXthenWriteReadU8UX(mut info: *mut fts_ts_info, mut cmd1: u8, mut addrSize1: u32, mut cmd2: u8, mut addrSize2: u32, mut address: u64, mut outBuf: *mut u8, mut byteToRead: i32, mut hasDummyByte: i32) -> i32 {
    let mut finalCmd1: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut finalCmd2: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut buff: [u8; 1025] = core::mem::zeroed::<[u8; 1025]>();
    let mut remaining: i32 = byteToRead;
    let mut toRead: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    '__kf_loop_1: while ((remaining) > ((0 as i32))) {
        if ((remaining) >= ((1024 as i32))) {
            toRead = (1024 as i32);
            { let __old = remaining; let __nv = __old.wrapping_sub((1024 as i32)); remaining = __nv; __nv };
        } else {
            toRead = remaining;
            remaining = (0 as i32);
        }
        (*((((&raw mut (finalCmd1))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = cmd1;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (addrSize1))) { break '__kf_loop_2; }
                (*((((&raw mut (finalCmd1))) as *mut u8)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)) = ((((((address) >> ((((((((((addrSize1).wrapping_add(addrSize2))).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((i) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u32))) & ((((255 as i32)) as u64)))) as u8);
            }
        }
        (*((((&raw mut (finalCmd2))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = cmd2;
        {
            i = ((addrSize1) as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((addrSize1).wrapping_add(addrSize2))))) { break '__kf_loop_3; }
                (*((((&raw mut (finalCmd2))) as *mut u8)).wrapping_offset((((((((i) as u32)).wrapping_sub(addrSize1))).wrapping_add((((1 as i32)) as u32)))) as isize)) = ((((((address) >> ((((((((((addrSize1).wrapping_add(addrSize2))).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((i) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u32))) & ((((255 as i32)) as u64)))) as u8);
            }
        }
        if ((fts_write(info, (((&raw mut (finalCmd1))) as *mut u8), (((((((1 as i32)) as u32)).wrapping_add(addrSize1))) as i32))) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: first write error... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeU8UXthenWriteReadU8UX\0".as_ptr()) as *const u8), (((2147483651 as u32)) as i32));
            return (((2147483651 as u32)) as i32);
        }
        if ((hasDummyByte) == ((1 as i32))) {
            if ((fts_writeRead(info, (((&raw mut (finalCmd2))) as *mut u8), (((((((1 as i32)) as u32)).wrapping_add(addrSize2))) as i32), (((&raw mut (buff))) as *mut u8), ((toRead).wrapping_add((1 as i32))))) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: read error... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeU8UXthenWriteReadU8UX\0".as_ptr()) as *const u8), (((2147483652 as u32)) as i32));
                return (((2147483652 as u32)) as i32);
            }
            memcpy(((outBuf) as *mut core::ffi::c_void), ((((((&raw mut (buff))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((toRead) as u64));
        } else {
            if ((fts_writeRead(info, (((&raw mut (finalCmd2))) as *mut u8), (((((((1 as i32)) as u32)).wrapping_add(addrSize2))) as i32), (((&raw mut (buff))) as *mut u8), toRead)) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: read error... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_writeU8UXthenWriteReadU8UX\0".as_ptr()) as *const u8), (((2147483652 as u32)) as i32));
                return (((2147483652 as u32)) as i32);
            }
            memcpy(((outBuf) as *mut core::ffi::c_void), (((((&raw mut (buff))) as *mut u8)) as *const core::ffi::c_void), ((toRead) as u64));
        }
        { let __old = address; let __nv = __old.wrapping_add(((toRead) as u64)); address = __nv; __nv };
        { let __old = outBuf; let __nv = __old.wrapping_offset((toRead) as isize); outBuf = __nv; __nv };
    }
    return (0 as i32);
}

