// ===========================================================================
// LAYER 1: Module Core Logic — cam_sensor_spi
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_io/cam_sensor_spi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 10
unsafe extern "C" fn cam_spi_txfr(mut spi: *mut spi_device, mut txbuf: *mut u8, mut rxbuf: *mut u8, mut num_byte: i32) -> i32 {
    let mut txfr: spi_transfer = core::mem::zeroed::<spi_transfer>();
    let mut msg: spi_message = core::mem::zeroed::<spi_message>();
    memset((((((&raw mut (txfr))) as *mut spi_transfer)) as *mut core::ffi::c_void), (0 as i32), (136u64));
    (txfr).tx_buf = ((txbuf) as *const core::ffi::c_void);
    (txfr).rx_buf = ((rxbuf) as *mut core::ffi::c_void);
    (txfr).len = ((num_byte) as u32);
    spi_message_init((((&raw mut (msg))) as *mut spi_message));
    spi_message_add_tail((((&raw mut (txfr))) as *mut spi_transfer), (((&raw mut (msg))) as *mut spi_message));
    return spi_sync(spi, (((&raw mut (msg))) as *mut spi_message));
}

// source line 26
unsafe extern "C" fn cam_spi_txfr_read(mut spi: *mut spi_device, mut txbuf: *mut u8, mut rxbuf: *mut u8, mut txlen: i32, mut rxlen: i32) -> i32 {
    let mut tx: spi_transfer = core::mem::zeroed::<spi_transfer>();
    let mut rx: spi_transfer = core::mem::zeroed::<spi_transfer>();
    let mut m: spi_message = core::mem::zeroed::<spi_message>();
    memset((((((&raw mut (tx))) as *mut spi_transfer)) as *mut core::ffi::c_void), (0 as i32), (136u64));
    memset((((((&raw mut (rx))) as *mut spi_transfer)) as *mut core::ffi::c_void), (0 as i32), (136u64));
    (tx).tx_buf = ((txbuf) as *const core::ffi::c_void);
    (rx).rx_buf = ((rxbuf) as *mut core::ffi::c_void);
    (tx).len = ((txlen) as u32);
    (rx).len = ((rxlen) as u32);
    spi_message_init((((&raw mut (m))) as *mut spi_message));
    spi_message_add_tail((((&raw mut (tx))) as *mut spi_transfer), (((&raw mut (m))) as *mut spi_message));
    spi_message_add_tail((((&raw mut (rx))) as *mut spi_transfer), (((&raw mut (m))) as *mut spi_message));
    return spi_sync(spi, (((&raw mut (m))) as *mut spi_message));
}

// source line 55
unsafe extern "C" fn cam_set_addr(mut addr: u32, mut addr_len: u8, mut addr_type: u32, mut str: *mut u8) {
    if (!((addr_len) != 0)) {
        return;
    }
    if ((addr_type) == ((((1 as i32)) as u32))) {
        (*(str).wrapping_offset(((0 as i32)) as isize)) = ((addr) as u8);
    } else {
        if ((addr_type) == ((((2 as i32)) as u32))) {
            (*(str).wrapping_offset(((0 as i32)) as isize)) = ((((addr) >> (((8 as i32)) as u32))) as u8);
            (*(str).wrapping_offset(((1 as i32)) as isize)) = ((addr) as u8);
        } else {
            if ((addr_type) == ((((3 as i32)) as u32))) {
                (*(str).wrapping_offset(((0 as i32)) as isize)) = ((((addr) >> (((16 as i32)) as u32))) as u8);
                (*(str).wrapping_offset(((1 as i32)) as isize)) = ((((addr) >> (((8 as i32)) as u32))) as u8);
                (*(str).wrapping_offset(((2 as i32)) as isize)) = ((addr) as u8);
            } else {
                (*(str).wrapping_offset(((0 as i32)) as isize)) = ((((addr) >> (((24 as i32)) as u32))) as u8);
                (*(str).wrapping_offset(((1 as i32)) as isize)) = ((((addr) >> (((16 as i32)) as u32))) as u8);
                (*(str).wrapping_offset(((2 as i32)) as isize)) = ((((addr) >> (((8 as i32)) as u32))) as u8);
                (*(str).wrapping_offset(((3 as i32)) as isize)) = ((addr) as u8);
            }
        }
    }
}

