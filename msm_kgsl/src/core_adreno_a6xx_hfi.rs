// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a6xx_hfi
// Source: qcom/opensource/graphics-kernel/adreno_a6xx_hfi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t29_trace_kgsl_hfi_receive"]
    fn trace_kgsl_hfi_receive(id: u32, size: u32, seqnum: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t29_trace_kgsl_hfi_send"]
    fn trace_kgsl_hfi_send(id: u32, size: u32, seqnum: u32);
}

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn to_a6xx_hfi(mut adreno_dev: *mut adreno_device) -> *mut a6xx_hfi {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    return (((&raw mut (*(gmu)).hfi)) as *mut a6xx_hfi);
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_queue_read(mut gmu: *mut a6xx_gmu_device, mut queue_idx: u32, mut output: *mut u32, mut max_size: u32) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut mem_addr: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut tbl: *mut hfi_queue_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut queue: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut msg_hdr: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut read: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    '__lbl_done: {
        device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
        mem_addr = ((*(gmu)).hfi).hfi_mem;
        tbl = (((*(mem_addr)).hostptr) as *mut hfi_queue_table);
        hdr = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((queue_idx) as isize))) as *mut hfi_queue_header);
        result = (0 as i32);
        if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).status)) as *const u32)) == ((0 as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32)) == (core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32))) {
            return ((61 as i32)).wrapping_neg();
        }
        memset(((output) as *mut core::ffi::c_void), (0 as i32), ((max_size) as u64));
        queue = ((((((*(mem_addr)).hostptr) as *mut u8).wrapping_offset(((((848 as u64)).wrapping_add(((((queue_idx).wrapping_mul((((4096 as i32)) as u32)))) as u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
        msg_hdr = (*(queue).wrapping_offset((core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32)) as isize));
        size = ((((msg_hdr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)));
        if ((size) > (((max_size) >> (((2 as i32)) as u32)))) {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"HFI message too big: hdr:0x%x rd idx=%d\n\0".as_ptr()) as *const u8), msg_hdr, core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32));
 };
            result = ((90 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        read = core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32);
        if ((read) < (core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32))) {
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) < (size))) && (((i) < (((max_size) >> (((2 as i32)) as u32))))))) { break '__kf_loop_1; }
                    (*(output).wrapping_offset((i) as isize)) = (*(queue).wrapping_offset((read) as isize));
                    read = { let __a: u32 = ((read).wrapping_add((((1 as i32)) as u32))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
                }
            }
            result = ((size) as i32);
        } else {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Read index %d greater than queue size %d\n\0".as_ptr()) as *const u8), core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32));
 };
            result = ((61 as i32)).wrapping_neg();
        }
        if ((((((((*(gmu)).ver).hfi) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32)))) >= ((((2 as i32)) as u32))) {
            read = { let __a: u32 = ((((read).wrapping_add((3 as u32)))) & ((!((3 as u32))))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
        if ((((((msg_hdr) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
            trace_kgsl_hfi_receive((((*(output).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32))), (((((*(output).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), (((((*(output).wrapping_offset(((1 as i32)) as isize))) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))));
        } else {
            trace_kgsl_hfi_receive(((msg_hdr) & ((((255 as i32)) as u32))), ((((msg_hdr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), ((((msg_hdr) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))));
        }
        hfi_update_read_idx(hdr, read);
    } // label: done
    return result;
    0 as i32
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_queue_write(mut adreno_dev: *mut adreno_device, mut queue_idx: u32, mut msg: *mut u32, mut size_bytes: u32) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut tbl: *mut hfi_queue_table = (((*(((*(gmu)).hfi).hfi_mem)).hostptr) as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((queue_idx) as isize))) as *mut hfi_queue_header);
    let mut queue: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut write_idx: u32 = 0 as u32;
    let mut read_idx: u32 = 0 as u32;
    let mut empty_space: u32 = 0 as u32;
    let mut size_dwords: u32 = ((size_bytes) >> (((2 as i32)) as u32));
    let mut align_size: u32 = ((((size_dwords).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
    let mut id: u32 = (((*(msg))) & ((((255 as i32)) as u32)));
    if ((((core::ptr::read_unaligned(((&raw mut (*(hdr)).status)) as *const u32)) == ((0 as u32)))) || ((!(((((size_bytes) & ((3 as u32)))) == ((0 as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    queue = ((((((*(((*(gmu)).hfi).hfi_mem)).hostptr) as *mut u8).wrapping_offset(((((848 as u64)).wrapping_add(((((queue_idx).wrapping_mul((((4096 as i32)) as u32)))) as u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
    write_idx = core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32);
    read_idx = core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32);
    empty_space = (if ((write_idx) >= (read_idx)) { ((core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32)).wrapping_sub(((write_idx).wrapping_sub(read_idx)))) } else { ((read_idx).wrapping_sub(write_idx)) });
    if ((empty_space) <= (align_size)) {
        return ((28 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size_dwords))) { break '__kf_loop_1; }
            (*(queue).wrapping_offset((write_idx) as isize)) = (*(msg).wrapping_offset((i) as isize));
            write_idx = { let __a: u32 = ((write_idx).wrapping_add((((1 as i32)) as u32))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
    if ((((((((*(gmu)).ver).hfi) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32)))) >= ((((2 as i32)) as u32))) {
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (align_size))) { break '__kf_loop_2; }
                (*(queue).wrapping_offset((write_idx) as isize)) = (4210752250 as u32);
                write_idx = { let __a: u32 = ((write_idx).wrapping_add((((1 as i32)) as u32))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            }
        }
    }
    trace_kgsl_hfi_send(id, size_dwords, (((((*(msg))) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))));
    hfi_update_write_idx((((&raw mut (*(hdr)).write_index)) as *mut u32), write_idx);
    return (0 as i32);
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_cmdq_write(mut adreno_dev: *mut adreno_device, mut msg: *mut u32, mut size_bytes: u32) -> i32 {
    let mut ret: i32 = a6xx_hfi_queue_write(adreno_dev, (0 as u32), msg, size_bytes);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (!((ret) != 0)) {
        gmu_core_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129428 as i32)) as u32), (((1 as i32)) as u32));
    }
    return ret;
}

// source line 169
unsafe extern "C" fn init_queues(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut mem_addr: *mut kgsl_memdesc = ((*(gmu)).hfi).hfi_mem;
    let mut i: i32 = 0 as i32;
    let mut tbl: *mut hfi_queue_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut queue: [__anon_rec_caf2e3eb701e; 3] = { let mut __init: [__anon_rec_caf2e3eb701e; 3] = core::mem::zeroed();
__init[0].idx = (0 as u32);
__init[0].pri = (((10 as i32)) as u32);
__init[0].status = (((1 as i32)) as u32);
__init[1].idx = (((1 as i32)) as u32);
__init[1].pri = (((10 as i32)) as u32);
__init[1].status = (((1 as i32)) as u32);
__init[2].idx = (((2 as i32)) as u32);
__init[2].pri = (((40 as i32)) as u32);
__init[2].status = (((1 as i32)) as u32);
__init };
    if (((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0)) {
        ((*((((&raw mut (queue))) as *mut __anon_rec_caf2e3eb701e)).wrapping_offset(((1 as i32)) as isize))).idx = (((4 as i32)) as u32);
        ((*((((&raw mut (queue))) as *mut __anon_rec_caf2e3eb701e)).wrapping_offset(((2 as i32)) as isize))).idx = (((5 as i32)) as u32);
    }
    tbl = (((*(mem_addr)).hostptr) as *mut hfi_queue_table);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(tbl)).qtbl_hdr)) as *mut hfi_queue_table_header)).version)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(tbl)).qtbl_hdr)) as *mut hfi_queue_table_header)).size)) as *mut u32, (((210 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(tbl)).qtbl_hdr)) as *mut hfi_queue_table_header)).qhdr0_offset)) as *mut u32, (((6 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(tbl)).qtbl_hdr)) as *mut hfi_queue_table_header)).qhdr_size)) as *mut u32, (((12 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(tbl)).qtbl_hdr)) as *mut hfi_queue_table_header)).num_q)) as *mut u32, (((3 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(tbl)).qtbl_hdr)) as *mut hfi_queue_table_header)).num_active_q)) as *mut u32, (((3 as i32)) as u32));
    memset((((((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset(((0 as i32)) as isize))) as *mut hfi_queue_header)) as *mut core::ffi::c_void), (0 as i32), (816u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            hdr = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((i) as isize))) as *mut hfi_queue_header);
            core::ptr::write_unaligned(((&raw mut (*(hdr)).start_addr)) as *mut u32, (((((((*(mem_addr)).gmuaddr) as u64)).wrapping_add((((848 as u64)).wrapping_add(((((i).wrapping_mul((4096 as i32)))) as u64)))))) as u32));
            core::ptr::write_unaligned(((&raw mut (*(hdr)).r#type)) as *mut u32, ((((((*((((&raw mut (queue))) as *mut __anon_rec_caf2e3eb701e)).wrapping_offset((i) as isize))).idx) & ((((255 as i32)) as u32)))) | (((((((*((((&raw mut (queue))) as *mut __anon_rec_caf2e3eb701e)).wrapping_offset((i) as isize))).pri) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32)))));
            core::ptr::write_unaligned(((&raw mut (*(hdr)).status)) as *mut u32, ((*((((&raw mut (queue))) as *mut __anon_rec_caf2e3eb701e)).wrapping_offset((i) as isize))).status);
            core::ptr::write_unaligned(((&raw mut (*(hdr)).queue_size)) as *mut u32, (((1024 as i32)) as u32));
        }
    }
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hfi: *mut a6xx_hfi = (((&raw mut (*(gmu)).hfi)) as *mut a6xx_hfi);
    if IS_ERR_OR_NULL((((*(hfi)).hfi_mem) as *const core::ffi::c_void)) {
        (*(hfi)).hfi_mem = reserve_gmu_kernel_block(gmu, (0 as u32), (((13144 as u64)) as u32), (((4 as i32)) as u32), (0 as u32));
        if (!(__kforge_is_err((((*(hfi)).hfi_mem) as *const core::ffi::c_void)))) {
            init_queues(adreno_dev);
        }
    }
    return PTR_ERR_OR_ZERO((((*(hfi)).hfi_mem) as *const core::ffi::c_void));
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_receive_ack_cmd(mut gmu: *mut a6xx_gmu_device, mut rcvd: *mut core::ffi::c_void, mut ret_cmd: *mut pending_cmd) -> i32 {
    let mut adreno_dev: *mut adreno_device = a6xx_gmu_to_adreno(gmu);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ack: *mut u32 = ((rcvd) as *mut u32);
    let mut hdr: u32 = (*(ack).wrapping_offset(((0 as i32)) as isize));
    let mut req_hdr: u32 = (*(ack).wrapping_offset(((1 as i32)) as isize));
    if ((ret_cmd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut pending_cmd))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (({ let __lp = ((&raw mut (*(ret_cmd)).sent_hdr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((524288 as u64)))) as u32))); *__lp = __nv; __nv }) == ({ let __old = req_hdr; let __nv = (__old & ((((!((524288 as u64)))) as u32))); req_hdr = __nv; __nv })) {
        memcpy((((((&raw mut (*(ret_cmd)).results)) as *mut [u32; 19])) as *mut core::ffi::c_void), ((ack) as *const core::ffi::c_void), ((((((((hdr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((2 as i32)) as u32))) as u64));
        return (0 as i32);
    }
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_receive_ack_cmd\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"HFI ACK: Cannot find sender for 0x%8.8x Waiter: 0x%8.8x\n\0".as_ptr()) as *const u8), req_hdr, (*(ret_cmd)).sent_hdr);
 };
        }
    }
    gmu_core_fault_snapshot(device, (((4 as i32)) as u32));
    return ((19 as i32)).wrapping_neg();
}

