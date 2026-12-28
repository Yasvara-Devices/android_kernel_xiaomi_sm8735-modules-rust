// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_eventlog
// Source: qcom/opensource/graphics-kernel/kgsl_eventlog.c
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
    pub static mut lock: spinlock = unsafe { core::mem::zeroed() };
    pub static mut kgsl_eventlog: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut eventlog_wptr: i32 = 0 as i32;
}
use __globals::lock;
use __globals::kgsl_eventlog;
use __globals::eventlog_wptr;

// source line 56
unsafe extern "C" fn add_skip_header(mut offset: u32) {
    let mut header: *mut kgsl_log_header = (((((kgsl_eventlog) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut kgsl_log_header);
    (*(header)).magic = (2881137594 as u32);
    (*(header)).time = local_clock();
    (*(header)).pid = (0 as i32);
    (*(header)).event = (((1 as u64)) as u32);
    (*(header)).size = (((((98280 as u64)).wrapping_sub(((offset) as u64)))) as u32);
}

// source line 67
unsafe extern "C" fn kgsl_eventlog_alloc(mut eventid: u16, mut size: u32) -> *mut core::ffi::c_void {
    let mut header: *mut kgsl_log_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_log_header);
    let mut datasize: u32 = ((((((size) as u64)).wrapping_add((24u64)))) as u32);
    let mut flags: u64 = 0 as u64;
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(kgsl_eventlog).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((((((((eventlog_wptr) as u32)).wrapping_add(datasize))) as u64)) > ((98280 as u64))) {
        add_skip_header(((eventlog_wptr) as u32));
        eventlog_wptr = ((datasize) as i32);
        data = kgsl_eventlog;
    } else {
        data = (((kgsl_eventlog) as *mut u8).wrapping_offset((eventlog_wptr) as isize) as *mut core::ffi::c_void);
        { let __old = eventlog_wptr; let __nv = __old.wrapping_add(((datasize) as i32)); eventlog_wptr = __nv; __nv };
    }
    spin_unlock_irqrestore((((&raw mut (lock))) as *mut spinlock), flags);
    header = ((data) as *mut kgsl_log_header);
    (*(header)).magic = (2881137594 as u32);
    (*(header)).time = local_clock();
    (*(header)).pid = (*(get_current())).pid;
    (*(header)).event = (({ {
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
((((eventid) as u64)) & ((65535 as u64))) } }) as u32);
    (*(header)).size = size;
    return (((data) as *mut u8).wrapping_offset(((24u64)) as isize) as *mut core::ffi::c_void);
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_eventlog_init() {
    kgsl_eventlog = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((98304 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((98304 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    eventlog_wptr = (0 as i32);
    {
        spinlock_check((((&raw mut (lock))) as *mut spinlock));
        (*((((&raw mut (lock))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    kgsl_add_to_minidump(((b"KGSL_EVENTLOG\0".as_ptr()) as *mut u8), ((kgsl_eventlog) as u64), { let mut __x: u64 = ((kgsl_eventlog) as u64);
(if ((((__x).wrapping_sub(((549755813888 as u64)).wrapping_neg()))) < ((274877906944 as u64))) { ((((__x).wrapping_sub(((549755813888 as u64)).wrapping_neg()))).wrapping_add((({ (8u64);
memstart_addr }) as u64))) } else { ((__x).wrapping_sub(kimage_voffset)) }) }, (((98304 as i32)) as u64));
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_eventlog_exit() {
    kgsl_remove_from_minidump(((b"KGSL_EVENTLOG\0".as_ptr()) as *mut u8), ((kgsl_eventlog) as u64), { let mut __x: u64 = ((kgsl_eventlog) as u64);
(if ((((__x).wrapping_sub(((549755813888 as u64)).wrapping_neg()))) < ((274877906944 as u64))) { ((((__x).wrapping_sub(((549755813888 as u64)).wrapping_neg()))).wrapping_add((({ (8u64);
memstart_addr }) as u64))) } else { ((__x).wrapping_sub(kimage_voffset)) }) }, (((98304 as i32)) as u64));
    kfree(((kgsl_eventlog) as *const core::ffi::c_void));
    kgsl_eventlog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    eventlog_wptr = (0 as i32);
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_kgsl_fire_event(mut id: u32, mut ts: u32, mut r#type: u32, mut age: u32) {
    let mut entry: *mut __anon_rec_649f6a196a3a = ((kgsl_eventlog_alloc((((2 as i32)) as u16), (((16u64)) as u32))) as *mut __anon_rec_649f6a196a3a);
    if (!(!(entry).is_null())) {
        return;
    }
    (*(entry)).id = id;
    (*(entry)).ts = ts;
    (*(entry)).r#type = r#type;
    (*(entry)).age = age;
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_kgsl_cmdbatch_submitted_event(mut id: u32, mut ts: u32, mut prio: u32, mut flags: u64) {
    let mut entry: *mut __anon_rec_86abb796bede = ((kgsl_eventlog_alloc((((3 as i32)) as u16), (((24u64)) as u32))) as *mut __anon_rec_86abb796bede);
    if (!(!(entry).is_null())) {
        return;
    }
    (*(entry)).id = id;
    (*(entry)).ts = ts;
    (*(entry)).prio = prio;
    (*(entry)).flags = flags;
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_kgsl_cmdbatch_retired_event(mut id: u32, mut ts: u32, mut prio: u32, mut flags: u64, mut start: u64, mut retire: u64) {
    let mut entry: *mut __anon_rec_6615a9a962de = ((kgsl_eventlog_alloc((((4 as i32)) as u16), (((40u64)) as u32))) as *mut __anon_rec_6615a9a962de);
    if (!(!(entry).is_null())) {
        return;
    }
    (*(entry)).id = id;
    (*(entry)).ts = ts;
    (*(entry)).prio = prio;
    (*(entry)).flags = flags;
    (*(entry)).start = start;
    (*(entry)).retire = retire;
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_kgsl_syncpoint_fence_event(mut id: u32, mut fence_name: *mut u8) {
    let mut entry: *mut __anon_rec_5fc4c0f2d0ba = ((kgsl_eventlog_alloc((((5 as i32)) as u16), (((80u64)) as u32))) as *mut __anon_rec_5fc4c0f2d0ba);
    if (!(!(entry).is_null())) {
        return;
    }
    (*(entry)).id = id;
    memset((((((&raw mut (*(entry)).name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (74u64));
    sized_strscpy((((&raw mut (*(entry)).name)) as *mut u8), ((fence_name) as *const u8), (74 as u64));
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_kgsl_syncpoint_fence_expire_event(mut id: u32, mut fence_name: *mut u8) {
    let mut entry: *mut __anon_rec_dd89a55e89ba = ((kgsl_eventlog_alloc((((6 as i32)) as u16), (((80u64)) as u32))) as *mut __anon_rec_dd89a55e89ba);
    if (!(!(entry).is_null())) {
        return;
    }
    (*(entry)).id = id;
    memset((((((&raw mut (*(entry)).name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (74u64));
    sized_strscpy((((&raw mut (*(entry)).name)) as *mut u8), ((fence_name) as *const u8), (74 as u64));
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_kgsl_timeline_fence_alloc_event(mut id: u32, mut seqno: u64) {
    let mut entry: *mut __anon_rec_ff049c5e31fe = ((kgsl_eventlog_alloc((((7 as i32)) as u16), (((16u64)) as u32))) as *mut __anon_rec_ff049c5e31fe);
    if (!(!(entry).is_null())) {
        return;
    }
    (*(entry)).id = id;
    (*(entry)).seqno = seqno;
}

// source line 229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_kgsl_timeline_fence_release_event(mut id: u32, mut seqno: u64) {
    let mut entry: *mut __anon_rec_8a85a660593a = ((kgsl_eventlog_alloc((((8 as i32)) as u16), (((16u64)) as u32))) as *mut __anon_rec_8a85a660593a);
    if (!(!(entry).is_null())) {
        return;
    }
    (*(entry)).id = id;
    (*(entry)).seqno = seqno;
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_snapshot_eventlog_buffer(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut hdr: *mut kgsl_snapshot_eventlog = ((buf) as *mut kgsl_snapshot_eventlog);
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    if (!(!(kgsl_eventlog).is_null())) {
        return (0 as u64);
    }
    if ((remain) < ((98312 as u64))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: Not enough memory for eventlog\n\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(hdr)).size)) as *mut u32, (((98304 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hdr)).r#type)) as *mut u16, (((1 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(hdr)).version)) as *mut u16, (0 as u16));
    memcpy(((data) as *mut core::ffi::c_void), ((kgsl_eventlog) as *const core::ffi::c_void), (((98304 as i32)) as u64));
    return (98312 as u64);
}

