// ===========================================================================
// LAYER 1: Module Core Logic — adreno_gen7_gmu_snapshot
// Source: qcom/opensource/graphics-kernel/adreno_gen7_gmu_snapshot.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 17
unsafe extern "C" fn gen7_gmu_snapshot_dtcm(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut mem_hdr: *mut kgsl_snapshot_gmu_mem = ((buf) as *mut kgsl_snapshot_gmu_mem);
    let mut gmu: *mut gen7_gmu_device = ((r#priv) as *mut gen7_gmu_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut data: *mut u32 = (((buf).wrapping_offset(((28u64)) as isize)) as *mut u32);
    let mut i: u32 = 0 as u32;
    if ((remain) < (((((((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).size) as u64)).wrapping_add((28u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_gmu_snapshot_dtcm\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"GMU DTCM Memory\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).r#type)) as *mut i32, (5 as i32));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).hostaddr)) as *mut u64, (0 as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gmuaddr)) as *mut u64, ((((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).start) as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gpuaddr)) as *mut u64, (0 as u64));
    if (adreno_is_gen7_2_x_family(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((99712 as i32)) as u32), (((2148532224 as u64)) as u32));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).size) >> (((2 as i32)) as u32))))) { break '__kf_loop_1; }
                kgsl_regread(device, (((99713 as i32)) as u32), { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old });
            }
        }
    } else {
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).size) >> (((2 as i32)) as u32))))) { break '__kf_loop_2; }
                gmu_core_regread(device, (((((115712 as i32)) as u32)).wrapping_add(i)), { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old });
            }
        }
    }
    return ((((((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).size) as u64)).wrapping_add((28u64)));
}

// source line 59
unsafe extern "C" fn gen7_gmu_snapshot_itcm(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut mem_hdr: *mut kgsl_snapshot_gmu_mem = ((buf) as *mut kgsl_snapshot_gmu_mem);
    let mut dest: *mut core::ffi::c_void = (((buf).wrapping_offset(((28u64)) as isize)) as *mut core::ffi::c_void);
    let mut gmu: *mut gen7_gmu_device = ((r#priv) as *mut gen7_gmu_device);
    if (!(!((*(gmu)).itcm_shadow).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"No memory allocated for ITCM shadow capture\n\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    if ((remain) < (((((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).size) as u64)).wrapping_add((28u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_gmu_snapshot_itcm\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"GMU ITCM Memory\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).r#type)) as *mut i32, (5 as i32));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).hostaddr)) as *mut u64, (0 as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gmuaddr)) as *mut u64, ((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).start) as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gpuaddr)) as *mut u64, (0 as u64));
    memcpy(dest, (((*(gmu)).itcm_shadow) as *const core::ffi::c_void), ((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).size) as u64));
    return ((((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).size) as u64)).wrapping_add((28u64)));
}

// source line 88
unsafe extern "C" fn gen7_gmu_snapshot_memories(mut device: *mut kgsl_device, mut gmu: *mut gen7_gmu_device, mut snapshot: *mut kgsl_snapshot) {
    let mut desc: gmu_mem_type_desc = core::mem::zeroed::<gmu_mem_type_desc>();
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((16 as u64)))) { break '__kf_loop_1; }
            md = (((((((&raw mut (*(gmu)).gmu_globals)) as *mut kgsl_memdesc)).wrapping_offset((i) as isize))) as *mut kgsl_memdesc);
            if (!(((*(md)).size) != 0)) {
                continue '__kf_loop_1;
            }
            (desc).memdesc = md;
            if ((md) == (((*(gmu)).hfi).hfi_mem)) {
                (desc).r#type = (((1 as i32)) as u32);
            } else {
                if ((md) == ((*(gmu)).gmu_log)) {
                    (desc).r#type = (((2 as i32)) as u32);
                } else {
                    if ((md) == ((*(gmu)).dump_mem)) {
                        (desc).r#type = (((4 as i32)) as u32);
                    } else {
                        if ((((md) == ((*(gmu)).gmu_init_scratch))) || (((md) == ((*(gmu)).gpu_boot_scratch)))) {
                            (desc).r#type = (((8 as i32)) as u32);
                        } else {
                            if ((md) == ((*(gmu)).vrb)) {
                                (desc).r#type = (((9 as i32)) as u32);
                            } else {
                                if ((md) == (((*(gmu)).trace).md)) {
                                    (desc).r#type = (((10 as i32)) as u32);
                                } else {
                                    (desc).r#type = (((5 as i32)) as u32);
                                }
                            }
                        }
                    }
                }
            }
            kgsl_snapshot_add_section(device, (((5889 as i32)) as u16), snapshot, Some(adreno_snapshot_gmu_mem), (((((&raw mut (desc))) as *mut gmu_mem_type_desc)) as *mut core::ffi::c_void));
        }
    }
}

