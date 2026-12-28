// ===========================================================================
// LAYER 1: Module Core Logic — adreno_debugfs
// Source: qcom/opensource/graphics-kernel/adreno_debugfs.c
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
    pub static _isdb_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_isdb_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _ctxt_record_size_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_ctxt_record_size_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _lm_limit_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_lm_limit_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _lm_threshold_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_lm_threshold_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _active_count_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_active_count_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _coop_reset_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_coop_reset_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _gpu_client_pf_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_gpu_client_pf_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static ctx_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(ctx_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(ctx_release);
__init } };
    pub static _sid0_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_sid0_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _sid1_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_sid1_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _sid2_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_sid2_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _bcl_throttle_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_bcl_throttle_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static skipsaverestore_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(skipsaverestore_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static usesgmem_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(usesgmem_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static preempt_level_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(preempt_level_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static warmboot_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(warmboot_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static ifpc_hyst_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(ifpc_hyst_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static gmu_fp_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(gmu_fp_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
}
use __globals::_isdb_fops;
use __globals::_ctxt_record_size_fops;
use __globals::_lm_limit_fops;
use __globals::_lm_threshold_fops;
use __globals::_active_count_fops;
use __globals::_coop_reset_fops;
use __globals::_gpu_client_pf_fops;
use __globals::ctx_fops;
use __globals::_sid0_fops;
use __globals::_sid1_fops;
use __globals::_sid2_fops;
use __globals::_bcl_throttle_fops;
use __globals::skipsaverestore_fops;
use __globals::usesgmem_fops;
use __globals::preempt_level_fops;
use __globals::warmboot_fops;
use __globals::ifpc_hyst_fops;
use __globals::gmu_fp_fops;

// source line 12
unsafe extern "C" fn set_isdb(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void) {
    set_bit((((12 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
}

// source line 17
unsafe extern "C" fn _isdb_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    return adreno_power_cycle(adreno_dev, Some(set_isdb), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 33
unsafe extern "C" fn _isdb_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    (*(val)) = (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) as u64);
    return (0 as i32);
}

// source line 23
unsafe extern "C" fn _isdb_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_isdb_get), Some(_isdb_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 44
unsafe extern "C" fn _ctxt_record_size_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    (*(device)).snapshot_ctxt_record_size = val;
    return (0 as i32);
}

// source line 53
unsafe extern "C" fn _ctxt_record_size_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    (*(val)) = (*(device)).snapshot_ctxt_record_size;
    return (0 as i32);
}

// source line 25
unsafe extern "C" fn _ctxt_record_size_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_ctxt_record_size_get), Some(_ctxt_record_size_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 64
unsafe extern "C" fn _lm_limit_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((8 as u64)))) != 0)) {
        return (0 as i32);
    }
    if ((val) > ((((10000 as i32)) as u64))) {
        val = (((10000 as i32)) as u64);
    } else {
        if ((val) < ((((3000 as i32)) as u64))) {
            val = (((3000 as i32)) as u64);
        }
    }
    if (*(adreno_dev)).lm_enabled {
        return adreno_power_cycle_u32(adreno_dev, (((&raw mut (*(adreno_dev)).lm_limit)) as *mut u32), ((val) as u32));
    }
    return (0 as i32);
}

// source line 85
unsafe extern "C" fn _lm_limit_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((8 as u64)))) != 0)) {
        (*(val)) = (0 as u64);
    }
    (*(val)) = (((*(adreno_dev)).lm_limit) as u64);
    return (0 as i32);
}

// source line 31
unsafe extern "C" fn _lm_limit_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_lm_limit_get), Some(_lm_limit_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 100
unsafe extern "C" fn _lm_threshold_count_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((8 as u64)))) != 0)) {
        (*(val)) = (0 as u64);
    } else {
        (*(val)) = (((*(adreno_dev)).lm_threshold_cross) as u64);
    }
    return (0 as i32);
}

// source line 35
unsafe extern "C" fn _lm_threshold_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_lm_threshold_count_get), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>::None), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 115
unsafe extern "C" fn _active_count_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut i: u32 = ((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) as u32);
    (*(val)) = ((i) as u64);
    return (0 as i32);
}