// source line 261
unsafe extern "C" fn a6xx_hfi_send_cmd_wait_inline(mut adreno_dev: *mut adreno_device, mut data: *mut core::ffi::c_void, mut size_bytes: u32, mut ret_cmd: *mut pending_cmd) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rc: i32 = 0 as i32;
    let mut cmd: *mut u32 = ((data) as *mut u32);
    let mut hfi: *mut a6xx_hfi = (((&raw mut (*(gmu)).hfi)) as *mut a6xx_hfi);
    let mut seqnum: u32 = ((atomic_inc_return((((&raw mut (*(hfi)).seqnum)) as *mut atomic_t))) as u32);
    (*(cmd)) = (((((({ {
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
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ({ {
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
((((((((size_bytes) >> (((2 as i32)) as u32))) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | ((((*(cmd))) as u64)))) as u32);
    if ((ret_cmd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut pending_cmd))) {
        return a6xx_hfi_cmdq_write(adreno_dev, cmd, size_bytes);
    }
    (*(ret_cmd)).sent_hdr = (*(cmd).wrapping_offset(((0 as i32)) as isize));
    rc = a6xx_hfi_cmdq_write(adreno_dev, cmd, size_bytes);
    if (rc) != 0 {
        return rc;
    }
    rc = gmu_core_timed_poll_check(device, (((129426 as i32)) as u32), (((1 as u64)) as u32), (((1000 as i32)) as u32), (((1 as u64)) as u32));
    if (rc) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Timed out waiting on ack for 0x%8.8x (id %d, sequence %d)\n\0".as_ptr()) as *const u8), (*(cmd).wrapping_offset(((0 as i32)) as isize)), (((*(cmd))) & ((((255 as i32)) as u32))), (((((*(cmd))) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))));
 };
        gmu_core_fault_snapshot(device, (((5 as i32)) as u32));
        return rc;
    }
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (((1 as u64)) as u32));
    rc = a6xx_hfi_process_queue(gmu, (((1 as i32)) as u32), ret_cmd);
    return rc;
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_send_generic_req(mut adreno_dev: *mut adreno_device, mut cmd: *mut core::ffi::c_void, mut size_bytes: u32) -> i32 {
    let mut ret_cmd: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut rc: i32 = 0 as i32;
    memset((((((&raw mut (ret_cmd))) as *mut pending_cmd)) as *mut core::ffi::c_void), (0 as i32), (128u64));
    rc = a6xx_hfi_send_cmd_wait_inline(adreno_dev, cmd, size_bytes, (((&raw mut (ret_cmd))) as *mut pending_cmd));
    if (rc) != 0 {
        return rc;
    }
    if ((*((((&raw mut (ret_cmd).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) != 0 {
        let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"HFI ACK failure: Req=0x%8.8X, Result=0x%8.8X\n\0".as_ptr()) as *const u8), (*((((&raw mut (ret_cmd).results)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (ret_cmd).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
        gmu_core_fault_snapshot(device, (((6 as i32)) as u32));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 326
unsafe extern "C" fn a6xx_hfi_send_gmu_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut cmd: hfi_gmu_init_cmd = { let mut __init: hfi_gmu_init_cmd = core::mem::zeroed();
__init.seg_id = (0 as u32);
__init.dbg_buffer_addr = (*((*(gmu)).dump_mem)).gmuaddr;
__init.dbg_buffer_size = (((*((*(gmu)).dump_mem)).size) as u32);
__init.boot_state = (((1 as i32)) as u32);
__init };
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (0 as i32), (20u64));
    if (ret) != 0 {
        return ret;
    }
    return a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_gmu_init_cmd)) as *mut core::ffi::c_void), (((20u64)) as u32));
}

// source line 344
unsafe extern "C" fn a6xx_hfi_get_fw_version(mut adreno_dev: *mut adreno_device, mut expected_ver: u32, mut ver: *mut u32) -> i32 {
    let mut cmd: hfi_fw_version_cmd = { let mut __init: hfi_fw_version_cmd = core::mem::zeroed();
__init.supported_ver = expected_ver;
__init };
    let mut rc: i32 = 0 as i32;
    let mut ret_cmd: pending_cmd = core::mem::zeroed::<pending_cmd>();
    rc = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (1 as i32), (8u64));
    if (rc) != 0 {
        return rc;
    }
    memset((((((&raw mut (ret_cmd))) as *mut pending_cmd)) as *mut core::ffi::c_void), (0 as i32), (128u64));
    rc = a6xx_hfi_send_cmd_wait_inline(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_fw_version_cmd)) as *mut core::ffi::c_void), (((8u64)) as u32), (((&raw mut (ret_cmd))) as *mut pending_cmd));
    if (rc) != 0 {
        return rc;
    }
    rc = (((*((((&raw mut (ret_cmd).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    if (!((rc) != 0)) {
        (*(ver)) = (*((((&raw mut (ret_cmd).results)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    } else {
        { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"gmu get fw ver failed with error=%d\n\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_send_core_fw_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut cmd: hfi_core_fw_start_cmd = { let mut __init: hfi_core_fw_start_cmd = core::mem::zeroed();
__init.handle = (0 as u32);
__init };
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (14 as i32), (8u64));
    if (ret) != 0 {
        return ret;
    }
    return a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_core_fw_start_cmd)) as *mut core::ffi::c_void), (((8u64)) as u32));
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_send_feature_ctrl(mut adreno_dev: *mut adreno_device, mut feature: u32, mut enable: u32, mut data: u32) -> i32 {
    let mut cmd: hfi_feature_ctrl_cmd = { let mut __init: hfi_feature_ctrl_cmd = core::mem::zeroed();
__init.feature = feature;
__init.enable = enable;
__init.data = data;
__init };
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (11 as i32), (16u64));
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_feature_ctrl_cmd)) as *mut core::ffi::c_void), (((16u64)) as u32));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to %s feature %s (%d)\n\0".as_ptr()) as *const u8), (if (enable) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), hfi_feature_to_string(feature), feature);
 };
    }
    return ret;
}

// source line 408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_send_set_value(mut adreno_dev: *mut adreno_device, mut r#type: u32, mut subtype: u32, mut data: u32) -> i32 {
    let mut cmd: hfi_set_value_cmd = { let mut __init: hfi_set_value_cmd = core::mem::zeroed();
__init.r#type = r#type;
__init.subtype = subtype;
__init.data = data;
__init };
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (13 as i32), (16u64));
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_set_value_cmd)) as *mut core::ffi::c_void), (((16u64)) as u32));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to set HFI Value %d, %d to %d, error = %d\n\0".as_ptr()) as *const u8), r#type, subtype, data, ret);
 };
    }
    return ret;
}

// source line 430
unsafe extern "C" fn a6xx_hfi_send_dcvstbl_v1(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut table: *mut hfi_dcvstable_cmd = (((&raw mut ((*(gmu)).hfi).dcvs_table)) as *mut hfi_dcvstable_cmd);
    let mut cmd: hfi_dcvstable_v1_cmd = { let mut __init: hfi_dcvstable_v1_cmd = core::mem::zeroed();
__init.gpu_level_num = core::ptr::read_unaligned(((&raw mut (*(table)).gpu_level_num)) as *const u32);
__init.gmu_level_num = core::ptr::read_unaligned(((&raw mut (*(table)).gmu_level_num)) as *const u32);
__init };
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    ret = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (4 as i32), (172u64));
    if (ret) != 0 {
        return ret;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(table)).gpu_level_num)) as *const u32)))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (cmd).gx_votes)) as *mut opp_desc)).wrapping_offset((i) as isize))).vote)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(table)).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((i) as isize))).vote)) as *const u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (cmd).gx_votes)) as *mut opp_desc)).wrapping_offset((i) as isize))).freq)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(table)).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((i) as isize))).freq)) as *const u32));
        }
    }
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (cmd).cx_votes)) as *mut opp_desc)).wrapping_offset(((0 as i32)) as isize))).vote)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(table)).cx_votes)) as *mut opp_desc)).wrapping_offset(((0 as i32)) as isize))).vote)) as *const u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (cmd).cx_votes)) as *mut opp_desc)).wrapping_offset(((0 as i32)) as isize))).freq)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(table)).cx_votes)) as *mut opp_desc)).wrapping_offset(((0 as i32)) as isize))).freq)) as *const u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (cmd).cx_votes)) as *mut opp_desc)).wrapping_offset(((1 as i32)) as isize))).vote)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(table)).cx_votes)) as *mut opp_desc)).wrapping_offset(((1 as i32)) as isize))).vote)) as *const u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (cmd).cx_votes)) as *mut opp_desc)).wrapping_offset(((1 as i32)) as isize))).freq)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(table)).cx_votes)) as *mut opp_desc)).wrapping_offset(((1 as i32)) as isize))).freq)) as *const u32));
    return a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_dcvstable_v1_cmd)) as *mut core::ffi::c_void), (((172u64)) as u32));
}