// source line 123
unsafe extern "C" fn gen7_gmu_snapshot_versions(mut device: *mut kgsl_device, mut gmu: *mut gen7_gmu_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: i32 = 0 as i32;
    let mut gmu_vers: [kgsl_snapshot_gmu_version; 5] = { let mut __init: [kgsl_snapshot_gmu_version; 5] = core::mem::zeroed();
__init[0].r#type = (((15 as i32)) as u32);
__init[0].value = ((*(gmu)).ver).core;
__init[1].r#type = (((16 as i32)) as u32);
__init[1].value = ((*(gmu)).ver).core_dev;
__init[2].r#type = (((17 as i32)) as u32);
__init[2].value = ((*(gmu)).ver).pwr;
__init[3].r#type = (((18 as i32)) as u32);
__init[3].value = ((*(gmu)).ver).pwr_dev;
__init[4].r#type = (((19 as i32)) as u32);
__init[4].value = ((*(gmu)).ver).hfi;
__init };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(adreno_snapshot_gmu_version), (((((((((&raw mut (gmu_vers))) as *mut kgsl_snapshot_gmu_version)).wrapping_offset((i) as isize))) as *mut kgsl_snapshot_gmu_version)) as *mut core::ffi::c_void));
        }
    }
}

// source line 150
unsafe extern "C" fn gen7_snapshot_rscc_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut regs: *const u32 = ((r#priv) as *const u32);
    let mut data: *mut u32 = ((buf) as *mut u32);
    let mut count: i32 = (0 as i32);
    let mut k: i32 = 0 as i32;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    count = adreno_snapshot_regs_count(regs);
    if ((remain) < (((((count).wrapping_mul((4 as i32)))) as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_snapshot_rscc_registers\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"RSCC REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    {
        regs = ((r#priv) as *const u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = regs; let __nv = __old.wrapping_offset(((2 as i32)) as isize); regs = __nv; __nv }; }
            if !((((*(regs).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            let mut cnt: u32 = (((((*(regs).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(regs).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
            if ((cnt) == ((((1 as i32)) as u32))) {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((((2147483648 as u64)) | ((((*(regs).wrapping_offset(((0 as i32)) as isize))) as u64)))) as u32);
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = __raw_readl(((((((*(gmu)).rscc_virt) as *mut u8).wrapping_offset(((((((*(regs).wrapping_offset(((0 as i32)) as isize))).wrapping_sub((((81920 as i32)) as u32)))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                continue '__kf_loop_1;
            }
            (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(regs).wrapping_offset(((0 as i32)) as isize));
            (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = cnt;
            {
                k = (((*(regs).wrapping_offset(((0 as i32)) as isize))) as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((((k) as u32)) <= ((*(regs).wrapping_offset(((1 as i32)) as isize))))) { break '__kf_loop_2; }
                    (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = __raw_readl(((((((*(gmu)).rscc_virt) as *mut u8).wrapping_offset((((((k).wrapping_sub((81920 as i32)))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                }
            }
        }
    }
    return ((((count).wrapping_mul((4 as i32)))) as u64);
}

// source line 195
unsafe extern "C" fn gen7_gmu_device_snapshot(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut gpucore: *const adreno_gen7_core = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gen7_core);
    let mut gen7_snapshot_block_list: *const gen7_snapshot_block_list = (core::ptr::null_mut::<core::ffi::c_void>() as *const gen7_snapshot_block_list);
    '__lbl_dtcm: {
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        gmu = to_gen7_gmu(adreno_dev);
        gpucore = to_gen7_core({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
        gen7_snapshot_block_list = (*(gpucore)).gen7_snapshot_block_list;
        kgsl_snapshot_add_section(device, (((5889 as i32)) as u16), snapshot, Some(gen7_gmu_snapshot_itcm), ((gmu) as *mut core::ffi::c_void));
        gen7_gmu_snapshot_versions(device, gmu, snapshot);
        gen7_gmu_snapshot_memories(device, gmu, snapshot);
        kgsl_snapshot_add_section(device, (((514 as i32)) as u16), snapshot, Some(adreno_snapshot_registers_v2), (((*(gen7_snapshot_block_list)).gmu_regs) as *mut core::ffi::c_void));
        kgsl_snapshot_add_section(device, (((514 as i32)) as u16), snapshot, Some(gen7_snapshot_rscc_registers), (((*(gen7_snapshot_block_list)).rscc_regs) as *mut core::ffi::c_void));
        if (!(gen7_gmu_gx_is_on(adreno_dev))) {
            break '__lbl_dtcm;
        }
        kgsl_regwrite(device, (((146192 as i32)) as u32), (0 as u32));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        kgsl_snapshot_add_section(device, (((514 as i32)) as u16), snapshot, Some(adreno_snapshot_registers_v2), (((*(gen7_snapshot_block_list)).gmu_gx_regs) as *mut core::ffi::c_void));
        if (((((adreno_smmu_is_stalled(adreno_dev)) as i32)) != 0) && ((!((adreno_is_gen7_2_x_family(adreno_dev)) != 0)))) {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Not dumping dtcm because SMMU is stalled\n\0".as_ptr()) as *const u8));
 };
            return;
        }
    } // label: dtcm
    kgsl_snapshot_add_section(device, (((5889 as i32)) as u16), snapshot, Some(gen7_gmu_snapshot_dtcm), ((gmu) as *mut core::ffi::c_void));
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_gmu_snapshot(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    gen7_snapshot_external_core_regs(device, snapshot);
    gen7_gmu_device_snapshot(device, snapshot);
    gen7_snapshot(adreno_dev, snapshot);
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (!((0 as u32))));
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (((32774 as u64)) as u32));
}

