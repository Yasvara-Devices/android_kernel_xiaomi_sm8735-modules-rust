// ===========================================================================
// LAYER 1: Module Core Logic — ce_diag
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_diag.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_diag_read_mem: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_diag_read_mem ; .previous");

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_dump_target_memory(mut scn: *mut hif_softc, mut ramdump_base: *mut core::ffi::c_void, mut address: u32, mut size: u32) {
    let mut loc: u32 = address;
    let mut val: u32 = (0 as u32);
    let mut j: u32 = (0 as u32);
    let mut temp: *mut u8 = ((ramdump_base) as *mut u8);
    if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
        return;
    }
    '__kf_loop_1: while ((j) < (size)) {
        val = ioread32((((((((((*(scn)).mem) as *mut u8).wrapping_offset((loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((j) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        qdf_mem_copy(((temp) as *mut core::ffi::c_void), (((((&raw mut (val))) as *mut u32)) as *const core::ffi::c_void), (((4 as i32)) as u32));
        { let __old = j; let __nv = __old.wrapping_add((((4 as i32)) as u32)); j = __nv; __nv };
        { let __old = temp; let __nv = __old.wrapping_offset(((4 as i32)) as isize); temp = __nv; __nv };
    }
    hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
}

// source line 94
unsafe extern "C" fn get_ce_phy_addr(mut sc: *mut hif_softc, mut address: u32, mut target_type: u32) -> u64 {
    let mut ce_phy_addr: u64 = 0 as u64;
    let mut scn: *mut hif_softc = sc;
    if ((((((target_type) == ((((9 as i32)) as u32)))) || (((target_type) == ((((15 as i32)) as u32)))))) || (((target_type) == ((((17 as i32)) as u32))))) {
        ce_phy_addr = ((((((ioread32(((((((*(sc)).mem) as *mut u8).wrapping_offset(((*((*(sc)).targetdef)).d_WIFICMN_PCIE_BAR_REG_ADDRESS) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) | ((((1048576 as i32)) as u32)))) | (((address) & ((((1048575 as i32)) as u32)))))) as u64);
    } else {
        ce_phy_addr = ((((((((((ioread32(((((((*(sc)).mem) as *mut u8).wrapping_offset(((((*((*(scn)).targetdef)).d_SOC_CORE_BASE_ADDRESS) | ((*((*(scn)).targetdef)).d_CORE_CTRL_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((((2047 as i32)) as u32)))) << (((21 as i32)) as u32))) | ((((1048576 as i32)) as u32)))) | (((address) & ((((1048575 as i32)) as u32)))))) as u64);
    }
    return ce_phy_addr;
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_diag_read_mem(mut hif_ctx: *mut hif_opaque_softc, mut address: u32, mut data: *mut u8, mut nbytes: i32) -> u32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut status: u32 = 0 as u32;
    let mut buf: u64 = 0 as u64;
    let mut completed_nbytes: u32 = 0 as u32;
    let mut orig_nbytes: u32 = 0 as u32;
    let mut remaining_bytes: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut flags: u32 = 0 as u32;
    let mut ce_diag: *mut CE_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
    let mut CE_data: u64 = 0 as u64;
    let mut CE_data_base: u64 = 0 as u64;
    let mut data_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    let mut mux_id: u32 = 0 as u32;
    let mut transaction_id: u32 = 0 as u32;
    let mut ce_phy_addr: u64 = 0 as u64;
    let mut toeplitz_hash_result: u32 = 0 as u32;
    let mut user_flags: u32 = 0 as u32;
    let mut target_type: u32 = 0 as u32;
    let mut boundary_addr: u32 = 0 as u32;
    let mut unused: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__1181: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__1182: u32 = 0 as u32;
    let mut unused__1: u64 = 0 as u64;
    '__lbl_done: {
        scn = ((hif_ctx) as *mut hif_softc);
        hif_state = ((scn) as *mut HIF_CE_state);
        status = (0 as u32);
        CE_data_base = (0 as u64);
        data_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        mux_id = (0 as u32);
        transaction_id = (((65535 as i32)) as u32);
        ce_phy_addr = ((address) as u64);
        user_flags = (0 as u32);
        target_type = (0 as u32);
        boundary_addr = (0 as u32);
        ce_diag = (*(hif_state)).ce_diag;
        if (!(!(ce_diag).is_null())) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DIAG CE not present\0".as_ptr()) as *const u8), ((b"hif_diag_read_mem\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        transaction_id = ((((mux_id) & ((*((*(scn)).hostdef)).d_MUX_ID_MASK))) | (((transaction_id) & ((*((*(scn)).hostdef)).d_TRANSACTION_ID_MASK))));
        target_type = (*(hif_get_target_info_handle(hif_ctx))).target_type;
        if ((((((((target_type) == ((((9 as i32)) as u32)))) || (((target_type) == ((((15 as i32)) as u32)))))) || (((target_type) == ((((7 as i32)) as u32)))))) || (((target_type) == ((((17 as i32)) as u32))))) {
            boundary_addr = (((786432 as i32)) as u32);
        } else {
            boundary_addr = (*((*(scn)).targetdef)).d_DRAM_BASE_ADDRESS;
        }
        if ((address) < (boundary_addr)) {
            if (((((address) & ((((3 as i32)) as u32)))) != 0) || ((((((data) as u64)) & ((((3 as i32)) as u64)))) != 0)) {
                return (((4 as i32)) as u32);
            }
            '__kf_loop_1: while ((((nbytes) >= ((4 as i32)))) && ((((0 as u32)) == ({ let __v: u32 = hif_diag_read_access(hif_ctx, address, ((data) as *mut u32)); status = __v; __v })))) {
                { let __old = nbytes; let __nv = __old.wrapping_sub((((4u64)) as i32)); nbytes = __nv; __nv };
                { let __old = address; let __nv = __old.wrapping_add((((4u64)) as u32)); address = __nv; __nv };
                { let __old = data; let __nv = __old.wrapping_offset(((4u64)) as isize); data = __nv; __nv };
            }
            return status;
        }
        {
            unused = ((scn) as u64);
            unused = unused;
        }
        orig_nbytes = ((nbytes) as u32);
        data_buf = __qdf_mem_alloc_consistent((*(scn)).qdf_dev, (((*((*(scn)).qdf_dev)).dev) as *mut core::ffi::c_void), ((orig_nbytes) as u64), (((&raw mut (CE_data_base))) as *mut u64), ((b"hif_diag_read_mem\0".as_ptr()) as *const u8), (((201 as i32)) as u32));
        if (!(!(data_buf).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_done;
        }
        qdf_mem_zero(data_buf, orig_nbytes);
        remaining_bytes = orig_nbytes;
        CE_data = CE_data_base;
        '__kf_loop_2: while (remaining_bytes) != 0 {
            nbytes = (({ let mut __UNIQUE_ID_x__1181: u32 = remaining_bytes;
let mut __UNIQUE_ID_y__1182: u32 = (2048 as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1181) < (__UNIQUE_ID_y__1182)) { __UNIQUE_ID_x__1181 } else { __UNIQUE_ID_y__1182 }) }) as i32);
            {
                status = ce_recv_buf_enqueue(ce_diag, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), CE_data);
                if ((status) != ((0 as u32))) {
                    break '__lbl_done;
                }
            }
            if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            ce_phy_addr = get_ce_phy_addr(scn, address, target_type);
            if ((hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0)) < ((0 as i32))) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            status = ce_send(ce_diag, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ce_phy_addr, ((nbytes) as u32), transaction_id, (0 as u32), user_flags);
            if ((status) != ((0 as u32))) {
                break '__lbl_done;
            }
            i = (0 as i32);
            '__kf_loop_3: while ((ce_completed_send_next(ce_diag, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void), (((&raw mut (buf))) as *mut u64), (((&raw mut (completed_nbytes))) as *mut u32), (((&raw mut (id))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (toeplitz_hash_result))) as *mut u32))) != ((0 as u32))) {
                qdf_mdelay((1 as i32));
                if (({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) > ((10 as i32))) {
                    status = (((8 as i32)) as u32);
                    break '__lbl_done;
                }
            }
            if ((((nbytes) as u32)) != (completed_nbytes)) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            if ((buf) != (ce_phy_addr)) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            i = (0 as i32);
            '__kf_loop_4: while ((ce_completed_recv_next(ce_diag, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void), (((&raw mut (buf))) as *mut u64), (((&raw mut (completed_nbytes))) as *mut u32), (((&raw mut (id))) as *mut u32), (((&raw mut (flags))) as *mut u32))) != ((0 as u32))) {
                qdf_mdelay((1 as i32));
                if (({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) > ((10 as i32))) {
                    status = (((8 as i32)) as u32);
                    break '__lbl_done;
                }
            }
            if ((((nbytes) as u32)) != (completed_nbytes)) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            if ((buf) != (CE_data)) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            { let __old = remaining_bytes; let __nv = __old.wrapping_sub(((nbytes) as u32)); remaining_bytes = __nv; __nv };
            { let __old = address; let __nv = __old.wrapping_add(((nbytes) as u32)); address = __nv; __nv };
            { let __old = CE_data; let __nv = __old.wrapping_add(((nbytes) as u64)); CE_data = __nv; __nv };
        }
    } // label: done
    {
        unused__1 = ((scn) as u64);
        unused__1 = unused__1;
    }
    if ((status) == ((0 as u32))) {
        qdf_mem_copy(((data) as *mut core::ffi::c_void), ((data_buf) as *const core::ffi::c_void), orig_nbytes);
    } else {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failure (0x%x)\0".as_ptr()) as *const u8), ((b"hif_diag_read_mem\0".as_ptr()) as *const u8), address);
    }
    if !(data_buf).is_null() {
        __qdf_mem_free_consistent((*(scn)).qdf_dev, (((*((*(scn)).qdf_dev)).dev) as *mut core::ffi::c_void), ((orig_nbytes) as u64), data_buf, CE_data_base, (0 as u64));
    }
    return status;
    0 as u32
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_diag_read_access(mut hif_ctx: *mut hif_opaque_softc, mut address: u32, mut data: *mut u32) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if ((address) >= ((*((*(scn)).targetdef)).d_DRAM_BASE_ADDRESS)) {
        return hif_diag_read_mem(hif_ctx, address, ((data) as *mut u8), (((4u64)) as i32));
    } else {
        if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        (*(data)) = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((address) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0)) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        return (0 as u32);
    }
    0 as u32
}

// source line 327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_diag_write_mem(mut hif_ctx: *mut hif_opaque_softc, mut address: u32, mut data: *mut u8, mut nbytes: i32) -> u32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut status: u32 = 0 as u32;
    let mut buf: u64 = 0 as u64;
    let mut completed_nbytes: u32 = 0 as u32;
    let mut orig_nbytes: u32 = 0 as u32;
    let mut remaining_bytes: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut flags: u32 = 0 as u32;
    let mut ce_diag: *mut CE_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
    let mut data_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut CE_data: u64 = 0 as u64;
    let mut CE_data_base: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut mux_id: u32 = 0 as u32;
    let mut transaction_id: u32 = 0 as u32;
    let mut ce_phy_addr: u64 = 0 as u64;
    let mut toeplitz_hash_result: u32 = 0 as u32;
    let mut user_flags: u32 = 0 as u32;
    let mut target_type: u32 = 0 as u32;
    let mut unused: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__1185: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__1186: u32 = 0 as u32;
    let mut unused__1: u64 = 0 as u64;
    '__lbl_done: {
        scn = ((hif_ctx) as *mut hif_softc);
        hif_state = ((hif_ctx) as *mut HIF_CE_state);
        status = (0 as u32);
        data_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        CE_data_base = (0 as u64);
        mux_id = (0 as u32);
        transaction_id = (((65535 as i32)) as u32);
        ce_phy_addr = ((address) as u64);
        user_flags = (0 as u32);
        target_type = (0 as u32);
        ce_diag = (*(hif_state)).ce_diag;
        if (!(!(ce_diag).is_null())) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DIAG CE not present\0".as_ptr()) as *const u8), ((b"hif_diag_write_mem\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        transaction_id = ((((mux_id) & ((*((*(scn)).hostdef)).d_MUX_ID_MASK))) | (((transaction_id) & ((*((*(scn)).hostdef)).d_TRANSACTION_ID_MASK))));
        {
            unused = ((scn) as u64);
            unused = unused;
        }
        orig_nbytes = ((nbytes) as u32);
        data_buf = __qdf_mem_alloc_consistent((*(scn)).qdf_dev, (((*((*(scn)).qdf_dev)).dev) as *mut core::ffi::c_void), ((orig_nbytes) as u64), (((&raw mut (CE_data_base))) as *mut u64), ((b"hif_diag_write_mem\0".as_ptr()) as *const u8), (((373 as i32)) as u32));
        if (!(!(data_buf).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_done;
        }
        qdf_mem_copy(data_buf, ((data) as *const core::ffi::c_void), orig_nbytes);
        qdf_mem_dma_sync_single_for_device((*(scn)).qdf_dev, CE_data_base, ((orig_nbytes) as u64), (((1 as i32)) as u32));
        target_type = (*(hif_get_target_info_handle(hif_ctx))).target_type;
        if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
            status = (((16 as i32)) as u32);
            break '__lbl_done;
        }
        ce_phy_addr = get_ce_phy_addr(scn, address, target_type);
        if ((hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0)) < ((0 as i32))) {
            status = (((16 as i32)) as u32);
            break '__lbl_done;
        }
        remaining_bytes = orig_nbytes;
        CE_data = CE_data_base;
        '__kf_loop_1: while (remaining_bytes) != 0 {
            nbytes = (({ let mut __UNIQUE_ID_x__1185: u32 = remaining_bytes;
let mut __UNIQUE_ID_y__1186: u32 = (2048 as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1185) < (__UNIQUE_ID_y__1186)) { __UNIQUE_ID_x__1185 } else { __UNIQUE_ID_y__1186 }) }) as i32);
            status = ce_recv_buf_enqueue(ce_diag, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ce_phy_addr);
            if ((status) != ((0 as u32))) {
                break '__lbl_done;
            }
            status = ce_send(ce_diag, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), CE_data, ((nbytes) as u32), transaction_id, (0 as u32), user_flags);
            if ((status) != ((0 as u32))) {
                break '__lbl_done;
            }
            i = (0 as i32);
            '__kf_loop_2: while ((ce_completed_send_next(ce_diag, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void), (((&raw mut (buf))) as *mut u64), (((&raw mut (completed_nbytes))) as *mut u32), (((&raw mut (id))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (toeplitz_hash_result))) as *mut u32))) != ((0 as u32))) {
                qdf_mdelay((1 as i32));
                if (({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) > ((10 as i32))) {
                    status = (((8 as i32)) as u32);
                    break '__lbl_done;
                }
            }
            if ((((nbytes) as u32)) != (completed_nbytes)) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            if ((buf) != (CE_data)) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            i = (0 as i32);
            '__kf_loop_3: while ((ce_completed_recv_next(ce_diag, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void), (((&raw mut (buf))) as *mut u64), (((&raw mut (completed_nbytes))) as *mut u32), (((&raw mut (id))) as *mut u32), (((&raw mut (flags))) as *mut u32))) != ((0 as u32))) {
                qdf_mdelay((1 as i32));
                if (({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) > ((10 as i32))) {
                    status = (((8 as i32)) as u32);
                    break '__lbl_done;
                }
            }
            if ((((nbytes) as u32)) != (completed_nbytes)) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            if ((buf) != (ce_phy_addr)) {
                status = (((16 as i32)) as u32);
                break '__lbl_done;
            }
            { let __old = remaining_bytes; let __nv = __old.wrapping_sub(((nbytes) as u32)); remaining_bytes = __nv; __nv };
            { let __old = address; let __nv = __old.wrapping_add(((nbytes) as u32)); address = __nv; __nv };
            { let __old = CE_data; let __nv = __old.wrapping_add(((nbytes) as u64)); CE_data = __nv; __nv };
        }
    } // label: done
    {
        unused__1 = ((scn) as u64);
        unused__1 = unused__1;
    }
    if !(data_buf).is_null() {
        __qdf_mem_free_consistent((*(scn)).qdf_dev, (((*((*(scn)).qdf_dev)).dev) as *mut core::ffi::c_void), ((orig_nbytes) as u64), data_buf, CE_data_base, (0 as u64));
    }
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failure (0x%llx)\0".as_ptr()) as *const u8), ((b"hif_diag_write_mem\0".as_ptr()) as *const u8), ce_phy_addr);
    }
    return status;
    0 as u32
}

// source line 485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_diag_write_access(mut hif_ctx: *mut hif_opaque_softc, mut address: u32, mut data: u32) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if ((address) >= ((*((*(scn)).targetdef)).d_DRAM_BASE_ADDRESS)) {
        let mut data_buf: u32 = data;
        return hif_diag_write_mem(hif_ctx, address, (((((&raw mut (data_buf))) as *mut u32)) as *mut u8), (((4u64)) as i32));
    } else {
        if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        iowrite32(data, ((((((*(scn)).mem) as *mut u8).wrapping_offset((address) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        if ((hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0)) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        return (0 as u32);
    }
    0 as u32
}