// source line 37
unsafe extern "C" fn _active_count_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_active_count_get), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>::None), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 126
unsafe extern "C" fn _coop_reset_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if ((((*((*(adreno_dev)).gpucore)).features) & ((512 as u64)))) != 0 {
        (*(adreno_dev)).cooperative_reset = ((if (val) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return (0 as i32);
}

// source line 136
unsafe extern "C" fn _coop_reset_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    (*(val)) = (((*(adreno_dev)).cooperative_reset) as u64);
    return (0 as i32);
}

// source line 42
unsafe extern "C" fn _coop_reset_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_coop_reset_get), Some(_coop_reset_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 147
unsafe extern "C" fn set_gpu_client_pf(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void) {
    (*(adreno_dev)).uche_client_pf = (*(((r#priv) as *mut u32)));
    (*(adreno_dev)).patch_reglist = ((0 as i32)) != 0;
}

// source line 153
unsafe extern "C" fn _gpu_client_pf_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    return adreno_power_cycle({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, Some(set_gpu_client_pf), (((((&raw mut (val))) as *mut u64)) as *mut core::ffi::c_void));
}

// source line 160
unsafe extern "C" fn _gpu_client_pf_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    (*(val)) = (((*(adreno_dev)).uche_client_pf) as u64);
    return (0 as i32);
}

// source line 46
unsafe extern "C" fn _gpu_client_pf_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_gpu_client_pf_get), Some(_gpu_client_pf_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 176
unsafe extern "C" fn sync_event_print(mut s: *mut seq_file, mut sync_event: *mut kgsl_drawobj_sync_event) {
    match (((*(sync_event)).r#type) as i128) {
        0 => '__kf_sw_1: {
            {
                seq_printf(s, ((b"sync: ctx: %u ts: %u\0".as_ptr()) as *const u8), (*((*(sync_event)).context)).id, (*(sync_event)).timestamp);
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut i: i32 = 0 as i32;
                let mut info: *mut event_fence_info = (((*(sync_event)).r#priv) as *mut event_fence_info);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((!(info).is_null()) && (((i) < ((*(info)).num_fences))))) { break '__kf_loop_2; }
                        seq_printf(s, ((b"sync: %s\0".as_ptr()) as *const u8), (((&raw mut ((*((*(info)).fences).wrapping_offset((i) as isize))).name)) as *mut u8));
                    }
                }
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                let mut j: i32 = 0 as i32;
                let mut info: *mut event_timeline_info = (((*(sync_event)).r#priv) as *mut event_timeline_info);
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((!(info).is_null()) && ((((*(info).wrapping_offset((j) as isize))).timeline) != 0))) { break '__kf_loop_3; }
                        seq_printf(s, ((b"timeline: %d seqno: %lld\0".as_ptr()) as *const u8), ((*(info).wrapping_offset((j) as isize))).timeline, ((*(info).wrapping_offset((j) as isize))).seqno);
                    }
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            seq_printf(s, ((b"sync: type: %d\0".as_ptr()) as *const u8), (*(sync_event)).r#type);
            break '__kf_sw_1;
        },
    }
}

// source line 214
unsafe extern "C" fn _print_flags(mut s: *mut seq_file, mut table: *const flag_entry, mut flags: u64) {
    let mut i: i32 = 0 as i32;
    let mut first: i32 = (1 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(!(((*(table).wrapping_offset((i) as isize))).str).is_null()) { break '__kf_loop_1; }
            if (((flags) & (((*(table).wrapping_offset((i) as isize))).mask))) != 0 {
                seq_printf(s, ((b"%c%s\0".as_ptr()) as *const u8), (if (first) != 0 { (0 as i32) } else { (124 as i32) }), ((*(table).wrapping_offset((i) as isize))).str);
                { let __old = flags; let __nv = (__old & ((!(((*(table).wrapping_offset((i) as isize))).mask)))); flags = __nv; __nv };
                first = (0 as i32);
            }
        }
    }
    if (flags) != 0 {
        seq_printf(s, ((b"%c0x%lx\0".as_ptr()) as *const u8), (if (first) != 0 { (0 as i32) } else { (124 as i32) }), flags);
        first = (0 as i32);
    }
    if (first) != 0 {
        seq_puts(s, ((b"None\0".as_ptr()) as *const u8));
    }
}

// source line 242
unsafe extern "C" fn syncobj_print(mut s: *mut seq_file, mut syncobj: *mut kgsl_drawobj_sync) {
    let mut event: *mut kgsl_drawobj_sync_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync_event);
    let mut i: u32 = 0 as u32;
    seq_puts(s, ((b" syncobj \0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(syncobj)).numsyncs))) { break '__kf_loop_1; }
            event = (((((*(syncobj)).synclist).wrapping_offset((i) as isize))) as *mut kgsl_drawobj_sync_event);
            if (!(kgsl_drawobj_event_pending(syncobj, i))) {
                continue '__kf_loop_1;
            }
            sync_event_print(s, event);
            seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
        }
    }
}

// source line 261
unsafe extern "C" fn cmdobj_print(mut s: *mut seq_file, mut cmdobj: *mut kgsl_drawobj_cmd) {
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    if (((((*(drawobj)).r#type) as u64)) == ((1 as u64))) {
        seq_puts(s, ((b" cmdobj \0".as_ptr()) as *const u8));
    } else {
        seq_puts(s, ((b" markerobj \0".as_ptr()) as *const u8));
    }
    seq_printf(s, ((b"\t %u \0".as_ptr()) as *const u8), (*(drawobj)).timestamp);
    seq_puts(s, ((b" priv: \0".as_ptr()) as *const u8));
    { let mut symbols: [flag_entry; 4] = { let mut __init: [flag_entry; 4] = core::mem::zeroed();
__init[0].mask = (1 as u64);
__init[0].str = ((b"skip\0".as_ptr()) as *const u8);
__init[1].mask = (2 as u64);
__init[1].str = ((b"force_preamble\0".as_ptr()) as *const u8);
__init[2].mask = (4 as u64);
__init[2].str = ((b"wait_for_idle\0".as_ptr()) as *const u8);
__init[3].mask = ((((1 as i32)).wrapping_neg()) as u64);
__init[3].str = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
_print_flags(s, (((&raw mut (symbols))) as *const flag_entry), (*(cmdobj)).r#priv);
 };
}

// source line 280
unsafe extern "C" fn drawobj_print(mut s: *mut seq_file, mut drawobj: *mut kgsl_drawobj) {
    if (!((kref_get_unless_zero((((&raw mut (*(drawobj)).refcount)) as *mut kref))) != 0)) {
        return;
    }
    if (((((*(drawobj)).r#type) as u64)) == ((4 as u64))) {
        syncobj_print(s, { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) });
    } else {
        if (((((((*(drawobj)).r#type) as u64)) == ((1 as u64)))) || ((((((*(drawobj)).r#type) as u64)) == ((2 as u64))))) {
            cmdobj_print(s, { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) });
        }
    }
    seq_puts(s, ((b" flags: \0".as_ptr()) as *const u8));
    { let mut symbols: [flag_entry; 7] = { let mut __init: [flag_entry; 7] = core::mem::zeroed();
__init[0].mask = (((2 as i32)) as u64);
__init[0].str = ((b"MARKER\0".as_ptr()) as *const u8);
__init[1].mask = (((8 as i32)) as u64);
__init[1].str = ((b"CTX_SWITCH\0".as_ptr()) as *const u8);
__init[2].mask = (((1024 as i32)) as u64);
__init[2].str = ((b"SYNC\0".as_ptr()) as *const u8);
__init[3].mask = (((256 as i32)) as u64);
__init[3].str = ((b"EOF\0".as_ptr()) as *const u8);
__init[4].mask = (((2048 as i32)) as u64);
__init[4].str = ((b"PWR_CONSTRAINT\0".as_ptr()) as *const u8);
__init[5].mask = (((4 as i32)) as u64);
__init[5].str = ((b"IB_LIST\0".as_ptr()) as *const u8);
__init[6].mask = ((((1 as i32)).wrapping_neg()) as u64);
__init[6].str = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
_print_flags(s, (((&raw mut (symbols))) as *const flag_entry), (*(drawobj)).flags);
 };
    kgsl_drawobj_put(drawobj);
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
}

// source line 298
unsafe extern "C" fn ctx_print(mut s: *mut seq_file, mut unused: *mut core::ffi::c_void) -> i32 {
    let mut drawctxt: *mut adreno_context = (((*(s)).private) as *mut adreno_context);
    let mut i: u32 = 0 as u32;
    let mut event: *mut kgsl_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_event);
    let mut queued: u32 = (0 as u32);
    let mut consumed: u32 = (0 as u32);
    let mut retired: u32 = (0 as u32);
    seq_printf(s, ((b"id: %u type: %s priority: %d process: %s (%d) tid: %d\n\0".as_ptr()) as *const u8), ((*(drawctxt)).base).id, kgsl_context_type((((*(drawctxt)).r#type) as i32)), ((*(drawctxt)).base).priority, (((&raw mut (*(((*(drawctxt)).base).proc_priv)).comm)) as *mut u8), pid_nr((*(((*(drawctxt)).base).proc_priv)).pid), ((*(drawctxt)).base).tid);
    seq_puts(s, ((b"flags: \0".as_ptr()) as *const u8));
    { let mut symbols: [flag_entry; 15] = { let mut __init: [flag_entry; 15] = core::mem::zeroed();
__init[0].mask = (((2 as i32)) as u64);
__init[0].str = ((b"NO_GMEM_ALLOC\0".as_ptr()) as *const u8);
__init[1].mask = (((16 as i32)) as u64);
__init[1].str = ((b"PREAMBLE\0".as_ptr()) as *const u8);
__init[2].mask = (((32 as i32)) as u64);
__init[2].str = ((b"TRASH_STATE\0".as_ptr()) as *const u8);
__init[3].mask = (((8 as i32)) as u64);
__init[3].str = ((b"CTX_SWITCH\0".as_ptr()) as *const u8);
__init[4].mask = (((64 as i32)) as u64);
__init[4].str = ((b"PER_CONTEXT_TS\0".as_ptr()) as *const u8);
__init[5].mask = (((128 as i32)) as u64);
__init[5].str = ((b"USER_TS\0".as_ptr()) as *const u8);
__init[6].mask = (((512 as i32)) as u64);
__init[6].str = ((b"NO_FT\0".as_ptr()) as *const u8);
__init[7].mask = (((268435456 as i32)) as u64);
__init[7].str = ((b"INVALIDATE_ON_FAULT\0".as_ptr()) as *const u8);
__init[8].mask = (((2048 as i32)) as u64);
__init[8].str = ((b"PWR\0".as_ptr()) as *const u8);
__init[9].mask = (((1 as i32)) as u64);
__init[9].str = ((b"SAVE_GMEM\0".as_ptr()) as *const u8);
__init[10].mask = (((65536 as i32)) as u64);
__init[10].str = ((b"IFH_NOP\0".as_ptr()) as *const u8);
__init[11].mask = (((131072 as i32)) as u64);
__init[11].str = ((b"SECURE\0".as_ptr()) as *const u8);
__init[12].mask = (((536870912 as i32)) as u64);
__init[12].str = ((b"LPAC\0".as_ptr()) as *const u8);
__init[13].mask = (((262144 as i32)) as u64);
__init[13].str = ((b"NO_SNAPSHOT\0".as_ptr()) as *const u8);
__init[14].mask = ((((1 as i32)).wrapping_neg()) as u64);
__init[14].str = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
_print_flags(s, (((&raw mut (symbols))) as *const flag_entry), ((((((*(drawctxt)).base).flags) & ((((!((32567296 as i32)))) as u32)))) as u64));
 };
    seq_puts(s, ((b" priv: \0".as_ptr()) as *const u8));
    { let mut symbols: [flag_entry; 10] = { let mut __init: [flag_entry; 10] = core::mem::zeroed();
__init[0].mask = (1 as u64);
__init[0].str = ((b"submitted\0".as_ptr()) as *const u8);
__init[1].mask = (2 as u64);
__init[1].str = ((b"detached\0".as_ptr()) as *const u8);
__init[2].mask = (4 as u64);
__init[2].str = ((b"invalid\0".as_ptr()) as *const u8);
__init[3].mask = (8 as u64);
__init[3].str = ((b"pagefault\0".as_ptr()) as *const u8);
__init[4].mask = (65536 as u64);
__init[4].str = ((b"fault\0".as_ptr()) as *const u8);
__init[5].mask = (131072 as u64);
__init[5].str = ((b"gpu_hang\0".as_ptr()) as *const u8);
__init[6].mask = (262144 as u64);
__init[6].str = ((b"gpu_hang_ft\0".as_ptr()) as *const u8);
__init[7].mask = (524288 as u64);
__init[7].str = ((b"skip_end_of_frame\0".as_ptr()) as *const u8);
__init[8].mask = (1048576 as u64);
__init[8].str = ((b"force_preamble\0".as_ptr()) as *const u8);
__init[9].mask = ((((1 as i32)).wrapping_neg()) as u64);
__init[9].str = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
_print_flags(s, (((&raw mut (symbols))) as *const flag_entry), ((*(drawctxt)).base).r#priv);
 };
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
    seq_puts(s, ((b"timestamps: \0".as_ptr()) as *const u8));
    kgsl_readtimestamp(((*(drawctxt)).base).device, (((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) as *mut core::ffi::c_void), (((3 as i32)) as u32), (((&raw mut (queued))) as *mut u32));
    kgsl_readtimestamp(((*(drawctxt)).base).device, (((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((&raw mut (consumed))) as *mut u32));
    kgsl_readtimestamp(((*(drawctxt)).base).device, (((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context)) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (retired))) as *mut u32));
    seq_printf(s, ((b"queued: %u consumed: %u retired: %u global:%u\n\0".as_ptr()) as *const u8), queued, consumed, retired, (*(drawctxt)).internal_timestamp);
    seq_puts(s, ((b"drawqueue:\n\0".as_ptr()) as *const u8));
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        i = (*(drawctxt)).drawqueue_head;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: u32 = { let __a: u32 = ((i).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }; i = __v; __v }; }
            if !(((i) != ((*(drawctxt)).drawqueue_tail))) { break '__kf_loop_1; }
            drawobj_print(s, (*((((&raw mut (*(drawctxt)).drawqueue)) as *mut *mut kgsl_drawobj)).wrapping_offset((i) as isize)));
        }
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    seq_puts(s, ((b"events:\n\0".as_ptr()) as *const u8));
    spin_lock((((&raw mut (((*(drawctxt)).base).events).lock)) as *mut spinlock));
    {
        event = { {
}
((((((((*((((&raw mut (((*(drawctxt)).base).events).events)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut kgsl_event = { {
}
(((((((((*(event)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_event) }; event = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(event)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(drawctxt)).base).events).events)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            seq_printf(s, ((b"\t%d: %pS created: %u\n\0".as_ptr()) as *const u8), (*(event)).timestamp, (*(event)).func, (*(event)).created);
        }
    }
    spin_unlock((((&raw mut (((*(drawctxt)).base).events).lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 359
unsafe extern "C" fn ctx_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ctx: *mut adreno_context = (((*(inode)).i_private) as *mut adreno_context);
    if (!((_kgsl_context_get((((&raw mut (*(ctx)).base)) as *mut kgsl_context))) != 0)) {
        return ((19 as i32)).wrapping_neg();
    }
    ret = single_open(file, Some(ctx_print), (((((&raw mut (*(ctx)).base)) as *mut kgsl_context)) as *mut core::ffi::c_void));
    if (ret) != 0 {
        kgsl_context_put((((&raw mut (*(ctx)).base)) as *mut kgsl_context));
    }
    return ret;
}

// source line 373
unsafe extern "C" fn ctx_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut context: *mut kgsl_context = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut kgsl_context);
    kgsl_context_put(context);
    return single_release(inode, file);
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_context_debugfs_init(mut adreno_dev: *mut adreno_device, mut ctx: *mut adreno_context) {
    let mut name: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    _kgsl_context_get((((&raw mut (*(ctx)).base)) as *mut kgsl_context));
    snprintf((((&raw mut (name))) as *mut u8), (16u64), ((b"%d\0".as_ptr()) as *const u8), ((*(ctx)).base).id);
    (*(ctx)).debug_root = debugfs_create_file_full((((((&raw mut (name))) as *mut u8)) as *const u8), (((292 as i32)) as u16), (*(adreno_dev)).ctx_d_debugfs, ((ctx) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ctx_fops))) as *const file_operations));
}

// source line 410
unsafe extern "C" fn _bcl_sid0_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).bcl_sid_set).is_some())) {
        return (((*(ops)).bcl_sid_set).unwrap_unchecked())(device, (0 as u32), val);
    }
    return (0 as i32);
}

// source line 421
unsafe extern "C" fn _bcl_sid0_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).bcl_sid_get).is_some())) {
        (*(val)) = (((*(ops)).bcl_sid_get).unwrap_unchecked())(device, (0 as u32));
    }
    return (0 as i32);
}

// source line 68
unsafe extern "C" fn _sid0_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_bcl_sid0_get), Some(_bcl_sid0_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 433
unsafe extern "C" fn _bcl_sid1_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).bcl_sid_set).is_some())) {
        return (((*(ops)).bcl_sid_set).unwrap_unchecked())(device, (((1 as i32)) as u32), val);
    }
    return (0 as i32);
}

// source line 444
unsafe extern "C" fn _bcl_sid1_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).bcl_sid_get).is_some())) {
        (*(val)) = (((*(ops)).bcl_sid_get).unwrap_unchecked())(device, (((1 as i32)) as u32));
    }
    return (0 as i32);
}

// source line 70
unsafe extern "C" fn _sid1_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_bcl_sid1_get), Some(_bcl_sid1_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 456
unsafe extern "C" fn _bcl_sid2_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).bcl_sid_set).is_some())) {
        return (((*(ops)).bcl_sid_set).unwrap_unchecked())(device, (((2 as i32)) as u32), val);
    }
    return (0 as i32);
}

// source line 467
unsafe extern "C" fn _bcl_sid2_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).bcl_sid_get).is_some())) {
        (*(val)) = (((*(ops)).bcl_sid_get).unwrap_unchecked())(device, (((2 as i32)) as u32));
    }
    return (0 as i32);
}

// source line 72
unsafe extern "C" fn _sid2_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_bcl_sid2_get), Some(_bcl_sid2_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 479
unsafe extern "C" fn _bcl_throttle_time_us_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0)) {
        (*(val)) = (0 as u64);
    } else {
        (*(val)) = (((*(adreno_dev)).bcl_throttle_time_us) as u64);
    }
    return (0 as i32);
}

// source line 76
unsafe extern "C" fn _bcl_throttle_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_bcl_throttle_time_us_get), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>::None), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 493
unsafe extern "C" fn _skipsaverestore_store(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    if (*(adreno_dev)).hwsched_enabled {
        return adreno_power_cycle_bool(adreno_dev, (((&raw mut ((*(adreno_dev)).preempt).skipsaverestore)) as *mut bool), (val) != 0);
    }
    ((*(adreno_dev)).preempt).skipsaverestore = ((if (val) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    return (0 as i32);
}

// source line 506
unsafe extern "C" fn _skipsaverestore_show(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    (*(val)) = ((((*(adreno_dev)).preempt).skipsaverestore) as u64);
    return (0 as i32);
}

// source line 78
unsafe extern "C" fn skipsaverestore_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_skipsaverestore_show), Some(_skipsaverestore_store), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 517
unsafe extern "C" fn _usesgmem_store(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    if (*(adreno_dev)).hwsched_enabled {
        return adreno_power_cycle_bool(adreno_dev, (((&raw mut ((*(adreno_dev)).preempt).usesgmem)) as *mut bool), (val) != 0);
    }
    ((*(adreno_dev)).preempt).usesgmem = ((if (val) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    return (0 as i32);
}

// source line 530
unsafe extern "C" fn _usesgmem_show(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    (*(val)) = ((((*(adreno_dev)).preempt).usesgmem) as u64);
    return (0 as i32);
}

// source line 80
unsafe extern "C" fn usesgmem_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_usesgmem_show), Some(_usesgmem_store), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 540
unsafe extern "C" fn _preempt_level_store(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    if (*(adreno_dev)).hwsched_enabled {
        return adreno_power_cycle_u32(adreno_dev, (((&raw mut ((*(adreno_dev)).preempt).preempt_level)) as *mut u32), (({ let mut __UNIQUE_ID_x__758: u64 = val;
let mut __UNIQUE_ID_y__759: u64 = (((2 as i32)) as u64);
(if ((__UNIQUE_ID_x__758) < (__UNIQUE_ID_y__759)) { __UNIQUE_ID_x__758 } else { __UNIQUE_ID_y__759 }) }) as u32));
    }
    ((*(adreno_dev)).preempt).preempt_level = (({ let mut __UNIQUE_ID_x__760: u64 = val;
let mut __UNIQUE_ID_y__761: u64 = (((2 as i32)) as u64);
(if ((__UNIQUE_ID_x__760) < (__UNIQUE_ID_y__761)) { __UNIQUE_ID_x__760 } else { __UNIQUE_ID_y__761 }) }) as u32);
    return (0 as i32);
}

// source line 554
unsafe extern "C" fn _preempt_level_show(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    (*(val)) = ((((*(adreno_dev)).preempt).preempt_level) as u64);
    return (0 as i32);
}

// source line 100
unsafe extern "C" fn preempt_level_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_preempt_level_show), Some(_preempt_level_store), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 564
unsafe extern "C" fn _warmboot_show(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    (*(val)) = (((*(adreno_dev)).warmboot_enabled) as u64);
    return (0 as i32);
}

// source line 577
unsafe extern "C" fn _warmboot_store(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    if (((((*(adreno_dev)).warmboot_enabled) as u64)) == (val)) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).warmboot_enabled)) as *mut bool), (val) != 0);
}

// source line 102
unsafe extern "C" fn warmboot_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_warmboot_show), Some(_warmboot_store), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 589
unsafe extern "C" fn _ifpc_hyst_store(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    let mut hyst: u32 = 0 as u32;
    if (!((gmu_core_dev_ifpc_isenabled((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    hyst = { let mut __UNIQUE_ID_x__767: u32 = (({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((val) & ((65535 as u64))) } }) as u32);
let mut __UNIQUE_ID_y__768: u32 = (*(adreno_dev)).ifpc_hyst_floor;
(if ((__UNIQUE_ID_x__767) > (__UNIQUE_ID_y__768)) { __UNIQUE_ID_x__767 } else { __UNIQUE_ID_y__768 }) };
    if ((hyst) == ((*(adreno_dev)).ifpc_hyst)) {
        return (0 as i32);
    }
    return adreno_power_cycle_u32(adreno_dev, (((&raw mut (*(adreno_dev)).ifpc_hyst)) as *mut u32), hyst);
}

// source line 608
unsafe extern "C" fn _ifpc_hyst_show(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    (*(val)) = (((*(adreno_dev)).ifpc_hyst) as u64);
    return (0 as i32);
}

// source line 15
unsafe extern "C" fn ifpc_hyst_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_ifpc_hyst_show), Some(_ifpc_hyst_store), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 618
unsafe extern "C" fn _gmu_fp_store(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    val = { {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((val) & ((65535 as u64))) } };
    if ((val) == (((((*(device)).gmu_core).gf_panic) as u64))) {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    ((*(device)).gmu_core).gf_panic = ((val) as u32);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 636
unsafe extern "C" fn _gmu_fp_show(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    (*(val)) = ((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).gf_panic) as u64);
    return (0 as i32);
}

// source line 6
unsafe extern "C" fn gmu_fp_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_gmu_fp_show), Some(_gmu_fp_store), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_debugfs_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut snapshot_dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if IS_ERR_OR_NULL((((*(device)).d_debugfs) as *const core::ffi::c_void)) {
        return;
    }
    debugfs_create_file_full(((b"active_cnt\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_active_count_fops))) as *const file_operations));
    (*(adreno_dev)).ctx_d_debugfs = debugfs_create_dir(((b"ctx\0".as_ptr()) as *const u8), (*(device)).d_debugfs);
    snapshot_dir = debugfs_lookup(((b"snapshot\0".as_ptr()) as *const u8), kgsl_debugfs_dir);
    if (!(IS_ERR_OR_NULL(((snapshot_dir) as *const core::ffi::c_void)))) {
        debugfs_create_file_full(((b"coop_reset\0".as_ptr()) as *const u8), (((420 as i32)) as u16), snapshot_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_coop_reset_fops))) as *const file_operations));
    }
    if ((((*((*(adreno_dev)).gpucore)).features) & ((8 as u64)))) != 0 {
        debugfs_create_file_full(((b"lm_limit\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_lm_limit_fops))) as *const file_operations));
        debugfs_create_file_full(((b"lm_threshold_count\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_lm_threshold_fops))) as *const file_operations));
    }
    if (adreno_is_a5xx(adreno_dev)) != 0 {
        debugfs_create_file_full(((b"isdb\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_isdb_fops))) as *const file_operations));
    }
    if gmu_core_isenabled(device) {
        debugfs_create_file_full(((b"ifpc_hyst\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ifpc_hyst_fops))) as *const file_operations));
        debugfs_create_file_full(((b"gmu_fault_policy\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gmu_fp_fops))) as *const file_operations));
    }
    if ((((*((*(adreno_dev)).gpucore)).features) & ((524288 as u64)))) != 0 {
        debugfs_create_file_full(((b"warmboot\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (warmboot_fops))) as *const file_operations));
    }
    debugfs_create_file_full(((b"ctxt_record_size\0".as_ptr()) as *const u8), (((420 as i32)) as u16), snapshot_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_ctxt_record_size_fops))) as *const file_operations));
    debugfs_create_file_full(((b"gpu_client_pf\0".as_ptr()) as *const u8), (((420 as i32)) as u16), snapshot_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_gpu_client_pf_fops))) as *const file_operations));
    debugfs_create_bool(((b"dump_all_ibs\0".as_ptr()) as *const u8), (((420 as i32)) as u16), snapshot_dir, (((&raw mut (*(device)).dump_all_ibs)) as *mut bool));
    (*(adreno_dev)).bcl_debugfs_dir = debugfs_create_dir(((b"bcl\0".as_ptr()) as *const u8), (*(device)).d_debugfs);
    if (!(IS_ERR_OR_NULL((((*(adreno_dev)).bcl_debugfs_dir) as *const core::ffi::c_void)))) {
        debugfs_create_file_full(((b"sid0\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(adreno_dev)).bcl_debugfs_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_sid0_fops))) as *const file_operations));
        debugfs_create_file_full(((b"sid1\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(adreno_dev)).bcl_debugfs_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_sid1_fops))) as *const file_operations));
        debugfs_create_file_full(((b"sid2\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(adreno_dev)).bcl_debugfs_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_sid2_fops))) as *const file_operations));
        debugfs_create_file_full(((b"bcl_throttle_time_us\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(adreno_dev)).bcl_debugfs_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_bcl_throttle_fops))) as *const file_operations));
    }
    (*(adreno_dev)).preemption_debugfs_dir = debugfs_create_dir(((b"preemption\0".as_ptr()) as *const u8), (*(device)).d_debugfs);
    if (!(IS_ERR_OR_NULL((((*(adreno_dev)).preemption_debugfs_dir) as *const core::ffi::c_void)))) {
        debugfs_create_file_full(((b"preempt_level\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(adreno_dev)).preemption_debugfs_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (preempt_level_fops))) as *const file_operations));
        debugfs_create_file_full(((b"usesgmem\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(adreno_dev)).preemption_debugfs_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (usesgmem_fops))) as *const file_operations));
        debugfs_create_file_full(((b"skipsaverestore\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(adreno_dev)).preemption_debugfs_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (skipsaverestore_fops))) as *const file_operations));
    }
}