// source line 457
unsafe extern "C" fn a6xx_hfi_send_test(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut cmd: hfi_test_cmd = core::mem::zeroed::<hfi_test_cmd>();
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (5 as i32), (8u64));
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (cmd).data)) as *mut u32, (0 as u32));
    return a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_test_cmd)) as *mut core::ffi::c_void), (((8u64)) as u32));
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_a6xx_receive_err_req(mut gmu: *mut a6xx_gmu_device, mut rcvd: *mut core::ffi::c_void) {
    let mut device: *mut kgsl_device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).gpucore)).gpudev;
    let mut ticks: u64 = (((*(gpudev)).read_alwayson).unwrap_unchecked())({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    let mut cmd: *mut hfi_err_cmd = ((rcvd) as *mut hfi_err_cmd);
    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"HFI Error Received: %d %d %.16s\n\0".as_ptr()) as *const u8), ((((core::ptr::read_unaligned(((&raw mut (*(cmd)).error_code)) as *const u32)) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32))), ((core::ptr::read_unaligned(((&raw mut (*(cmd)).error_code)) as *const u32)) & ((((65535 as i32)) as u32))), (((((&raw mut (*(cmd)).data)) as *mut u32)) as *mut u8));
 };
    {
        if (((((((*(device)).gmu_core).gf_panic) as u64)) & ((128 as u64)))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU always on ticks: %llx\n\0".as_ptr()) as *const u8), ticks);
 };
            {
                __kabi_asm_msm_kgsl_adreno_a6xx_hfi_95();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_a6xx_receive_debug_req(mut gmu: *mut a6xx_gmu_device, mut rcvd: *mut core::ffi::c_void) {
    let mut device: *mut kgsl_device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut cmd: *mut hfi_debug_cmd = ((rcvd) as *mut hfi_debug_cmd);
    {  };
}

// source line 496
unsafe extern "C" fn a6xx_hfi_v1_receiver(mut gmu: *mut a6xx_gmu_device, mut rcvd: *mut u32, mut ret_cmd: *mut pending_cmd) {
    let mut device: *mut kgsl_device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    if (((((((*(rcvd).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)))) == ((((2 as i32)) as u32))) {
        a6xx_receive_ack_cmd(gmu, ((rcvd) as *mut core::ffi::c_void), ret_cmd);
        return;
    }
    match (((((*(rcvd).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) as i128) {
        100 => '__kf_sw_1: {
            adreno_a6xx_receive_err_req(gmu, ((rcvd) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        101 => '__kf_sw_1: {
            adreno_a6xx_receive_debug_req(gmu, ((rcvd) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"HFI V1 request %d not supported\n\0".as_ptr()) as *const u8), (((*(rcvd).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32))));
 };
            break '__kf_sw_1;
        },
    }
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_process_queue(mut gmu: *mut a6xx_gmu_device, mut queue_idx: u32, mut ret_cmd: *mut pending_cmd) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut rcvd: [u32; 19] = core::mem::zeroed::<[u32; 19]>();
    '__kf_loop_1: while ((a6xx_hfi_queue_read(gmu, queue_idx, (((&raw mut (rcvd))) as *mut u32), (((76u64)) as u32))) > ((0 as i32))) {
        if ((((((((*(gmu)).ver).hfi) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32)))) < ((((2 as i32)) as u32))) {
            a6xx_hfi_v1_receiver(gmu, (((&raw mut (rcvd))) as *mut u32), ret_cmd);
            continue '__kf_loop_1;
        }
        if (((((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
            let mut ret: i32 = a6xx_receive_ack_cmd(gmu, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void), ret_cmd);
            if (ret) != 0 {
                return ret;
            }
            continue '__kf_loop_1;
        }
        match (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) as i128) {
            100 => '__kf_sw_2: {
                adreno_a6xx_receive_err_req(gmu, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
                break '__kf_sw_2;
            },
            101 => '__kf_sw_2: {
                adreno_a6xx_receive_debug_req(gmu, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"HFI request %d not supported\n\0".as_ptr()) as *const u8), (((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32))));
 };
                break '__kf_sw_2;
            },
        }
    }
    return (0 as i32);
}

// source line 563
unsafe extern "C" fn a6xx_hfi_verify_fw_version(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut result: i32 = 0 as i32;
    let mut ver: u32 = 0 as u32;
    let mut major: u32 = 0 as u32;
    let mut minor: u32 = 0 as u32;
    if ((((*(gmu)).ver).core) != ((0 as u32))) {
        return (0 as i32);
    }
    major = (*(a6xx_core)).gmu_major;
    minor = (*(a6xx_core)).gmu_minor;
    result = a6xx_hfi_get_fw_version(adreno_dev, ((((((major) & ((((15 as i32)) as u32)))) << (((28 as i32)) as u32))) | (((((minor) & ((((4095 as i32)) as u32)))) << (((16 as i32)) as u32)))), (((&raw mut (ver))) as *mut u32));
    if (result) != 0 {
        {
            #[unsafe(link_section = ".data..read_mostly")]
            #[used(compiler)]
            static mut __print_once: bool = false;
            if (!(__print_once)) {
                __print_once = ((1 as i32)) != 0;
                { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Failed to get FW version via HFI\n\0".as_ptr()) as *const u8));
 };
            }
        }
        return result;
    }
    if ((major) != (((((ver) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32))))) {
        #[unsafe(link_section = ".data..read_mostly")]
        #[used(compiler)]
        static mut __print_once: bool = false;
        if (!(__print_once)) {
            __print_once = ((1 as i32)) != 0;
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"FW Major Error: Wanted %d, got %d\n\0".as_ptr()) as *const u8), major, ((((ver) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32))));
 };
        }
    }
    if ((minor) > (((((ver) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32))))) {
        #[unsafe(link_section = ".data..read_mostly")]
        #[used(compiler)]
        static mut __print_once: bool = false;
        if (!(__print_once)) {
            __print_once = ((1 as i32)) != 0;
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"FW Minor Error: Wanted < %d, got %d\n\0".as_ptr()) as *const u8), ((((ver) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32))), minor);
 };
        }
    }
    ((*(gmu)).ver).core = ver;
    return (0 as i32);
}

