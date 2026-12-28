// ===========================================================================
// LAYER 1: Module Core Logic — nt36xxx_fw_update
// Source: qcom/opensource/touch-drivers/nt36532/nt36xxx_fw_update.c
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
    pub static mut start: i64 = 0 as i64;
    pub static mut end: i64 = 0 as i64;
    #[unsafe(no_mangle)]
    pub static mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    pub static mut fw_need_write_size: u64 = (0 as u64);
    pub static mut fwbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pub static mut bin_map: *mut nvt_ts_bin_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_bin_map);
    pub static mut partition: u32 = (0 as u32);
    pub static ilm_dlm_num: u8 = (((2 as i32)) as u8);
    pub static mut cascade_2nd_header_info: u8 = (0 as u8);
    pub static mut spi_dma_div_cnt_val: u8 = (0 as u8);
}
use __globals::start;
use __globals::end;
pub use __globals::fw_entry;
use __globals::fw_need_write_size;
use __globals::fwbuf;
use __globals::bin_map;
use __globals::partition;
use __globals::ilm_dlm_num;
use __globals::cascade_2nd_header_info;
use __globals::spi_dma_div_cnt_val;

// source line 42
unsafe extern "C" fn nvt_get_fw_need_write_size(mut __loc_fw_entry: *const firmware) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut total_sectors_to_check: i32 = (0 as i32);
    total_sectors_to_check = (({ let __a: u64 = (*(__loc_fw_entry)).size; let __b: u64 = (((4096 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    {
        i = total_sectors_to_check;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) > ((0 as i32)))) { break '__kf_loop_1; }
            if ((strncmp((((((*(__loc_fw_entry)).data).wrapping_offset((((((i).wrapping_mul((4096 as i32)))).wrapping_sub((3 as i32)))) as isize))) as *const u8), ((b"NVT\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                fw_need_write_size = ((((i).wrapping_mul((4096 as i32)))) as u64);
                (0 as i32);
                return (0 as i32);
            }
            if ((strncmp((((((*(__loc_fw_entry)).data).wrapping_offset((((((i).wrapping_mul((4096 as i32)))).wrapping_sub((3 as i32)))) as isize))) as *const u8), ((b"MOD\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                fw_need_write_size = ((((i).wrapping_mul((4096 as i32)))) as u64);
                (0 as i32);
                return (0 as i32);
            }
        }
    }
    {
        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
        let mut local_time: u64 = 0 as u64;
        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: end flag \"NVT\" \"MOD\" not found!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_fw_need_write_size\0".as_ptr()) as *const u8), (73 as i32)) };
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 85
unsafe extern "C" fn nvt_download_init() -> i32 {
    if ((fwbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        fwbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((64514 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((64514 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u8);
        if ((fwbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: kzalloc for fwbuf failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_init\0".as_ptr()) as *const u8), (94 as i32)) };
            }
            return ((12 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 110
unsafe extern "C" fn CheckSum(mut data: *const u8, mut len: u64) -> u32 {
    let mut i: u32 = (0 as u32);
    let mut checksum: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (((len).wrapping_add((((1 as i32)) as u64)))))) { break '__kf_loop_1; }
            { let __old = checksum; let __nv = __old.wrapping_add((((*(data).wrapping_offset((i) as isize))) as u32)); checksum = __nv; __nv };
        }
    }
    { let __old = checksum; let __nv = __old.wrapping_add(((len) as u32)); checksum = __nv; __nv };
    checksum = (((!(checksum))).wrapping_add((((1 as i32)) as u32)));
    return checksum;
}

// source line 124
unsafe extern "C" fn byte_to_word(mut data: *const u8) -> u32 {
    return (((((((((((*(data).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add((((((*(data).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((((*(data).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))).wrapping_add((((((*(data).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
}

// source line 140
unsafe extern "C" fn nvt_bin_header_parser(mut fwdata: *const u8, mut fwsize: u64) -> i32 {
    let mut list: u32 = (0 as u32);
    let mut pos: u32 = (0 as u32);
    let mut __loc_end: u32 = (0 as u32);
    let mut info_sec_num: u8 = (0 as u8);
    let mut ovly_sec_num: u8 = (0 as u8);
    let mut ovly_info: u8 = (0 as u8);
    let mut find_bin_header: u8 = (0 as u8);
    __loc_end = (((((((((((*(fwdata).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add((((((*(fwdata).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((((*(fwdata).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))).wrapping_add((((((*(fwdata).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    pos = (((48 as i32)) as u32);
    '__kf_loop_1: while ((pos) < (__loc_end)) {
        if ((((byte_to_word(((((fwdata).wrapping_offset((((pos).wrapping_add((((4 as i32)) as u32)))) as isize))) as *const u8))) != ((0 as u32)))) && (((byte_to_word(((((fwdata).wrapping_offset((((pos).wrapping_add((((8 as i32)) as u32)))) as isize))) as *const u8))) == ((0 as u32))))) {
            __loc_end = ((pos).wrapping_add((((16 as i32)) as u32)));
            break '__kf_loop_1;
        }
        { let __old = pos; let __nv = __old.wrapping_add((((16 as i32)) as u32)); pos = __nv; __nv };
    }
    pos = (((48 as i32)) as u32);
    '__kf_loop_2: while ((pos) < (__loc_end)) {
        { let __old = info_sec_num; let __nv = (__old).wrapping_add(1); info_sec_num = __nv; __old };
        { let __old = pos; let __nv = __old.wrapping_add((((16 as i32)) as u32)); pos = __nv; __nv };
    }
    cascade_2nd_header_info = (((((((((*(fwdata).wrapping_offset(((32 as i32)) as isize))) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) as u8);
    (0 as i32);
    if (cascade_2nd_header_info) != 0 {
        info_sec_num = ((((((info_sec_num) as i32)).wrapping_add((1 as i32)))) as u8);
        spi_dma_div_cnt_val = (((((((*(fwdata).wrapping_offset(((41 as i32)) as isize))) as i32)) & ((1 as i32)))) as u8);
        __loc_end = ((__loc_end).wrapping_mul((((2 as i32)) as u32)));
    }
    ovly_info = (((((((((*(fwdata).wrapping_offset(((40 as i32)) as isize))) as i32)) & ((16 as i32)))) >> (((4 as i32)) as u32))) as u8);
    ovly_sec_num = (((if (((ovly_info) as i32)) != 0 { (((((*(fwdata).wrapping_offset(((40 as i32)) as isize))) as i32)) & ((15 as i32))) } else { (0 as i32) })) as u8);
    partition = ((((((((ilm_dlm_num) as i32)).wrapping_add(((ovly_sec_num) as i32)))).wrapping_add(((info_sec_num) as i32)))) as u32);
    (0 as i32);
    bin_map = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((((partition).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((28u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((((partition).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((28u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut nvt_ts_bin_map);
    if ((bin_map) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_bin_map))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: kzalloc for bin_map failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_bin_header_parser\0".as_ptr()) as *const u8), (204 as i32)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    {
        list = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = list; let __nv = (__old).wrapping_add(1); list = __nv; __old }; }
            if !(((list) < (partition))) { break '__kf_loop_3; }
            if ((list) < (((ilm_dlm_num) as u32))) {
                ((*(bin_map).wrapping_offset((list) as isize))).BIN_addr = byte_to_word(((((fwdata).wrapping_offset(((((0 as u32)).wrapping_add(((list).wrapping_mul((((12 as i32)) as u32)))))) as isize))) as *const u8));
                ((*(bin_map).wrapping_offset((list) as isize))).SRAM_addr = byte_to_word(((((fwdata).wrapping_offset(((((((4 as i32)) as u32)).wrapping_add(((list).wrapping_mul((((12 as i32)) as u32)))))) as isize))) as *const u8));
                ((*(bin_map).wrapping_offset((list) as isize))).size = byte_to_word(((((fwdata).wrapping_offset(((((((8 as i32)) as u32)).wrapping_add(((list).wrapping_mul((((12 as i32)) as u32)))))) as isize))) as *const u8));
                if ((*(ts)).hw_crc) != 0 {
                    ((*(bin_map).wrapping_offset((list) as isize))).crc = byte_to_word(((((fwdata).wrapping_offset(((((((24 as i32)) as u32)).wrapping_add(((list).wrapping_mul((((4 as i32)) as u32)))))) as isize))) as *const u8));
                } else {
                    if ((((((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr).wrapping_add(((*(bin_map).wrapping_offset((list) as isize))).size))) as u64)) < (fwsize)) {
                        ((*(bin_map).wrapping_offset((list) as isize))).crc = CheckSum(((((fwdata).wrapping_offset((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr) as isize))) as *const u8), ((((*(bin_map).wrapping_offset((list) as isize))).size) as u64));
                    } else {
                        {
                            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                            let mut local_time: u64 = 0 as u64;
                            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: access range (0x%08X to 0x%08X) is larger than bin size!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_bin_header_parser\0".as_ptr()) as *const u8), (234 as i32), ((*(bin_map).wrapping_offset((list) as isize))).BIN_addr, ((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr).wrapping_add(((*(bin_map).wrapping_offset((list) as isize))).size))) };
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                if ((list) == ((0 as u32))) {
                    sprintf((((&raw mut ((*(bin_map).wrapping_offset((list) as isize))).name)) as *mut u8), ((b"ILM\0".as_ptr()) as *const u8));
                } else {
                    if ((list) == ((((1 as i32)) as u32))) {
                        sprintf((((&raw mut ((*(bin_map).wrapping_offset((list) as isize))).name)) as *mut u8), ((b"DLM\0".as_ptr()) as *const u8));
                    }
                }
            }
            if ((((list) >= (((ilm_dlm_num) as u32)))) && (((list) < (((((((ilm_dlm_num) as i32)).wrapping_add(((info_sec_num) as i32)))) as u32))))) {
                if ((((find_bin_header) as i32)) == ((0 as i32))) {
                    pos = (((((48 as i32)) as u32)).wrapping_add((((((16 as i32)) as u32)).wrapping_mul(((list).wrapping_sub(((ilm_dlm_num) as u32)))))));
                } else {
                    if (((((find_bin_header) as i32)) != 0) && ((((cascade_2nd_header_info) as i32)) != 0)) {
                        pos = ((__loc_end).wrapping_sub((((16 as i32)) as u32)));
                    }
                }
                ((*(bin_map).wrapping_offset((list) as isize))).SRAM_addr = byte_to_word(((((fwdata).wrapping_offset((pos) as isize))) as *const u8));
                ((*(bin_map).wrapping_offset((list) as isize))).size = byte_to_word(((((fwdata).wrapping_offset((((pos).wrapping_add((((4 as i32)) as u32)))) as isize))) as *const u8));
                ((*(bin_map).wrapping_offset((list) as isize))).BIN_addr = byte_to_word(((((fwdata).wrapping_offset((((pos).wrapping_add((((8 as i32)) as u32)))) as isize))) as *const u8));
                if ((*(ts)).hw_crc) != 0 {
                    ((*(bin_map).wrapping_offset((list) as isize))).crc = byte_to_word(((((fwdata).wrapping_offset((((pos).wrapping_add((((12 as i32)) as u32)))) as isize))) as *const u8));
                } else {
                    if ((((((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr).wrapping_add(((*(bin_map).wrapping_offset((list) as isize))).size))) as u64)) < (fwsize)) {
                        ((*(bin_map).wrapping_offset((list) as isize))).crc = CheckSum(((((fwdata).wrapping_offset((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr) as isize))) as *const u8), ((((*(bin_map).wrapping_offset((list) as isize))).size) as u64));
                    } else {
                        {
                            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                            let mut local_time: u64 = 0 as u64;
                            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: access range (0x%08X to 0x%08X) is larger than bin size!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_bin_header_parser\0".as_ptr()) as *const u8), (274 as i32), ((*(bin_map).wrapping_offset((list) as isize))).BIN_addr, ((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr).wrapping_add(((*(bin_map).wrapping_offset((list) as isize))).size))) };
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                if ((((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr) < (__loc_end))) && (((((*(bin_map).wrapping_offset((list) as isize))).size) != ((0 as u32))))) {
                    sprintf((((&raw mut ((*(bin_map).wrapping_offset((list) as isize))).name)) as *mut u8), ((b"Header\0".as_ptr()) as *const u8));
                    find_bin_header = (((1 as i32)) as u8);
                } else {
                    sprintf((((&raw mut ((*(bin_map).wrapping_offset((list) as isize))).name)) as *mut u8), ((b"Info-%d\0".as_ptr()) as *const u8), ((list).wrapping_sub(((ilm_dlm_num) as u32))));
                }
            }
            if ((list) >= (((((((ilm_dlm_num) as i32)).wrapping_add(((info_sec_num) as i32)))) as u32))) {
                pos = ((((*(bin_map).wrapping_offset(((1 as i32)) as isize))).BIN_addr).wrapping_add((((((16 as i32)) as u32)).wrapping_mul(((((list).wrapping_sub(((ilm_dlm_num) as u32)))).wrapping_sub(((info_sec_num) as u32)))))));
                ((*(bin_map).wrapping_offset((list) as isize))).SRAM_addr = byte_to_word(((((fwdata).wrapping_offset((pos) as isize))) as *const u8));
                ((*(bin_map).wrapping_offset((list) as isize))).size = byte_to_word(((((fwdata).wrapping_offset((((pos).wrapping_add((((4 as i32)) as u32)))) as isize))) as *const u8));
                ((*(bin_map).wrapping_offset((list) as isize))).BIN_addr = byte_to_word(((((fwdata).wrapping_offset((((pos).wrapping_add((((8 as i32)) as u32)))) as isize))) as *const u8));
                if ((*(ts)).hw_crc) != 0 {
                    ((*(bin_map).wrapping_offset((list) as isize))).crc = byte_to_word(((((fwdata).wrapping_offset((((pos).wrapping_add((((12 as i32)) as u32)))) as isize))) as *const u8));
                } else {
                    if ((((((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr).wrapping_add(((*(bin_map).wrapping_offset((list) as isize))).size))) as u64)) < (fwsize)) {
                        ((*(bin_map).wrapping_offset((list) as isize))).crc = CheckSum(((((fwdata).wrapping_offset((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr) as isize))) as *const u8), ((((*(bin_map).wrapping_offset((list) as isize))).size) as u64));
                    } else {
                        {
                            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                            let mut local_time: u64 = 0 as u64;
                            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: access range (0x%08X to 0x%08X) is larger than bin size!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_bin_header_parser\0".as_ptr()) as *const u8), (314 as i32), ((*(bin_map).wrapping_offset((list) as isize))).BIN_addr, ((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr).wrapping_add(((*(bin_map).wrapping_offset((list) as isize))).size))) };
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                sprintf((((&raw mut ((*(bin_map).wrapping_offset((list) as isize))).name)) as *mut u8), ((b"Overlay-%d\0".as_ptr()) as *const u8), ((((list).wrapping_sub(((ilm_dlm_num) as u32)))).wrapping_sub(((info_sec_num) as u32))));
            }
            if ((((((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr).wrapping_add(((*(bin_map).wrapping_offset((list) as isize))).size))) as u64)) > (fwsize)) {
                {
                    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                    let mut local_time: u64 = 0 as u64;
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: access range (0x%08X to 0x%08X) is larger than bin size!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_bin_header_parser\0".as_ptr()) as *const u8), (326 as i32), ((*(bin_map).wrapping_offset((list) as isize))).BIN_addr, ((((*(bin_map).wrapping_offset((list) as isize))).BIN_addr).wrapping_add(((*(bin_map).wrapping_offset((list) as isize))).size))) };
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 345
unsafe extern "C" fn update_firmware_release() {
    if !(fw_entry).is_null() {
        release_firmware(fw_entry);
    }
    fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
}

// source line 361
unsafe extern "C" fn update_firmware_request(mut filename: *mut u8) -> i32 {
    let mut retry: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    let mut tm__10: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__11: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__12: u64 = 0 as u64;
    let mut tm__13: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__14: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__15: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry = (0 as u8);
                ret = (0 as i32);
                if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (filename)) {
                    return ((2 as i32)).wrapping_neg();
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((1 as i32)) != 0)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                (0 as i32);
                ret = request_firmware((((&raw mut (fw_entry))) as *mut *const firmware), ((filename) as *const u8), (((&raw mut (*((*(ts)).client)).dev)) as *mut device));
                if (ret) != 0 {
                    {
                        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: firmware load failed, ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (375 as i32), ret) };
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (nvt_get_fw_need_write_size(fw_entry)) != 0 {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                        local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: get fw need to write size fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (381 as i32)) };
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((((((*(((*(fw_entry)).data).wrapping_offset((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))) as isize)))) as i32)).wrapping_add((((*(((*(fw_entry)).data).wrapping_offset((((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))).wrapping_add((((1 as i32)) as u64)))) as isize)))) as i32)))) != ((255 as i32))) {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                        local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: bin file FW_VER + FW_VER_BAR should be 0xFF!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (390 as i32)) };
                    }
                    {
                        ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                        local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: FW_VER=0x%02X, FW_VER_BAR=0x%02X\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (393 as i32), (((*(((*(fw_entry)).data).wrapping_offset((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))) as isize)))) as i32), (((*(((*(fw_entry)).data).wrapping_offset((((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))).wrapping_add((((1 as i32)) as u64)))) as isize)))) as i32)) };
                    }
                    ret = ((8 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ret = nvt_bin_header_parser((*(fw_entry)).data, (*(fw_entry)).size);
                if (ret) != 0 {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__11))) as *mut timespec64));
                        local_time__12 = (((((((tv__11).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__12) as i64), (((&raw mut (tm__10))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: bin header parser failed\n\0".as_ptr()) as *const u8), (tm__10).tm_hour, (tm__10).tm_min, (tm__10).tm_sec, { let __a: i64 = (tv__11).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (401 as i32)) };
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                } else {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: invalid
            2 => {
                update_firmware_release();
                if (!(IS_ERR_OR_NULL(((bin_map) as *const core::ffi::c_void)))) {
                    kfree(((bin_map) as *const core::ffi::c_void));
                    bin_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_bin_map);
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: request_fail
            3 => {
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                if core::hint::unlikely(((((retry) as i32)) > ((2 as i32)))) {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__14))) as *mut timespec64));
                        local_time__15 = (((((((tv__14).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__15) as i64), (((&raw mut (tm__13))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, retry=%d\n\0".as_ptr()) as *const u8), (tm__13).tm_hour, (tm__13).tm_min, (tm__13).tm_sec, { let __a: i64 = (tv__14).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (417 as i32), ((retry) as i32)) };
                    }
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            4 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 437
unsafe extern "C" fn nvt_write_sram(mut fwdata: *const u8, mut SRAM_addr: u32, mut size: u32, mut BIN_addr: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    let mut len: u16 = (0 as u16);
    let mut count: i32 = (0 as i32);
    if ({ let __a: u32 = size; let __b: u32 = (((64512 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        count = (((({ let __a: u32 = size; let __b: u32 = (((64512 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32)))) as i32);
    } else {
        count = (({ let __a: u32 = size; let __b: u32 = (((64512 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((count) as u32)))) { break '__kf_loop_1; }
            len = (((if ((size) < ((((64512 as i32)) as u32))) { size } else { (((64512 as i32)) as u32) })) as u16);
            ret = nvt_set_page(SRAM_addr);
            if (ret) != 0 {
                {
                    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                    let mut local_time: u64 = 0 as u64;
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: set page failed, ret = %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_write_sram\0".as_ptr()) as *const u8), (456 as i32), ret) };
                }
                return ret;
            }
            (*(fwbuf).wrapping_offset(((0 as i32)) as isize)) = ((((SRAM_addr) & ((((127 as i32)) as u32)))) as u8);
            memcpy((((fwbuf).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), ((((((fwdata).wrapping_offset((BIN_addr) as isize))) as *const u8)) as *const core::ffi::c_void), ((len) as u64));
            ret = CTP_SPI_WRITE((*(ts)).client, fwbuf, ((((((len) as i32)).wrapping_add((1 as i32)))) as u16));
            if (ret) != 0 {
                {
                    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                    let mut local_time: u64 = 0 as u64;
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: write to sram failed, ret = %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_write_sram\0".as_ptr()) as *const u8), (465 as i32), ret) };
                }
                return ret;
            }
            { let __old = SRAM_addr; let __nv = __old.wrapping_add((((64512 as i32)) as u32)); SRAM_addr = __nv; __nv };
            { let __old = BIN_addr; let __nv = __old.wrapping_add((((64512 as i32)) as u32)); BIN_addr = __nv; __nv };
            { let __old = size; let __nv = __old.wrapping_sub((((64512 as i32)) as u32)); size = __nv; __nv };
        }
    }
    return ret;
}

// source line 485
unsafe extern "C" fn nvt_write_firmware(mut fwdata: *const u8, mut fwsize: u64) -> i32 {
    let mut list: u32 = 0 as u32;
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut BIN_addr: u32 = 0 as u32;
    let mut SRAM_addr: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    '__lbl_out: {
        list = (0 as u32);
        ret = (0 as i32);
        memset(((fwbuf) as *mut core::ffi::c_void), (0 as i32), (((64513 as i32)) as u64));
        {
            list = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = list; let __nv = (__old).wrapping_add(1); list = __nv; __old }; }
                if !(((list) < (partition))) { break '__kf_loop_1; }
                SRAM_addr = ((*(bin_map).wrapping_offset((list) as isize))).SRAM_addr;
                size = ((*(bin_map).wrapping_offset((list) as isize))).size;
                BIN_addr = ((*(bin_map).wrapping_offset((list) as isize))).BIN_addr;
                name = (((&raw mut ((*(bin_map).wrapping_offset((list) as isize))).name)) as *mut u8);
                if ((((((BIN_addr).wrapping_add(size))) as u64)) > (fwsize)) {
                    {
                        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: access range (0x%08X to 0x%08X) is larger than bin size!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_write_firmware\0".as_ptr()) as *const u8), (507 as i32), BIN_addr, ((BIN_addr).wrapping_add(size))) };
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                if (!((size) != 0)) {
                    continue '__kf_loop_1;
                } else {
                    size = ((size).wrapping_add((((1 as i32)) as u32)));
                }
                ret = nvt_write_sram(fwdata, SRAM_addr, size, BIN_addr);
                if (ret) != 0 {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                        local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: sram program failed, ret = %d\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_write_firmware\0".as_ptr()) as *const u8), (521 as i32), ret) };
                    }
                    break '__lbl_out;
                }
            }
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 538
unsafe extern "C" fn nvt_check_fw_checksum() -> i32 {
    let mut fw_checksum: u32 = (0 as u32);
    let mut len: u32 = ((partition).wrapping_mul((((4 as i32)) as u32)));
    let mut list: u32 = (0 as u32);
    let mut ret: i32 = (0 as i32);
    memset(((fwbuf) as *mut core::ffi::c_void), (0 as i32), ((((len).wrapping_add((((1 as i32)) as u32)))) as u64));
    nvt_set_page((*((*(ts)).mmap)).R_ILM_CHECKSUM_ADDR);
    (*(fwbuf).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).R_ILM_CHECKSUM_ADDR) & ((((127 as i32)) as u32)))) as u8);
    ret = CTP_SPI_READ((*(ts)).client, fwbuf, ((((len).wrapping_add((((1 as i32)) as u32)))) as u16));
    if (ret) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Read fw checksum failed\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_fw_checksum\0".as_ptr()) as *const u8), (554 as i32)) };
        }
        return ret;
    }
    {
        list = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = list; let __nv = (__old).wrapping_add(1); list = __nv; __old }; }
            if !(((list) < (partition))) { break '__kf_loop_1; }
            fw_checksum = byte_to_word(((((((fwbuf).wrapping_offset(((((((1 as i32)) as u32)).wrapping_add(((list).wrapping_mul((((4 as i32)) as u32)))))) as isize))) as *mut u8)) as *const u8));
            if (!((((*(bin_map).wrapping_offset((list) as isize))).size) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((*(bin_map).wrapping_offset((list) as isize))).crc) != (fw_checksum)) {
                {
                    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                    let mut local_time: u64 = 0 as u64;
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: [%d] BIN_checksum=0x%08X, FW_checksum=0x%08X\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_fw_checksum\0".as_ptr()) as *const u8), (572 as i32), list, ((*(bin_map).wrapping_offset((list) as isize))).crc, fw_checksum) };
                }
                ret = ((5 as i32)).wrapping_neg();
            }
        }
    }
    return ret;
}

// source line 588
unsafe extern "C" fn nvt_set_bld_crc_bank(mut DES_ADDR: u32, mut SRAM_ADDR: u32, mut LENGTH_ADDR: u32, mut size: u32, mut G_CHECKSUM_ADDR: u32, mut crc: u32) {
    nvt_set_page(DES_ADDR);
    (*(fwbuf).wrapping_offset(((0 as i32)) as isize)) = ((((DES_ADDR) & ((((127 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((1 as i32)) as isize)) = ((((SRAM_ADDR) & ((((255 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((2 as i32)) as isize)) = ((((((SRAM_ADDR) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((3 as i32)) as isize)) = ((((((SRAM_ADDR) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    CTP_SPI_WRITE((*(ts)).client, fwbuf, (((4 as i32)) as u16));
    (*(fwbuf).wrapping_offset(((0 as i32)) as isize)) = ((((LENGTH_ADDR) & ((((127 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((1 as i32)) as isize)) = ((((size) & ((((255 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((2 as i32)) as isize)) = ((((((size) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((3 as i32)) as isize)) = ((((((size) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    if (((((*(ts)).hw_crc) as i32)) == ((1 as i32))) {
        CTP_SPI_WRITE((*(ts)).client, fwbuf, (((3 as i32)) as u16));
    } else {
        if (((((*(ts)).hw_crc) as i32)) >= ((2 as i32))) {
            CTP_SPI_WRITE((*(ts)).client, fwbuf, (((4 as i32)) as u16));
        }
    }
    (*(fwbuf).wrapping_offset(((0 as i32)) as isize)) = ((((G_CHECKSUM_ADDR) & ((((127 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((1 as i32)) as isize)) = ((((crc) & ((((255 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((2 as i32)) as isize)) = ((((((crc) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((3 as i32)) as isize)) = ((((((crc) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(fwbuf).wrapping_offset(((4 as i32)) as isize)) = ((((((crc) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    CTP_SPI_WRITE((*(ts)).client, fwbuf, (((5 as i32)) as u16));
    return;
}

// source line 632
unsafe extern "C" fn nvt_set_bld_hw_crc() {
    nvt_set_bld_crc_bank((*((*(ts)).mmap)).ILM_DES_ADDR, ((*(bin_map).wrapping_offset(((0 as i32)) as isize))).SRAM_addr, (*((*(ts)).mmap)).ILM_LENGTH_ADDR, ((*(bin_map).wrapping_offset(((0 as i32)) as isize))).size, (*((*(ts)).mmap)).G_ILM_CHECKSUM_ADDR, ((*(bin_map).wrapping_offset(((0 as i32)) as isize))).crc);
    nvt_set_bld_crc_bank((*((*(ts)).mmap)).DLM_DES_ADDR, ((*(bin_map).wrapping_offset(((1 as i32)) as isize))).SRAM_addr, (*((*(ts)).mmap)).DLM_LENGTH_ADDR, ((*(bin_map).wrapping_offset(((1 as i32)) as isize))).size, (*((*(ts)).mmap)).G_DLM_CHECKSUM_ADDR, ((*(bin_map).wrapping_offset(((1 as i32)) as isize))).crc);
}

// source line 655
unsafe extern "C" fn nvt_read_bld_hw_crc() {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut g_crc: u32 = (0 as u32);
    let mut r_crc: u32 = (0 as u32);
    if (((((*(ts)).bld_multi_header) as i32)) >= ((1 as i32))) {
        nvt_set_page((*((*(ts)).mmap)).BLD_ILM_DLM_CRC_ADDR);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).BLD_ILM_DLM_CRC_ADDR) & ((((127 as i32)) as u32)))) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
        CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: 0x%02x 0x%02x, crc_done = %d, ilm_crc_flag = %d, dlm_crc_flag = %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_bld_hw_crc\0".as_ptr()) as *const u8), (669 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((3 as i32)) as u32))) & ((1 as i32))), (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32))), (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((5 as i32)) as u32))) & ((1 as i32)))) };
        }
    } else {
        nvt_set_page((*((*(ts)).mmap)).BLD_ILM_DLM_CRC_ADDR);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).BLD_ILM_DLM_CRC_ADDR) & ((((127 as i32)) as u32)))) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: 0x%02x, crc_done = %d, ilm_crc_flag = %d, dlm_crc_flag = %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_bld_hw_crc\0".as_ptr()) as *const u8), (677 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((2 as i32)) as u32))) & ((1 as i32))), (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1 as i32))), (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) };
        }
    }
    nvt_set_page((*((*(ts)).mmap)).G_ILM_CHECKSUM_ADDR);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).G_ILM_CHECKSUM_ADDR) & ((((127 as i32)) as u32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
    CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((5 as i32)) as u16));
    g_crc = (((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    nvt_set_page((*((*(ts)).mmap)).R_ILM_CHECKSUM_ADDR);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).R_ILM_CHECKSUM_ADDR) & ((((127 as i32)) as u32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
    CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((5 as i32)) as u16));
    r_crc = (((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    {
        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
        let mut local_time: u64 = 0 as u64;
        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: ilm: bin crc = 0x%08X, golden = 0x%08X, result = 0x%08X\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_bld_hw_crc\0".as_ptr()) as *const u8), (700 as i32), ((*(bin_map).wrapping_offset(((0 as i32)) as isize))).crc, g_crc, r_crc) };
    }
    nvt_set_page((*((*(ts)).mmap)).G_DLM_CHECKSUM_ADDR);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).G_DLM_CHECKSUM_ADDR) & ((((127 as i32)) as u32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
    CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((5 as i32)) as u16));
    g_crc = (((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    nvt_set_page((*((*(ts)).mmap)).R_DLM_CHECKSUM_ADDR);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).R_DLM_CHECKSUM_ADDR) & ((((127 as i32)) as u32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
    CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((5 as i32)) as u16));
    r_crc = (((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    {
        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
        let mut local_time: u64 = 0 as u64;
        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: dlm: bin crc = 0x%08X, golden = 0x%08X, result = 0x%08X\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_bld_hw_crc\0".as_ptr()) as *const u8), (722 as i32), ((*(bin_map).wrapping_offset(((1 as i32)) as isize))).crc, g_crc, r_crc) };
    }
    return;
}

// source line 727
unsafe extern "C" fn nvt_spi_dma_setup() {
    let mut buf: [u8; 33] = { let mut __init: [u8; 33] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if ((*((*(ts)).mmap)).SPI_DMA_VAL_ADDR) != 0 {
        nvt_set_page(((*(bin_map).wrapping_offset(((1 as i32)) as isize))).SRAM_addr);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((*(bin_map).wrapping_offset(((1 as i32)) as isize))).SRAM_addr) & ((((127 as i32)) as u32)))) as u8);
        CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((33 as i32)) as u16));
        nvt_set_page((*((*(ts)).mmap)).SPI_DMA_VAL_ADDR);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).SPI_DMA_VAL_ADDR) & ((((127 as i32)) as u32)))) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((53 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((50 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((170 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
        CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((5 as i32)) as u16));
        (0 as i32);
    } else {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: spi dma val addr is NULL\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_spi_dma_setup\0".as_ptr()) as *const u8), (746 as i32)) };
        }
    }
}

// source line 758
unsafe extern "C" fn nvt_download_firmware_hw_crc() -> i32 {
    let mut retry: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    let mut tm__10: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__11: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__12: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry = (0 as u8);
                ret = (0 as i32);
                start = ktime_get();
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((1 as i32)) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                nvt_bootloader_reset();
                nvt_set_bld_hw_crc();
                if (cascade_2nd_header_info) != 0 {
                    if (spi_dma_div_cnt_val) != 0 {
                        nvt_spi_dma_setup();
                    }
                    nvt_tx_auto_copy_mode();
                    ret = nvt_write_firmware((*(fw_entry)).data, (*(fw_entry)).size);
                    if (ret) != 0 {
                        {
                            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Write_Firmware failed. (%d)\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_firmware_hw_crc\0".as_ptr()) as *const u8), (784 as i32), ret) };
                        }
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    ret = nvt_wait_auto_copy();
                    if (ret) != 0 {
                        {
                            ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                            local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: wait auto copy failed. (%d)\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_firmware_hw_crc\0".as_ptr()) as *const u8), (790 as i32), ret) };
                        }
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                } else {
                    ret = nvt_write_firmware((*(fw_entry)).data, (*(fw_entry)).size);
                    if (ret) != 0 {
                        {
                            ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                            local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Write_Firmware failed. (%d)\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_firmware_hw_crc\0".as_ptr()) as *const u8), (797 as i32), ret) };
                        }
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                nvt_fw_crc_enable();
                nvt_boot_ready();
                ret = nvt_check_fw_reset_state((((160 as i32)) as u32));
                if (ret) != 0 {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                        local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_check_fw_reset_state failed. (%d)\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_firmware_hw_crc\0".as_ptr()) as *const u8), (810 as i32), ret) };
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                } else {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: fail
            2 => {
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                if core::hint::unlikely(((((retry) as i32)) > ((2 as i32)))) {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__11))) as *mut timespec64));
                        local_time__12 = (((((((tv__11).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__12) as i64), (((&raw mut (tm__10))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, retry=%d\n\0".as_ptr()) as *const u8), (tm__10).tm_hour, (tm__10).tm_min, (tm__10).tm_sec, { let __a: i64 = (tv__11).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_firmware_hw_crc\0".as_ptr()) as *const u8), (819 as i32), ((retry) as i32)) };
                    }
                    nvt_read_bld_hw_crc();
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                end = ktime_get();
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 838
unsafe extern "C" fn nvt_download_firmware() -> i32 {
    let mut retry: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry = (0 as u8);
                ret = (0 as i32);
                start = ktime_get();
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((1 as i32)) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                nvt_eng_reset();
                nvt_bootloader_reset();
                nvt_write_addr((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((96 as i32)) as u32))), (0 as u8));
                ret = nvt_write_firmware((*(fw_entry)).data, (*(fw_entry)).size);
                if (ret) != 0 {
                    {
                        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Write_Firmware failed. (%d)\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_firmware\0".as_ptr()) as *const u8), (869 as i32), ret) };
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                nvt_boot_ready();
                ret = nvt_check_fw_reset_state((((160 as i32)) as u32));
                if (ret) != 0 {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                        local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_check_fw_reset_state failed. (%d)\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_firmware\0".as_ptr()) as *const u8), (878 as i32), ret) };
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ret = nvt_check_fw_checksum();
                if (ret) != 0 {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                        local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: firmware checksum not match, retry=%d\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_firmware\0".as_ptr()) as *const u8), (886 as i32), ((retry) as i32)) };
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                } else {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: fail
            2 => {
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                if core::hint::unlikely(((((retry) as i32)) > ((2 as i32)))) {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                        local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, retry=%d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_download_firmware\0".as_ptr()) as *const u8), (895 as i32), ((retry) as i32)) };
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                end = ktime_get();
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_update_firmware(mut firmware_name: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    let mut tm__10: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__11: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__12: u64 = 0 as u64;
    '__lbl_request_firmware_fail: {
        '__lbl_download_fail: {
            ret = (0 as i32);
            (*(ts)).xm_htc_sw_reset = ((1 as i32)) != 0;
            if (((0 as i32)) == (strcmp(((firmware_name) as *const u8), ((b"novatek_ts_fw.bin\0".as_ptr()) as *const u8)))) {
                if (!(((*(ts)).lcd_id_value) != 0)) {
                    firmware_name = ((b"novatek_nt38771_o10u_fw_csot.bin\0".as_ptr()) as *mut u8);
                } else {
                    firmware_name = ((b"novatek_nt38771_o10u_fw_tm.bin\0".as_ptr()) as *mut u8);
                }
            } else {
                if (((0 as i32)) == (strcmp(((firmware_name) as *const u8), ((b"novatek_ts_mp.bin\0".as_ptr()) as *const u8)))) {
                    if (!(((*(ts)).lcd_id_value) != 0)) {
                        firmware_name = ((b"novatek_nt38771_o10u_mp_csot.bin\0".as_ptr()) as *mut u8);
                    } else {
                        firmware_name = ((b"novatek_nt38771_o10u_mp_tm.bin\0".as_ptr()) as *mut u8);
                    }
                }
            }
            ret = update_firmware_request(firmware_name);
            if (ret) != 0 {
                {
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: [DIS-TF-TOUCH] update_firmware_request failed. (%d)\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_update_firmware\0".as_ptr()) as *const u8), (940 as i32), ret) };
                }
                break '__lbl_request_firmware_fail;
            }
            ret = nvt_download_init();
            if (ret) != 0 {
                {
                    ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                    local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Download Init failed. (%d)\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_update_firmware\0".as_ptr()) as *const u8), (947 as i32), ret) };
                }
                break '__lbl_download_fail;
            }
            if ((*(ts)).hw_crc) != 0 {
                ret = nvt_download_firmware_hw_crc();
            } else {
                ret = nvt_download_firmware();
            }
            if (ret) != 0 {
                {
                    ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                    local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Download Firmware failed. (%d)\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_update_firmware\0".as_ptr()) as *const u8), (957 as i32), ret) };
                }
                break '__lbl_download_fail;
            }
            (0 as i32);
            if ((((((*(ts)).enable_touch_raw) as i32)) != 0) && ((!((*(ts)).xm_htc_polled)))) {
                ret = nvt_get_xm_htc_poll_info();
                if (ret) != 0 {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                        local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_xm_htc_poll_info failed! (%d)\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_update_firmware\0".as_ptr()) as *const u8), (969 as i32), ret) };
                    }
                }
                (*(ts)).xm_htc_polled = ((1 as i32)) != 0;
            }
            ret = nvt_get_fw_info();
            if (ret) != 0 {
                {
                    ktime_get_real_ts64((((&raw mut (tv__11))) as *mut timespec64));
                    local_time__12 = (((((((tv__11).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__12) as i64), (((&raw mut (tm__10))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_fw_info failed. (%d)\n\0".as_ptr()) as *const u8), (tm__10).tm_hour, (tm__10).tm_min, (tm__10).tm_sec, { let __a: i64 = (tv__11).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_update_firmware\0".as_ptr()) as *const u8), (978 as i32), ret) };
                }
            }
        } // label: download_fail
        if (!(IS_ERR_OR_NULL(((bin_map) as *const core::ffi::c_void)))) {
            kfree(((bin_map) as *const core::ffi::c_void));
            bin_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_bin_map);
        }
        update_firmware_release();
    } // label: request_firmware_fail
    (*(ts)).xm_htc_sw_reset = ((0 as i32)) != 0;
    if ((((((ret) == ((0 as i32)))) && ((((*(ts)).ic_state) != ((0 as i32)))))) && ((((*(ts)).ic_state) != ((1 as i32))))) {
        {
        }
        {
        }
        nvt_xm_htc_set_op_mode((((2 as i32)) as i16));
        nvt_xm_htc_set_report_rate((*(ts)).report_rate);
    }
    return ret;
    0 as i32
}

// source line 1011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Boot_Update_Firmware(mut work: *mut work_struct) {
    let mut ret: i32 = (0 as i32);
    static mut retry_count: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
    ret = nvt_update_firmware(((b"novatek_ts_fw.bin\0".as_ptr()) as *mut u8));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    if (((ret) != 0) && (((retry_count) < ((30 as i32))))) {
        { let __old = retry_count; let __nv = (__old).wrapping_add(1); retry_count = __nv; __old };
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: firmware not ready yet, retry %d in 2s\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Boot_Update_Firmware\0".as_ptr()) as *const u8), (1022 as i32), retry_count) };
        }
        queue_delayed_work(nvt_fwu_wq, (((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work), msecs_to_jiffies((((2000 as i32)) as u32)));
    } else {
        if (!((ret) != 0)) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Boot firmware update succeeded!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Boot_Update_Firmware\0".as_ptr()) as *const u8), (1026 as i32)) };
            }
        }
    }
}