// source line 102
unsafe extern "C" fn cam_spi_tx_helper(mut client: *mut camera_io_master, mut inst: *mut cam_camera_spi_inst, mut addr: u32, mut data: *mut u8, mut addr_type: u32, mut num_byte: u32, mut tx: *mut u8, mut rx: *mut u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut spi: *mut spi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spi_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ctx: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut crx: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut hlen: u32 = 0 as u32;
    let mut retries: u8 = 0 as u8;
    let mut txr: u32 = 0 as u32;
    let mut rxr: u32 = 0 as u32;
    let mut vaddr_tx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vaddr_rx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        rc = ((22 as i32)).wrapping_neg();
        spi = (*((*(client)).spi_client)).spi_master;
        dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
        ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        crx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        retries = (*((*(client)).spi_client)).retries;
        txr = (0 as u32);
        rxr = (0 as u32);
        vaddr_tx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        vaddr_rx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        hlen = ((cam_camera_spi_get_hlen(inst)) as u32);
        len = ((hlen).wrapping_add(num_byte));
        dev = (((&raw mut (*(spi)).dev)) as *mut device);
        if (!(!(dev).is_null())) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_tx_helper\0".as_ptr()) as *const u8), (122 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if !(tx).is_null() {
            ctx = tx;
        } else {
            txr = len;
            vaddr_tx = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((txr) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((txr) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
            if (!(!(vaddr_tx).is_null())) {
                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_tx_helper\0".as_ptr()) as *const u8), (133 as i32), ((b"Fail to allocate Memory: len: %u\0".as_ptr()) as *const u8), txr);
 };
                return ((12 as i32)).wrapping_neg();
            }
            ctx = ((vaddr_tx) as *mut u8);
        }
        if (num_byte) != 0 {
            if !(rx).is_null() {
                crx = rx;
            } else {
                rxr = len;
                vaddr_rx = { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((rxr) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((rxr) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } };
                if (!(!(vaddr_rx).is_null())) {
                    if (!(!(tx).is_null())) {
                        kfree(((vaddr_tx) as *const core::ffi::c_void));
                    }
                    { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_tx_helper\0".as_ptr()) as *const u8), (151 as i32), ((b"Fail to allocate memory: len: %u\0".as_ptr()) as *const u8), rxr);
 };
                    return ((12 as i32)).wrapping_neg();
                }
                crx = ((vaddr_rx) as *mut u8);
            }
        } else {
            crx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        (*(ctx).wrapping_offset(((0 as i32)) as isize)) = (*(inst)).opcode;
        cam_set_addr(addr, (*(inst)).addr_len, addr_type, (ctx).wrapping_offset(((1 as i32)) as isize));
        '__kf_loop_1: while ((({ let __v: i32 = cam_spi_txfr(spi, ctx, crx, ((len) as i32)); rc = __v; __v }) != 0) && ((((retries) as i32)) != 0)) {
            { let __old = retries; let __nv = (__old).wrapping_sub(1); retries = __nv; __old };
            msleep((((*((*(client)).spi_client)).retry_delay) as u32));
        }
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_tx_helper\0".as_ptr()) as *const u8), (167 as i32), ((b"failed: spi txfr rc %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_out;
        }
        if ((((!(data).is_null()) && ((num_byte) != 0))) && ((!(!(rx).is_null())))) {
            memcpy(((data) as *mut core::ffi::c_void), (((crx).wrapping_offset((hlen) as isize)) as *const core::ffi::c_void), ((num_byte) as u64));
        }
    } // label: out
    if (!(!(tx).is_null())) {
        kfree(((vaddr_tx) as *const core::ffi::c_void));
        vaddr_tx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (!(!(rx).is_null())) {
        kfree(((vaddr_rx) as *const core::ffi::c_void));
        vaddr_rx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return rc;
    0 as i32
}

// source line 185
unsafe extern "C" fn cam_spi_tx_read(mut client: *mut camera_io_master, mut inst: *mut cam_camera_spi_inst, mut addr: u32, mut data: *mut u8, mut addr_type: u32, mut num_byte: u32, mut tx: *mut u8, mut rx: *mut u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut spi: *mut spi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spi_device);
    let mut ctx: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut crx: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hlen: u32 = 0 as u32;
    let mut retries: u8 = 0 as u8;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        rc = ((22 as i32)).wrapping_neg();
        spi = (*((*(client)).spi_client)).spi_master;
        ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        crx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        retries = (*((*(client)).spi_client)).retries;
        hlen = ((cam_camera_spi_get_hlen(inst)) as u32);
        if !(tx).is_null() {
            ctx = tx;
        } else {
            ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((hlen) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((hlen) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(ctx).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
        }
        if (num_byte) != 0 {
            if !(rx).is_null() {
                crx = rx;
            } else {
                crx = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((num_byte) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((num_byte) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                if (!(!(crx).is_null())) {
                    if (!(!(tx).is_null())) {
                        kfree(((ctx) as *const core::ffi::c_void));
                    }
                    return ((12 as i32)).wrapping_neg();
                }
            }
        } else {
            crx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        (*(ctx).wrapping_offset(((0 as i32)) as isize)) = (*(inst)).opcode;
        cam_set_addr(addr, (*(inst)).addr_len, addr_type, (ctx).wrapping_offset(((1 as i32)) as isize));
        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_tx_read\0".as_ptr()) as *const u8), (223 as i32), ((b"tx(%u): %02x %02x %02x %02x\0".as_ptr()) as *const u8), hlen, (((*(ctx).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(ctx).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(ctx).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(ctx).wrapping_offset(((3 as i32)) as isize))) as i32));
 };
}
 };
        '__kf_loop_1: while ((({ let __v: i32 = cam_spi_txfr_read(spi, ctx, crx, ((hlen) as i32), ((num_byte) as i32)); rc = __v; __v }) != 0) && ((((retries) as i32)) != 0)) {
            { let __old = retries; let __nv = (__old).wrapping_sub(1); retries = __nv; __old };
            msleep((((*((*(client)).spi_client)).retry_delay) as u32));
        }
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_tx_read\0".as_ptr()) as *const u8), (230 as i32), ((b"failed %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_out;
        }
        if ((((!(data).is_null()) && ((num_byte) != 0))) && ((!(!(rx).is_null())))) {
            memcpy(((data) as *mut core::ffi::c_void), ((crx) as *const core::ffi::c_void), ((num_byte) as u64));
        }
    } // label: out
    if (!(!(tx).is_null())) {
        kfree(((ctx) as *const core::ffi::c_void));
    }
    if (!(!(rx).is_null())) {
        kfree(((crx) as *const core::ffi::c_void));
    }
    return rc;
    0 as i32
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_spi_read(mut client: *mut camera_io_master, mut addr: u32, mut data: *mut u32, mut addr_type: u32, mut data_type: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut temp: [u8; 5] = core::mem::zeroed::<[u8; 5]>();
    if ((((((((addr_type) <= ((0 as u32)))) || (((addr_type) >= ((((5 as i32)) as u32)))))) || (((data_type) <= ((0 as u32)))))) || (((data_type) >= ((((5 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_read\0".as_ptr()) as *const u8), (255 as i32), ((b"Failed with addr/data_type verification\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_spi_tx_read(client, (((&raw mut ((*((*(client)).spi_client)).cmd_tbl).read)) as *mut cam_camera_spi_inst), addr, (((((((&raw mut (temp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), addr_type, data_type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_read\0".as_ptr()) as *const u8), (263 as i32), ((b"failed %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    if ((data_type) == ((((1 as i32)) as u32))) {
        (*(data)) = (((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32);
    } else {
        if ((data_type) == ((((2 as i32)) as u32))) {
            (*(data)) = (((((((((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u32);
        } else {
            if ((data_type) == ((((3 as i32)) as u32))) {
                (*(data)) = (((((((((((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) | ((((((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)))) as u32);
            } else {
                (*(data)) = (((((((((((((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)))) as u32);
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_read\0".as_ptr()) as *const u8), (277 as i32), ((b"addr 0x%x, data %u\0".as_ptr()) as *const u8), addr, (*(data)));
 };
}
 };
    return rc;
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_spi_read_seq(mut client: *mut camera_io_master, mut addr: u32, mut data: *mut u8, mut addr_type: u32, mut num_bytes: i32) -> i32 {
    if ((((addr_type) <= ((0 as u32)))) || (((addr_type) >= ((((5 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_read_seq\0".as_ptr()) as *const u8), (287 as i32), ((b"Failed with addr_type verification\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((num_bytes) == ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_read_seq\0".as_ptr()) as *const u8), (292 as i32), ((b"num_byte: 0x%x\0".as_ptr()) as *const u8), num_bytes);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_read_seq\0".as_ptr()) as *const u8), (297 as i32), ((b"Read Seq addr: 0x%x NB:%d\0".as_ptr()) as *const u8), addr, num_bytes);
 };
}
 };
    return cam_spi_tx_helper(client, (((&raw mut ((*((*(client)).spi_client)).cmd_tbl).read_seq)) as *mut cam_camera_spi_inst), addr, data, addr_type, ((num_bytes) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
}

// source line 303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_spi_query_id(mut client: *mut camera_io_master, mut addr: u32, mut addr_type: u32, mut data: *mut u8, mut num_byte: u32) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_query_id\0".as_ptr()) as *const u8), (308 as i32), ((b"SPI Queryid : 0x%x, addr: 0x%x\0".as_ptr()) as *const u8), ((*((*(client)).spi_client)).cmd_tbl).query_id, addr);
 };
}
 };
    return cam_spi_tx_helper(client, (((&raw mut ((*((*(client)).spi_client)).cmd_tbl).query_id)) as *mut cam_camera_spi_inst), addr, data, addr_type, num_byte, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
}

// source line 314
unsafe extern "C" fn cam_spi_read_status_reg(mut client: *mut camera_io_master, mut status: *mut u8, mut addr_type: u32) -> i32 {
    let mut rs: *mut cam_camera_spi_inst = (((&raw mut ((*((*(client)).spi_client)).cmd_tbl).read_status)) as *mut cam_camera_spi_inst);
    if (((((*(rs)).addr_len) as i32)) != ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_read_status_reg\0".as_ptr()) as *const u8), (322 as i32), ((b"not implemented yet\0".as_ptr()) as *const u8));
 };
        return ((6 as i32)).wrapping_neg();
    }
    return cam_spi_tx_helper(client, rs, (0 as u32), status, addr_type, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
}

// source line 329
unsafe extern "C" fn cam_spi_device_busy(mut client: *mut camera_io_master, mut busy: *mut u8, mut addr_type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut st: u8 = (0 as u8);
    rc = cam_spi_read_status_reg(client, (((&raw mut (st))) as *mut u8), addr_type);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_device_busy\0".as_ptr()) as *const u8), (337 as i32), ((b"failed to read status reg\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (*(busy)) = ((((((st) as i32)) & ((((*((*(client)).spi_client)).busy_mask) as i32)))) as u8);
    return (0 as i32);
}

// source line 344
unsafe extern "C" fn cam_spi_wait(mut client: *mut camera_io_master, mut inst: *mut cam_camera_spi_inst, mut addr_type: u32) -> i32 {
    let mut busy: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_wait\0".as_ptr()) as *const u8), (351 as i32), ((b"op 0x%x wait start\0".as_ptr()) as *const u8), (((*(inst)).opcode) as i32));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(inst)).delay_count) as i32)))) { break '__kf_loop_1; }
            rc = cam_spi_device_busy(client, (((&raw mut (busy))) as *mut u8), addr_type);
            if ((rc) < ((0 as i32))) {
                return rc;
            }
            if (!((busy) != 0)) {
                break '__kf_loop_1;
            }
            msleep((((*(inst)).delay_intv) as u32));
            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_wait\0".as_ptr()) as *const u8), (359 as i32), ((b"op 0x%x wait\0".as_ptr()) as *const u8), (((*(inst)).opcode) as i32));
 };
}
 };
        }
    }
    if ((i) > ((((*(inst)).delay_count) as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_wait\0".as_ptr()) as *const u8), (362 as i32), ((b"op %x timed out\0".as_ptr()) as *const u8), (((*(inst)).opcode) as i32));
 };
        return ((110 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_wait\0".as_ptr()) as *const u8), (365 as i32), ((b"op %x finished\0".as_ptr()) as *const u8), (((*(inst)).opcode) as i32));
 };
}
 };
    return (0 as i32);
}

// source line 369
unsafe extern "C" fn cam_spi_write_enable(mut client: *mut camera_io_master, mut addr_type: u32) -> i32 {
    let mut we: *mut cam_camera_spi_inst = (((&raw mut ((*((*(client)).spi_client)).cmd_tbl).write_enable)) as *mut cam_camera_spi_inst);
    let mut rc: i32 = 0 as i32;
    if (((((*(we)).opcode) as i32)) == ((0 as i32))) {
        return (0 as i32);
    }
    if (((((*(we)).addr_len) as i32)) != ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_write_enable\0".as_ptr()) as *const u8), (379 as i32), ((b"not implemented yet\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_spi_tx_helper(client, we, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), addr_type, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_write_enable\0".as_ptr()) as *const u8), (385 as i32), ((b"write enable failed\0".as_ptr()) as *const u8));
 };
    }
    return rc;
}

// source line 402
unsafe extern "C" fn cam_spi_page_program(mut client: *mut camera_io_master, mut addr: u32, mut data: *mut u8, mut addr_type: u32, mut len: u16, mut tx: *mut u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pg: *mut cam_camera_spi_inst = (((&raw mut ((*((*(client)).spi_client)).cmd_tbl).page_program)) as *mut cam_camera_spi_inst);
    let mut spi: *mut spi_device = (*((*(client)).spi_client)).spi_master;
    let mut retries: u8 = (*((*(client)).spi_client)).retries;
    let mut header_len: u8 = (((((((1u64)).wrapping_add((((*(pg)).addr_len) as u64)))).wrapping_add((((*(pg)).dummy_len) as u64)))) as u8);
    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_page_program\0".as_ptr()) as *const u8), (414 as i32), ((b"addr 0x%x, size 0x%x\0".as_ptr()) as *const u8), addr, ((len) as i32));
 };
}
 };
    rc = cam_spi_write_enable(client, addr_type);
    if ((rc) < ((0 as i32))) {
        return rc;
    }
    memset(((tx) as *mut core::ffi::c_void), (0 as i32), ((header_len) as u64));
    (*(tx).wrapping_offset(((0 as i32)) as isize)) = (*(pg)).opcode;
    cam_set_addr(addr, (*(pg)).addr_len, addr_type, (tx).wrapping_offset(((1 as i32)) as isize));
    memcpy((((tx).wrapping_offset((((header_len) as i32)) as isize)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((len) as u64));
    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_page_program\0".as_ptr()) as *const u8), (423 as i32), ((b"tx(%u): %02x %02x %02x %02x\0".as_ptr()) as *const u8), ((len) as i32), (((*(tx).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(tx).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(tx).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(tx).wrapping_offset(((3 as i32)) as isize))) as i32));
 };
}
 };
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            rc = spi_write(spi, ((tx) as *const core::ffi::c_void), ((((((len) as i32)).wrapping_add(((header_len) as i32)))) as u64));
            if (rc) != 0 {
                if ((((retries) as i32)) == ((0 as i32))) {
                    break '__kf_loop_1;
                } else {
                    { let __old = retries; let __nv = (__old).wrapping_sub(1); retries = __nv; __old };
                    cam_spi_wait(client, pg, addr_type);
                    msleep((((*((*(client)).spi_client)).retry_delay) as u32));
                }
            }
        }
        if !((rc) != 0) { break '__kf_loop_1; }
    }
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_page_program\0".as_ptr()) as *const u8), (438 as i32), ((b"failed %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = cam_spi_wait(client, pg, addr_type);
    return rc;
}

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_spi_write(mut client: *mut camera_io_master, mut addr: u32, mut data: u32, mut addr_type: u32, mut data_type: u32) -> i32 {
    let mut pg: *mut cam_camera_spi_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camera_spi_inst);
    let mut header_len: u8 = 0 as u8;
    let mut len: u16 = 0 as u16;
    let mut buf: [u8; 5] = core::mem::zeroed::<[u8; 5]>();
    let mut tx: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_OUT: {
        '__lbl_ERROR: {
            '__lbl_NOMEM: {
                pg = (((&raw mut ((*((*(client)).spi_client)).cmd_tbl).page_program)) as *mut cam_camera_spi_inst);
                header_len = (((((((1u64)).wrapping_add((((*(pg)).addr_len) as u64)))).wrapping_add((((*(pg)).dummy_len) as u64)))) as u8);
                len = (0 as u16);
                rc = ((22 as i32)).wrapping_neg();
                if ((((((((addr_type) <= ((0 as u32)))) || (((addr_type) >= ((((5 as i32)) as u32)))))) || (((data_type) <= ((0 as u32)))))) || (((data_type) >= ((((5 as i32)) as u32))))) {
                    return rc;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_write\0".as_ptr()) as *const u8), (464 as i32), ((b"Data: 0x%x\0".as_ptr()) as *const u8), data);
 };
}
 };
                len = ((((((header_len) as i32)).wrapping_add(((((data_type) as u8)) as i32)))) as u16);
                tx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((len) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((len) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if (!(!(tx).is_null())) {
                    break '__lbl_NOMEM;
                }
                if ((data_type) == ((((1 as i32)) as u32))) {
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((data) as u8);
                    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_write\0".as_ptr()) as *const u8), (472 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
 };
}
 };
                } else {
                    if ((data_type) == ((((2 as i32)) as u32))) {
                        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((data) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((data) & ((((255 as i32)) as u32)))) as u8);
                    } else {
                        if ((data_type) == ((((3 as i32)) as u32))) {
                            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((data) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((data) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((data) & ((((255 as i32)) as u32)))) as u8);
                        } else {
                            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((data) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((data) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((data) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((data) & ((((255 as i32)) as u32)))) as u8);
                        }
                    }
                }
                rc = cam_spi_page_program(client, addr, (((&raw mut (buf))) as *mut u8), addr_type, ((data_type) as u16), tx);
                if ((rc) < ((0 as i32))) {
                    break '__lbl_ERROR;
                }
                break '__lbl_OUT;
            } // label: NOMEM
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_write\0".as_ptr()) as *const u8), (493 as i32), ((b"memory allocation failed\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        } // label: ERROR
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_write\0".as_ptr()) as *const u8), (496 as i32), ((b"error write\0".as_ptr()) as *const u8));
 };
    } // label: OUT
    kfree(((tx) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_spi_write_seq(mut client: *mut camera_io_master, mut addr: u32, mut data: *mut u8, mut addr_type: u32, mut num_byte: u32) -> i32 {
    let mut pg: *mut cam_camera_spi_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camera_spi_inst);
    let mut page_size: u32 = 0 as u32;
    let mut header_len: u8 = 0 as u8;
    let mut len: u16 = 0 as u16;
    let mut cur_len: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    let mut tx: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pdata: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__740: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__741: u32 = 0 as u32;
    '__lbl_OUT: {
        '__lbl_ERROR: {
            '__lbl_NOMEM: {
                pg = (((&raw mut ((*((*(client)).spi_client)).cmd_tbl).page_program)) as *mut cam_camera_spi_inst);
                page_size = (((*((*(client)).spi_client)).page_size) as u32);
                header_len = (((((((1u64)).wrapping_add((((*(pg)).addr_len) as u64)))).wrapping_add((((*(pg)).dummy_len) as u64)))) as u8);
                pdata = data;
                rc = ((22 as i32)).wrapping_neg();
                if ((((addr_type) >= ((((5 as i32)) as u32)))) || (((addr_type) <= ((0 as u32))))) {
                    return rc;
                }
                if (((({ let __a: u32 = addr; let __b: u32 = page_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add(num_byte))) <= (page_size)) {
                    len = ((((((header_len) as u32)).wrapping_add(num_byte))) as u16);
                    tx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((len) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((len) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                    if (!(!(tx).is_null())) {
                        break '__lbl_NOMEM;
                    }
                    rc = cam_spi_page_program(client, addr, data, addr_type, ((num_byte) as u16), tx);
                    if ((rc) < ((0 as i32))) {
                        break '__lbl_ERROR;
                    }
                    break '__lbl_OUT;
                }
                len = ((((((header_len) as u32)).wrapping_add(page_size))) as u16);
                tx = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_noprof(((len) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_noprof(((len) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                if (!(!(tx).is_null())) {
                    break '__lbl_NOMEM;
                }
                '__kf_loop_1: while (num_byte) != 0 {
                    end = { let mut __UNIQUE_ID_x__740: u32 = page_size;
let mut __UNIQUE_ID_y__741: u32 = (({ let __a: u32 = addr; let __b: u32 = page_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add(num_byte));
{
    {
    }
}
(if ((__UNIQUE_ID_x__740) < (__UNIQUE_ID_y__741)) { __UNIQUE_ID_x__740 } else { __UNIQUE_ID_y__741 }) };
                    cur_len = ((end).wrapping_sub({ let __a: u32 = addr; let __b: u32 = page_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
                    { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_write_seq\0".as_ptr()) as *const u8), (539 as i32), ((b"Addr: 0x%x curr_len: 0x%x pgSize: %d\0".as_ptr()) as *const u8), addr, cur_len, page_size);
 };
                    rc = cam_spi_page_program(client, addr, pdata, addr_type, ((cur_len) as u16), tx);
                    if ((rc) < ((0 as i32))) {
                        break '__lbl_ERROR;
                    }
                    { let __old = addr; let __nv = __old.wrapping_add(cur_len); addr = __nv; __nv };
                    { let __old = pdata; let __nv = __old.wrapping_offset((cur_len) as isize); pdata = __nv; __nv };
                    { let __old = num_byte; let __nv = __old.wrapping_sub(cur_len); num_byte = __nv; __nv };
                }
                break '__lbl_OUT;
            } // label: NOMEM
            { {
}
_printk(((b"\x013%s: memory allocation failed\n\0".as_ptr()) as *const u8), ((b"cam_spi_write_seq\0".as_ptr()) as *const u8)) };
            return ((12 as i32)).wrapping_neg();
        } // label: ERROR
        { {
}
_printk(((b"\x013%s: error write\n\0".as_ptr()) as *const u8), ((b"cam_spi_write_seq\0".as_ptr()) as *const u8)) };
    } // label: OUT
    kfree(((tx) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_spi_write_table(mut client: *mut camera_io_master, mut write_setting: *mut cam_sensor_i2c_reg_setting) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = ((14 as i32)).wrapping_neg();
    let mut reg_setting: *mut cam_sensor_i2c_reg_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array);
    if (((!(!(client).is_null()))) || ((!(!(write_setting).is_null())))) {
        return rc;
    }
    if (((((((((*(write_setting)).addr_type) <= ((0 as u32)))) || ((((*(write_setting)).addr_type) >= ((((5 as i32)) as u32)))))) || ((((*(write_setting)).data_type) <= ((0 as u32)))))) || ((((*(write_setting)).data_type) >= ((((5 as i32)) as u32))))) {
        return rc;
    }
    reg_setting = (*(write_setting)).reg_setting;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(write_setting)).size))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_spi_write_table\0".as_ptr()) as *const u8), (578 as i32), ((b"addr %x data %x\0".as_ptr()) as *const u8), (*(reg_setting)).reg_addr, (*(reg_setting)).reg_data);
 };
}
 };
            rc = cam_spi_write(client, (*(reg_setting)).reg_addr, (*(reg_setting)).reg_data, (*(write_setting)).addr_type, (*(write_setting)).data_type);
            if ((rc) < ((0 as i32))) {
                break '__kf_loop_1;
            }
            { let __old = reg_setting; let __nv = (__old).wrapping_offset(1); reg_setting = __nv; __old };
        }
    }
    if (((((*(write_setting)).delay) as i32)) > ((20 as i32))) {
        msleep((((*(write_setting)).delay) as u32));
    } else {
        if ((*(write_setting)).delay) != 0 {
            usleep_range((((((((*(write_setting)).delay) as i32)).wrapping_mul((1000 as i32)))) as u64), (((((((((*(write_setting)).delay) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((1000 as i32)))) as u64));
        }
    }
    return rc;
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_spi_erase(mut client: *mut camera_io_master, mut addr: u32, mut addr_type: u32, mut size: u32) -> i32 {
    let mut se: *mut cam_camera_spi_inst = (((&raw mut ((*((*(client)).spi_client)).cmd_tbl).erase)) as *mut cam_camera_spi_inst);
    let mut rc: i32 = (0 as i32);
    let mut cur: u32 = 0 as u32;
    let mut end: u32 = ((addr).wrapping_add(size));
    let mut erase_size: u32 = (*((*(client)).spi_client)).erase_size;
    end = ((addr).wrapping_add(size));
    {
        cur = { let mut __x: u32 = addr;
((__x).wrapping_sub({ let __a: u32 = __x; let __b: u32 = erase_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cur; let __nv = __old.wrapping_add(erase_size); cur = __nv; __nv }; }
            if !(((cur) < (end))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_erase\0".as_ptr()) as *const u8), (607 as i32), ((b"%s: erasing 0x%x size: %d\n\0".as_ptr()) as *const u8), ((b"cam_spi_erase\0".as_ptr()) as *const u8), cur, erase_size);
 };
            rc = cam_spi_write_enable(client, addr_type);
            if ((rc) < ((0 as i32))) {
                return rc;
            }
            rc = cam_spi_tx_helper(client, se, cur, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), addr_type, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_erase\0".as_ptr()) as *const u8), (614 as i32), ((b"%s: erase failed\n\0".as_ptr()) as *const u8), ((b"cam_spi_erase\0".as_ptr()) as *const u8));
 };
                return rc;
            }
            rc = cam_spi_wait(client, se, addr_type);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_spi_erase\0".as_ptr()) as *const u8), (619 as i32), ((b"%s: erase timedout\n\0".as_ptr()) as *const u8), ((b"cam_spi_erase\0".as_ptr()) as *const u8));
 };
                return rc;
            }
        }
    }
    return rc;
}