// source line 603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_send_bcl_feature_ctrl(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!((*(adreno_dev)).bcl_enabled)) {
        return (0 as i32);
    }
    ret = a6xx_hfi_send_feature_ctrl(adreno_dev, (((11 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    return ret;
}

// source line 615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_send_lm_feature_ctrl(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut req: hfi_set_value_cmd = core::mem::zeroed::<hfi_set_value_cmd>();
    let mut slope: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    if (!((*(adreno_dev)).lm_enabled)) {
        return (0 as i32);
    }
    memset((((((&raw mut (req))) as *mut hfi_set_value_cmd)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    nvmem_cell_read_u32((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((b"isense_slope\0".as_ptr()) as *const u8), (((&raw mut (slope))) as *mut u32));
    ret = _CMD_MSG_HDR((((&raw mut (req).hdr)) as *mut u32), (13 as i32), (16u64));
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (req).r#type)) as *mut u32, (((115 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (req).subtype)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (req).data)) as *mut u32, slope);
    ret = a6xx_hfi_send_feature_ctrl(adreno_dev, (((7 as i32)) as u32), (((1 as i32)) as u32), ((*(device)).pwrctrl).throttle_mask);
    if (!((ret) != 0)) {
        ret = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (req))) as *mut hfi_set_value_cmd)) as *mut core::ffi::c_void), (((16u64)) as u32));
    }
    return ret;
}

