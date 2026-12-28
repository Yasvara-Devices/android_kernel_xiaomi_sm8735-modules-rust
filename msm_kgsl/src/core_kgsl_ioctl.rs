// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_ioctl
// Source: qcom/opensource/graphics-kernel/kgsl_ioctl.c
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
    pub static kgsl_ioctl_funcs: [kgsl_ioctl; 96] = unsafe { { let mut __init: [kgsl_ioctl; 96] = core::mem::zeroed();
__init[2].cmd = (((3222800642 as u64)) as u32);
__init[2].func = Some(kgsl_ioctl_device_getproperty);
__init[7].cmd = (((1074530567 as u64)) as u32);
__init[7].func = Some(kgsl_ioctl_device_waittimestamp_ctxtid);
__init[16].cmd = (((3223324944 as u64)) as u32);
__init[16].func = Some(kgsl_ioctl_rb_issueibcmds);
__init[61].cmd = (((3224897853 as u64)) as u32);
__init[61].func = Some(kgsl_ioctl_submit_commands);
__init[22].cmd = (((3222014230 as u64)) as u32);
__init[22].func = Some(kgsl_ioctl_cmdstream_readtimestamp_ctxtid);
__init[23].cmd = (((1075317015 as u64)) as u32);
__init[23].func = Some(kgsl_ioctl_cmdstream_freememontimestamp_ctxtid);
__init[19].cmd = (((3221752083 as u64)) as u32);
__init[19].func = Some(kgsl_ioctl_drawctxt_create);
__init[20].cmd = (((1074006292 as u64)) as u32);
__init[20].func = Some(kgsl_ioctl_drawctxt_destroy);
__init[21].cmd = (((3224373525 as u64)) as u32);
__init[21].func = Some(kgsl_ioctl_map_user_mem);
__init[32].cmd = (((3222800672 as u64)) as u32);
__init[32].func = Some(kgsl_ioctl_map_user_mem);
__init[33].cmd = (((1074268449 as u64)) as u32);
__init[33].func = Some(kgsl_ioctl_sharedmem_free);
__init[36].cmd = (((1074268452 as u64)) as u32);
__init[36].func = Some(kgsl_ioctl_sharedmem_flush_cache);
__init[47].cmd = (((3222800687 as u64)) as u32);
__init[47].func = Some(kgsl_ioctl_gpumem_alloc);
__init[51].cmd = (((3223324979 as u64)) as u32);
__init[51].func = Some(kgsl_ioctl_timestamp_event);
__init[50].cmd = (((1075317042 as u64)) as u32);
__init[50].func = Some(kgsl_ioctl_device_setproperty);
__init[52].cmd = (((3224373556 as u64)) as u32);
__init[52].func = Some(kgsl_ioctl_gpumem_alloc_id);
__init[53].cmd = (((3221752117 as u64)) as u32);
__init[53].func = Some(kgsl_ioctl_gpumem_free_id);
__init[54].cmd = (((3225946422 as u64)) as u32);
__init[54].func = Some(kgsl_ioctl_gpumem_get_info);
__init[55].cmd = (((1075841335 as u64)) as u32);
__init[55].func = Some(kgsl_ioctl_gpumem_sync_cache);
__init[60].cmd = (((3222800700 as u64)) as u32);
__init[60].func = Some(kgsl_ioctl_gpumem_sync_cache_bulk);
__init[64].cmd = (((3222276416 as u64)) as u32);
__init[64].func = Some(kgsl_ioctl_syncsource_create);
__init[65].cmd = (((3222276417 as u64)) as u32);
__init[65].func = Some(kgsl_ioctl_syncsource_destroy);
__init[66].cmd = (((3222800706 as u64)) as u32);
__init[66].func = Some(kgsl_ioctl_syncsource_create_fence);
__init[67].cmd = (((3222800707 as u64)) as u32);
__init[67].func = Some(kgsl_ioctl_syncsource_signal_fence);
__init[69].cmd = (((3224373573 as u64)) as u32);
__init[69].func = Some(kgsl_ioctl_gpuobj_alloc);
__init[70].cmd = (((1075841350 as u64)) as u32);
__init[70].func = Some(kgsl_ioctl_gpuobj_free);
__init[71].cmd = (((3224373575 as u64)) as u32);
__init[71].func = Some(kgsl_ioctl_gpuobj_info);
__init[72].cmd = (((3223325000 as u64)) as u32);
__init[72].func = Some(kgsl_ioctl_gpuobj_import);
__init[73].cmd = (((1074792777 as u64)) as u32);
__init[73].func = Some(kgsl_ioctl_gpuobj_sync);
__init[74].cmd = (((3225422154 as u64)) as u32);
__init[74].func = Some(kgsl_ioctl_gpu_command);
__init[76].cmd = (((1075841356 as u64)) as u32);
__init[76].func = Some(kgsl_ioctl_gpuobj_set_info);
__init[80].cmd = (((3223325008 as u64)) as u32);
__init[80].func = (Option::<unsafe extern "C" fn(*mut kgsl_device_private, u32, *mut core::ffi::c_void) -> i64>::None);
__init[81].cmd = (((1074006353 as u64)) as u32);
__init[81].func = (Option::<unsafe extern "C" fn(*mut kgsl_device_private, u32, *mut core::ffi::c_void) -> i64>::None);
__init[82].cmd = (((3223849298 as u64)) as u32);
__init[82].func = (Option::<unsafe extern "C" fn(*mut kgsl_device_private, u32, *mut core::ffi::c_void) -> i64>::None);
__init[83].cmd = (((1074006355 as u64)) as u32);
__init[83].func = (Option::<unsafe extern "C" fn(*mut kgsl_device_private, u32, *mut core::ffi::c_void) -> i64>::None);
__init[84].cmd = (((1075317076 as u64)) as u32);
__init[84].func = (Option::<unsafe extern "C" fn(*mut kgsl_device_private, u32, *mut core::ffi::c_void) -> i64>::None);
__init[85].cmd = (((3224897877 as u64)) as u32);
__init[85].func = (Option::<unsafe extern "C" fn(*mut kgsl_device_private, u32, *mut core::ffi::c_void) -> i64>::None);
__init[86].cmd = (((3223325014 as u64)) as u32);
__init[86].func = Some(kgsl_ioctl_gpumem_bind_ranges);
__init[87].cmd = (((3224373591 as u64)) as u32);
__init[87].func = Some(kgsl_ioctl_gpu_aux_command);
__init[88].cmd = (((3222276440 as u64)) as u32);
__init[88].func = Some(kgsl_ioctl_timeline_create);
__init[89].cmd = (((1076365657 as u64)) as u32);
__init[89].func = Some(kgsl_ioctl_timeline_wait);
__init[92].cmd = (((3222276444 as u64)) as u32);
__init[92].func = Some(kgsl_ioctl_timeline_fence_get);
__init[90].cmd = (((3222276442 as u64)) as u32);
__init[90].func = Some(kgsl_ioctl_timeline_query);
__init[91].cmd = (((1074792795 as u64)) as u32);
__init[91].func = Some(kgsl_ioctl_timeline_signal);
__init[93].cmd = (((1074006365 as u64)) as u32);
__init[93].func = Some(kgsl_ioctl_timeline_destroy);
__init[94].cmd = (((3222800734 as u64)) as u32);
__init[94].func = Some(kgsl_ioctl_get_fault_report);
__init[95].cmd = (((3224373599 as u64)) as u32);
__init[95].func = Some(kgsl_ioctl_recurring_command);
__init } };
}
use __globals::kgsl_ioctl_funcs;

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_copy_in(mut kernel_cmd: u32, mut user_cmd: u32, mut arg: u64, mut ptr: *mut u8) -> i64 {
    let mut usize: u32 = ((((user_cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)));
    let mut ksize: u32 = ((((kernel_cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)));
    let mut copy: u32 = (if ((ksize) < (usize)) { ksize } else { usize });
    if (((((kernel_cmd) & ((1073741824 as u32)))) != 0) && ((((user_cmd) & ((1073741824 as u32)))) != 0)) {
        if ((((copy) > ((0 as u32)))) && ((copy_from_user(((ptr) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((copy) as u64))) != 0)) {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
    }
    return (0 as i64);
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_copy_out(mut kernel_cmd: u32, mut user_cmd: u32, mut arg: u64, mut ptr: *mut u8) -> i64 {
    let mut usize: u32 = ((((user_cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)));
    let mut ksize: u32 = ((((kernel_cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)));
    let mut copy: u32 = (if ((ksize) < (usize)) { ksize } else { usize });
    if (((((kernel_cmd) & ((2147483648 as u32)))) != 0) && ((((user_cmd) & ((2147483648 as u32)))) != 0)) {
        if ((((copy) > ((0 as u32)))) && ((copy_to_user(((arg) as *mut core::ffi::c_void), ((ptr) as *const core::ffi::c_void), ((copy) as u64))) != 0)) {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
    }
    return (0 as i64);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_helper(mut filep: *mut file, mut cmd: u32, mut arg: u64, mut cmds: *const kgsl_ioctl, mut len: i32) -> i64 {
    let mut dev_priv: *mut kgsl_device_private = (((*(filep)).private_data) as *mut kgsl_device_private);
    let mut data: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut nr: u32 = ((cmd) & ((((255 as i32)) as u32)));
    let mut ret: i64 = 0 as i64;
    if ((((nr) >= (((len) as u32)))) || (((((match (((*(cmds).wrapping_offset((nr) as isize))).func) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))))) {
        return ((((515 as i32)).wrapping_neg()) as i64);
    }
    if ((((((((((*(cmds).wrapping_offset((nr) as isize))).cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) as u64)) > ((128u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_ioctl_helper\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*((*(dev_priv)).device)).dev) as *const device), ((b"data too big for ioctl 0x%08x: %d/%zu\n\0".as_ptr()) as *const u8), cmd, ((((((*(cmds).wrapping_offset((nr) as isize))).cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32))), (128u64));
 };
            }
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((((*(cmds).wrapping_offset((nr) as isize))).cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) != 0 {
        ret = kgsl_ioctl_copy_in(((*(cmds).wrapping_offset((nr) as isize))).cmd, cmd, arg, (((&raw mut (data))) as *mut u8));
        if (ret) != 0 {
            return ret;
        }
    }
    ret = ((((*(cmds).wrapping_offset((nr) as isize))).func).unwrap_unchecked())(dev_priv, cmd, (((((&raw mut (data))) as *mut u8)) as *mut core::ffi::c_void));
    if ((((ret) == ((0 as i64)))) && ((((((((*(cmds).wrapping_offset((nr) as isize))).cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) != 0)) {
        ret = kgsl_ioctl_copy_out(((*(cmds).wrapping_offset((nr) as isize))).cmd, cmd, arg, (((&raw mut (data))) as *mut u8));
    }
    return ret;
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl(mut filep: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut dev_priv: *mut kgsl_device_private = (((*(filep)).private_data) as *mut kgsl_device_private);
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut ret: i64 = kgsl_ioctl_helper(filep, cmd, arg, (((&raw const (kgsl_ioctl_funcs))) as *const kgsl_ioctl), (((96 as u64)) as i32));
    if ((ret) == (((((515 as i32)).wrapping_neg()) as i64))) {
        return (((*((*(device)).ftbl)).ioctl).unwrap_unchecked())(dev_priv, cmd, arg);
    }
    return ret;
}

