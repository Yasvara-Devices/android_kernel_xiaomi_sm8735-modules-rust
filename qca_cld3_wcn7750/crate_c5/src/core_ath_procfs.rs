// ===========================================================================
// LAYER 1: Module Core Logic — ath_procfs
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ath_procfs.c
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
    pub static mut proc_file: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut proc_dir: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static athdiag_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(ath_procfs_diag_read);
__init.proc_write = Some(ath_procfs_diag_write);
__init.proc_lseek = Some(default_llseek);
__init } };
}
use __globals::proc_file;
use __globals::proc_dir;
use __globals::athdiag_fops;

// source line 79
unsafe extern "C" fn get_hif_hdl_from_file(mut file: *mut file) -> *mut core::ffi::c_void {
    let mut scn: *mut hif_opaque_softc = ((pde_data(((file_inode(((file) as *const file))) as *const inode))) as *mut hif_opaque_softc);
    return ((scn) as *mut core::ffi::c_void);
}

// source line 87
unsafe extern "C" fn ath_procfs_diag_read_legacy(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut hif_hdl: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rv: i32 = 0 as i32;
    let mut read_buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut offset: u32 = 0 as u32;
    let mut memtype: u32 = 0 as u32;
    let mut tgt_info: *mut hif_target_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_target_info);
    '__lbl_out: {
        read_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        offset = (0 as u32);
        memtype = (0 as u32);
        hif_hdl = get_hif_hdl_from_file(file);
        scn = ((hif_hdl) as *mut hif_softc);
        read_buffer = ((__qdf_mem_malloc(count, ((b"ath_procfs_diag_read_legacy\0".as_ptr()) as *const u8), (((101 as i32)) as u32))) as *mut u8);
        if (!(!(read_buffer).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        __qdf_trace_noop((((61 as i32)) as u32), ((b"rd buff 0x%pK cnt %zu offset 0x%x buf 0x%pK\0".as_ptr()) as *const u8), read_buffer, count, (((*(pos))) as i32), buf);
        tgt_info = hif_get_target_info_handle(((hif_hdl) as *mut hif_opaque_softc));
        if (((((((((*(scn)).bus_type) == ((2 as i32)))) || ((((((*(scn)).bus_type) == ((0 as i32)))) && ((((((((((((((((((((((((((((((((((((((((((*(tgt_info)).target_type) == ((((21 as i32)) as u32)))) || ((((*(tgt_info)).target_type) == ((((23 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((27 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((20 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((24 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((33 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((26 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((32 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((30 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((36 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((39 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((41 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((29 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((35 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((25 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((22 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((31 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((34 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((37 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((42 as i32)) as u32)))))))))) || ((((((*(scn)).bus_type) == ((6 as i32)))) && ((((((*(tgt_info)).target_type) == ((((28 as i32)) as u32)))) || ((((*(tgt_info)).target_type) == ((((40 as i32)) as u32)))))))))) || ((((((*(scn)).bus_type) == ((5 as i32)))) && ((((*(tgt_info)).target_type) == ((((22 as i32)) as u32))))))) {
            memtype = (((((((*(pos))) as u32)) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
            offset = (((((*(pos))) as u32)) & ((((16777215 as i32)) as u32)));
            __qdf_trace_noop((((61 as i32)) as u32), ((b"offset 0x%x memtype 0x%x, datalen %zu\0".as_ptr()) as *const u8), offset, memtype, count);
            rv = pld_athdiag_read((*((*(scn)).qdf_dev)).dev, offset, memtype, ((count) as u32), read_buffer);
            break '__lbl_out;
        }
        if ((((count) == ((((4 as i32)) as u64)))) && ((((((((*(pos))) as u32)) & ((((3 as i32)) as u32)))) == ((0 as u32))))) {
            rv = ((hif_diag_read_access(((hif_hdl) as *mut hif_opaque_softc), (((*(pos))) as u32), ((read_buffer) as *mut u32))) as i32);
        } else {
            rv = ((hif_diag_read_mem(((hif_hdl) as *mut hif_opaque_softc), (((*(pos))) as u32), read_buffer, ((count) as i32))) as i32);
        }
    } // label: out
    if (rv) != 0 {
        __qdf_mem_free(((read_buffer) as *mut core::ffi::c_void));
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    if (copy_to_user(((buf) as *mut core::ffi::c_void), ((read_buffer) as *const core::ffi::c_void), count)) != 0 {
        __qdf_mem_free(((read_buffer) as *mut core::ffi::c_void));
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: copy_to_user error in /proc/%s\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_read_legacy\0".as_ptr()) as *const u8), ((b"athdiagpfs\0".as_ptr()) as *mut u8));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    __qdf_mem_free(((read_buffer) as *mut core::ffi::c_void));
    return ((count) as i64);
    0 as i64
}

// source line 170
unsafe extern "C" fn ath_procfs_diag_write_legacy(mut file: *mut file, mut buf: *const u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut hif_hdl: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rv: i32 = 0 as i32;
    let mut write_buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut offset: u32 = 0 as u32;
    let mut memtype: u32 = 0 as u32;
    let mut tgt_info: *mut hif_target_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_target_info);
    let mut value: u32 = 0 as u32;
    '__lbl_out: {
        write_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        offset = (0 as u32);
        memtype = (0 as u32);
        hif_hdl = get_hif_hdl_from_file(file);
        scn = ((hif_hdl) as *mut hif_softc);
        write_buffer = ((__qdf_mem_malloc(count, ((b"ath_procfs_diag_write_legacy\0".as_ptr()) as *const u8), (((184 as i32)) as u32))) as *mut u8);
        if (!(!(write_buffer).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user(((write_buffer) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            __qdf_mem_free(((write_buffer) as *mut core::ffi::c_void));
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: copy_to_user error in /proc/%s\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_write_legacy\0".as_ptr()) as *const u8), ((b"athdiagpfs\0".as_ptr()) as *mut u8));
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        __qdf_trace_noop((((61 as i32)) as u32), ((b"wr buff 0x%pK buf 0x%pK cnt %zu offset 0x%x value 0x%x\0".as_ptr()) as *const u8), write_buffer, buf, count, (((*(pos))) as i32), (*(((write_buffer) as *mut u32))));
        tgt_info = hif_get_target_info_handle(((hif_hdl) as *mut hif_opaque_softc));
        if (((((((((*(scn)).bus_type) == ((2 as i32)))) || ((((((*(scn)).bus_type) == ((0 as i32)))) && ((((((((((((((((((((((((((((((((((((((((((*(tgt_info)).target_type) == ((((21 as i32)) as u32)))) || ((((*(tgt_info)).target_type) == ((((23 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((27 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((20 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((24 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((33 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((26 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((32 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((30 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((36 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((39 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((41 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((29 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((35 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((25 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((22 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((31 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((34 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((37 as i32)) as u32)))))) || ((((*(tgt_info)).target_type) == ((((42 as i32)) as u32)))))))))) || ((((((*(scn)).bus_type) == ((6 as i32)))) && ((((((*(tgt_info)).target_type) == ((((28 as i32)) as u32)))) || ((((*(tgt_info)).target_type) == ((((40 as i32)) as u32)))))))))) || ((((((*(scn)).bus_type) == ((5 as i32)))) && ((((*(tgt_info)).target_type) == ((((22 as i32)) as u32))))))) {
            memtype = (((((((*(pos))) as u32)) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
            offset = (((((*(pos))) as u32)) & ((((16777215 as i32)) as u32)));
            __qdf_trace_noop((((61 as i32)) as u32), ((b"offset 0x%x memtype 0x%x, datalen %zu\0".as_ptr()) as *const u8), offset, memtype, count);
            rv = pld_athdiag_write((*((*(scn)).qdf_dev)).dev, offset, memtype, ((count) as u32), write_buffer);
            break '__lbl_out;
        }
        if ((((count) == ((((4 as i32)) as u64)))) && ((((((((*(pos))) as u32)) & ((((3 as i32)) as u32)))) == ((0 as u32))))) {
            value = (*(((write_buffer) as *mut u32)));
            rv = ((hif_diag_write_access(((hif_hdl) as *mut hif_opaque_softc), (((*(pos))) as u32), value)) as i32);
        } else {
            rv = ((hif_diag_write_mem(((hif_hdl) as *mut hif_opaque_softc), (((*(pos))) as u32), write_buffer, ((count) as i32))) as i32);
        }
    } // label: out
    __qdf_mem_free(((write_buffer) as *mut core::ffi::c_void));
    if ((rv) == ((0 as i32))) {
        return ((count) as i64);
    } else {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    0 as i64
}

// source line 326
unsafe extern "C" fn ath_procfs_direct_read(mut scn: *mut hif_softc, mut offset: u32, mut buf: *mut u8, mut count: u64) -> i32 {
    return ((5 as i32)).wrapping_neg();
}

// source line 333
unsafe extern "C" fn ath_procfs_direct_write(mut scn: *mut hif_softc, mut offset: u32, mut buf: *mut u8, mut count: u64) -> i32 {
    return ((5 as i32)).wrapping_neg();
}

// source line 341
unsafe extern "C" fn ath_procfs_diag_read_ext(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut op_type: u32, mut memtype: u32, mut offset: u32) -> i64 {
    let mut hif_hdl: *mut core::ffi::c_void = get_hif_hdl_from_file(file);
    let mut rv: i32 = ((22 as i32)).wrapping_neg();
    let mut read_buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut tgt_info: *mut hif_target_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_target_info);
    if (!(!(hif_hdl).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    read_buffer = ((__qdf_mem_malloc(count, ((b"ath_procfs_diag_read_ext\0".as_ptr()) as *const u8), (((356 as i32)) as u32))) as *mut u8);
    if (!(!(read_buffer).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    scn = ((hif_hdl) as *mut hif_softc);
    tgt_info = hif_get_target_info_handle(((hif_hdl) as *mut hif_opaque_softc));
    match (((*(scn)).bus_type) as i128) {
        0 | 6 => '__kf_sw_1: {
            match (((*(tgt_info)).target_type) as i128) {
                23 | 27 | 31 | 37 | 34 | 40 | 42 => '__kf_sw_2: {
                    if ((op_type) == ((((2 as i32)) as u32))) {
                        rv = ath_procfs_direct_read(scn, offset, read_buffer, count);
                    } else {
                        rv = pld_athdiag_read((*((*(scn)).qdf_dev)).dev, offset, memtype, ((count) as u32), read_buffer);
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrecognized target type %d\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_read_ext\0".as_ptr()) as *const u8), (*(tgt_info)).target_type);
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrecognized bus type %d\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_read_ext\0".as_ptr()) as *const u8), (*(scn)).bus_type);
            break '__kf_sw_1;
        },
    }
    if (rv) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to read from target %d\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_read_ext\0".as_ptr()) as *const u8), rv);
    } else {
        rv = ((count) as i32);
        if (copy_to_user(((buf) as *mut core::ffi::c_void), ((read_buffer) as *const core::ffi::c_void), count)) != 0 {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: copy_to_user error in /proc/%s\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_read_ext\0".as_ptr()) as *const u8), ((b"athdiagpfs\0".as_ptr()) as *mut u8));
            rv = ((14 as i32)).wrapping_neg();
        }
    }
    __qdf_mem_free(((read_buffer) as *mut core::ffi::c_void));
    return ((rv) as i64);
}

// source line 411
unsafe extern "C" fn ath_procfs_diag_write_ext(mut file: *mut file, mut buf: *const u8, mut count: u64, mut op_type: u32, mut memtype: u32, mut offset: u32) -> i64 {
    let mut hif_hdl: *mut core::ffi::c_void = get_hif_hdl_from_file(file);
    let mut rv: i32 = ((22 as i32)).wrapping_neg();
    let mut write_buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut tgt_info: *mut hif_target_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_target_info);
    if (!(!(hif_hdl).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    scn = ((hif_hdl) as *mut hif_softc);
    write_buffer = ((__qdf_mem_malloc(count, ((b"ath_procfs_diag_write_ext\0".as_ptr()) as *const u8), (((429 as i32)) as u32))) as *mut u8);
    if (!(!(write_buffer).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user(((write_buffer) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        __qdf_mem_free(((write_buffer) as *mut core::ffi::c_void));
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: copy_to_user error in /proc/%s\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_write_ext\0".as_ptr()) as *const u8), ((b"athdiagpfs\0".as_ptr()) as *mut u8));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    tgt_info = hif_get_target_info_handle(((hif_hdl) as *mut hif_opaque_softc));
    match (((*(scn)).bus_type) as i128) {
        0 | 6 => '__kf_sw_1: {
            match (((*(tgt_info)).target_type) as i128) {
                23 | 27 | 31 | 34 | 37 | 40 | 42 => '__kf_sw_2: {
                    if ((op_type) == ((((2 as i32)) as u32))) {
                        rv = ath_procfs_direct_write(scn, offset, write_buffer, count);
                    } else {
                        rv = pld_athdiag_write((*((*(scn)).qdf_dev)).dev, offset, memtype, ((count) as u32), write_buffer);
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrecognized target type %d\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_write_ext\0".as_ptr()) as *const u8), (*(tgt_info)).target_type);
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrecognized bus type %d\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_write_ext\0".as_ptr()) as *const u8), (*(scn)).bus_type);
            break '__kf_sw_1;
        },
    }
    __qdf_mem_free(((write_buffer) as *mut core::ffi::c_void));
    return (((if ((rv) == ((0 as i32))) { count } else { ((((5 as i32)).wrapping_neg()) as u64) })) as i64);
}

// source line 480
unsafe extern "C" fn get_fields_from_pos(mut pos: i64, mut op_type: *mut u32, mut memtype: *mut u32, mut offset: *mut u32) {
    (*(op_type)) = ((((((((pos) >> (((60 as i32)) as u32))) as u64)) & ((15 as u64)))) as u32);
    (*(memtype)) = ((((((((pos) >> (((52 as i32)) as u32))) as u64)) & ((255 as u64)))) as u32);
    (*(offset)) = ((((((pos) as u64)) & ((4294967295 as u64)))) as u32);
}

// source line 493
unsafe extern "C" fn ath_procfs_diag_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut hif_hdl: *mut core::ffi::c_void = get_hif_hdl_from_file(file);
    let mut rv: i32 = ((22 as i32)).wrapping_neg();
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut offset: u32 = 0 as u32;
    let mut memtype: u32 = 0 as u32;
    let mut op_type: u32 = 0 as u32;
    if (!(!(hif_hdl).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    get_fields_from_pos((*(pos)), (((&raw mut (op_type))) as *mut u32), (((&raw mut (memtype))) as *mut u32), (((&raw mut (offset))) as *mut u32));
    scn = ((hif_hdl) as *mut hif_softc);
    if (((((*(scn)).bus_ops).hif_addr_in_boundary).unwrap_unchecked())(scn, offset)) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((offset) & ((((3 as i32)) as u32)))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop((((61 as i32)) as u32), ((b"rd cnt %zu offset 0x%x op_type %d type %d pos %llx\0".as_ptr()) as *const u8), count, offset, op_type, memtype, (*(pos)));
    match ((op_type) as i128) {
        0 => '__kf_sw_1: {
            rv = ((ath_procfs_diag_read_legacy(file, buf, count, pos)) as i32);
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            rv = ((ath_procfs_diag_read_ext(file, buf, count, op_type, memtype, offset)) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrecognized op type %d\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_read\0".as_ptr()) as *const u8), op_type);
            break '__kf_sw_1;
        },
    }
    return ((rv) as i64);
}

// source line 534
unsafe extern "C" fn ath_procfs_diag_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut hif_hdl: *mut core::ffi::c_void = get_hif_hdl_from_file(file);
    let mut rv: i32 = ((22 as i32)).wrapping_neg();
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut offset: u32 = 0 as u32;
    let mut memtype: u32 = 0 as u32;
    let mut op_type: u32 = 0 as u32;
    if (!(!(hif_hdl).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    get_fields_from_pos((*(pos)), (((&raw mut (op_type))) as *mut u32), (((&raw mut (memtype))) as *mut u32), (((&raw mut (offset))) as *mut u32));
    scn = ((hif_hdl) as *mut hif_softc);
    if (((((*(scn)).bus_ops).hif_addr_in_boundary).unwrap_unchecked())(scn, offset)) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((offset) & ((((3 as i32)) as u32)))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop((((61 as i32)) as u32), ((b"wr cnt %zu offset 0x%x op_type %d mem_type %d\0".as_ptr()) as *const u8), count, offset, op_type, memtype);
    match ((op_type) as i128) {
        0 => '__kf_sw_1: {
            rv = ((ath_procfs_diag_write_legacy(file, buf, count, pos)) as i32);
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            rv = ((ath_procfs_diag_write_ext(file, buf, count, op_type, memtype, offset)) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrecognized op type %d\0".as_ptr()) as *const u8), ((b"ath_procfs_diag_write\0".as_ptr()) as *const u8), op_type);
            break '__kf_sw_1;
        },
    }
    return ((rv) as i64);
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn athdiag_procfs_init(mut scn: *mut core::ffi::c_void) -> i32 {
    proc_dir = proc_mkdir(((b"cldwcn7750\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    if (!(!(proc_dir).is_null())) {
        remove_proc_entry(((b"cldwcn7750\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not initialize /proc/%s\0".as_ptr()) as *const u8), ((b"athdiag_procfs_init\0".as_ptr()) as *const u8), ((b"cldwcn7750\0".as_ptr()) as *mut u8));
        return ((12 as i32)).wrapping_neg();
    }
    proc_file = proc_create_data(((b"athdiagpfs\0".as_ptr()) as *const u8), (((384 as i32)) as u16), proc_dir, (((&raw const (athdiag_fops))) as *const proc_ops), scn);
    if (!(!(proc_file).is_null())) {
        remove_proc_entry(((b"athdiagpfs\0".as_ptr()) as *const u8), proc_dir);
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not initialize /proc/%s\0".as_ptr()) as *const u8), ((b"athdiag_procfs_init\0".as_ptr()) as *const u8), ((b"athdiagpfs\0".as_ptr()) as *mut u8));
        return ((12 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((61 as i32)) as u32), ((b"/proc/%s/%s created\0".as_ptr()) as *const u8), ((b"cldwcn7750\0".as_ptr()) as *mut u8), ((b"athdiagpfs\0".as_ptr()) as *mut u8));
    return (0 as i32);
}

// source line 618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn athdiag_procfs_remove() {
    if !(proc_dir).is_null() {
        remove_proc_entry(((b"athdiagpfs\0".as_ptr()) as *const u8), proc_dir);
        __qdf_trace_noop((((61 as i32)) as u32), ((b"/proc/%s/%s removed\0".as_ptr()) as *const u8), ((b"cldwcn7750\0".as_ptr()) as *mut u8), ((b"athdiagpfs\0".as_ptr()) as *mut u8));
        remove_proc_entry(((b"cldwcn7750\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        __qdf_trace_noop((((61 as i32)) as u32), ((b"/proc/%s removed\0".as_ptr()) as *const u8), ((b"cldwcn7750\0".as_ptr()) as *mut u8));
        proc_dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    }
}