// source line 646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_send_acd_feature_ctrl(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    if (*(adreno_dev)).acd_enabled {
        ret = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut ((*(gmu)).hfi).acd_table)) as *mut hfi_acd_table_cmd)) as *mut core::ffi::c_void), (((276u64)) as u32));
        if (!((ret) != 0)) {
            ret = a6xx_hfi_send_feature_ctrl(adreno_dev, (((12 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        }
    }
    return ret;
}

// source line 662
unsafe extern "C" fn reset_hfi_queues(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut mem_addr: *mut kgsl_memdesc = ((*(gmu)).hfi).hfi_mem;
    let mut tbl: *mut hfi_queue_table = (((*(mem_addr)).hostptr) as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            hdr = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((i) as isize))) as *mut hfi_queue_header);
            if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).status)) as *const u32)) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            core::ptr::write_volatile(((&raw mut (*(hdr)).read_index)) as *mut u32, core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32));
        }
    }
}

// source line 681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut result: i32 = 0 as i32;
    '__lbl_err: {
        gmu = to_a6xx_gmu(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        reset_hfi_queues(adreno_dev);
        if (((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0)) {
            result = a6xx_hfi_send_gmu_init(adreno_dev);
            if (result) != 0 {
                break '__lbl_err;
            }
        }
        result = a6xx_hfi_verify_fw_version(adreno_dev);
        if (result) != 0 {
            break '__lbl_err;
        }
        if ((((((((*(gmu)).ver).hfi) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32)))) < ((((2 as i32)) as u32))) {
            result = a6xx_hfi_send_dcvstbl_v1(adreno_dev);
        } else {
            result = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut ((*(gmu)).hfi).dcvs_table)) as *mut hfi_dcvstable_cmd)) as *mut core::ffi::c_void), (((236u64)) as u32));
        }
        if (result) != 0 {
            break '__lbl_err;
        }
        result = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut ((*(gmu)).hfi).bw_table)) as *mut hfi_bwtable_cmd)) as *mut core::ffi::c_void), (((640u64)) as u32));
        if (result) != 0 {
            break '__lbl_err;
        }
        if ((((((((*(gmu)).ver).hfi) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32)))) >= ((((2 as i32)) as u32))) {
            result = a6xx_hfi_send_acd_feature_ctrl(adreno_dev);
            if (result) != 0 {
                break '__lbl_err;
            }
            result = a6xx_hfi_send_lm_feature_ctrl(adreno_dev);
            if (result) != 0 {
                break '__lbl_err;
            }
            result = a6xx_hfi_send_bcl_feature_ctrl(adreno_dev);
            if (result) != 0 {
                break '__lbl_err;
            }
            result = a6xx_hfi_send_core_fw_start(adreno_dev);
            if (result) != 0 {
                break '__lbl_err;
            }
        } else {
            if ((((((*(adreno_dev)).quirks) as u64)) & ((32 as u64)))) != 0 {
                result = a6xx_hfi_send_test(adreno_dev);
                if (result) != 0 {
                    break '__lbl_err;
                }
            }
        }
        set_bit((((2 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        result = kgsl_pwrctrl_setup_default_votes(device);
    } // label: err
    if (result) != 0 {
        a6xx_hfi_stop(adreno_dev);
    }
    return result;
    0 as i32
}

// source line 754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_stop(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_pwrctrl_axi(device, ((0 as i32)) != 0);
    clear_bit((((2 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    let mut status: u32 = (0 as u32);
    gmu_core_regread(device, (((129426 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (((32774 as u64)) as u32));
    if (((((status) as u64)) & ((4 as u64)))) != 0 {
        a6xx_hfi_process_queue(gmu, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut pending_cmd));
    }
    if (((((status) as u64)) & ((32768 as u64)))) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_hfi_irq_handler\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU CM3 fault interrupt received\n\0".as_ptr()) as *const u8));
 };
            }
        }
        atomic_set((((&raw mut (*(gmu)).cm3_fault)) as *mut atomic_t), (1 as i32));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
    }
    if (((((status) as u64)) & ((!((32774 as u64)))))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_hfi_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unhandled HFI interrupts 0x%lx\n\0".as_ptr()) as *const u8), ((((status) as u64)) & ((!((32774 as u64))))));
 };
        }
    }
    return (((1 as i32)) as u32);
}

