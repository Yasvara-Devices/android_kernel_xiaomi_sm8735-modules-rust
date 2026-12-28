// ===========================================================================
// LAYER 1: Module Core Logic — qti_smmu_proxy_pvm
// Source: qcom/opensource/securemsm-kernel/smmu-proxy/qti-smmu-proxy-pvm.c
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
    pub static mut msgq_hdl: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    #[unsafe(no_mangle)]
    pub static mut sender_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static smmu_proxy_dev_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.unlocked_ioctl = Some(smmu_proxy_dev_ioctl);
__init.compat_ioctl = (Option::<unsafe extern "C" fn(*mut file, u32, u64) -> i64>::None);
__init } };
    pub static smmu_proxy_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 115u8;
__init[0].compatible[1] = 109u8;
__init[0].compatible[2] = 109u8;
__init[0].compatible[3] = 117u8;
__init[0].compatible[4] = 45u8;
__init[0].compatible[5] = 112u8;
__init[0].compatible[6] = 114u8;
__init[0].compatible[7] = 111u8;
__init[0].compatible[8] = 120u8;
__init[0].compatible[9] = 121u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 115u8;
__init[0].compatible[12] = 101u8;
__init[0].compatible[13] = 110u8;
__init[0].compatible[14] = 100u8;
__init[0].compatible[15] = 101u8;
__init[0].compatible[16] = 114u8;
__init } };
    pub static mut smmu_proxy_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(sender_probe_handler);
__init.driver.name = ((b"qti-smmu-proxy\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (smmu_proxy_match_table))) as *const of_device_id);
__init } };
}
use __globals::msgq_hdl;
pub use __globals::sender_mutex;
use __globals::smmu_proxy_dev_fops;
use __globals::smmu_proxy_match_table;
use __globals::smmu_proxy_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, init_smmu_proxy_driver");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_smmu_proxy_switch_sid: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad smmu_proxy_switch_sid ; .previous");

// source line 22
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smmu_proxy_unmap(mut data: *mut core::ffi::c_void) -> i32 {
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut req: *mut smmu_proxy_unmap_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smmu_proxy_unmap_req);
    let mut resp: *mut smmu_proxy_unmap_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smmu_proxy_unmap_resp);
    let mut retry_cnt: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ms: u64 = 0 as u64;
    '__lbl_out: {
        '__lbl_free_buf: {
            mutex_lock((((&raw mut (sender_mutex))) as *mut mutex));
            buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((240 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((240 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
            if (!(!(buf).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                { {
}
_printk(((b"\x013%s: Failed to allocate memory!\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_unmap\0".as_ptr()) as *const u8)) };
                break '__lbl_out;
            }
            req = ((buf) as *mut smmu_proxy_unmap_req);
            dmabuf = ((data) as *mut dma_buf);
            ret = mem_buf_dma_buf_get_memparcel_hdl(dmabuf, (((&raw mut (*(req)).hdl)) as *mut u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to get memparcel handle rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_unmap\0".as_ptr()) as *const u8), ret) };
                break '__lbl_free_buf;
            }
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(req)).hdr)) as *mut smmu_proxy_msg_hdr)).msg_type)) as *mut u32, (((2 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(req)).hdr)) as *mut smmu_proxy_msg_hdr)).msg_size)) as *mut u32, (((12u64)) as u32));
            ret = gh_msgq_send(msgq_hdl, ((req) as *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(req)).hdr)) as *mut smmu_proxy_msg_hdr)).msg_size)) as *const u32)) as u64), (0 as u64));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: failed to send message rc: %d hdl:0x%x\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_unmap\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*(req)).hdl)) as *const u32)) };
                break '__lbl_free_buf;
            }
            retry_cnt = (10 as i32);
            '__kf_loop_1: loop {
                '__kf_dw_1: {
                    ret = gh_msgq_recv(msgq_hdl, buf, (12u64), (((&raw mut (size))) as *mut u64), (0 as u64));
                    if ((ret) >= ((0 as i32))) {
                        break '__kf_loop_1;
                    }
                    if ((retry_cnt) == ((1 as i32))) {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"smmu_proxy_unmap\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: failed to receive message rc: %d hdl:0x%x\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_unmap\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*(req)).hdl)) as *const u32)) };
}
 };
                        break '__lbl_free_buf;
                    }
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"smmu_proxy_unmap\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: failed to receive message rc: %d, retry hdl:0x%x\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_unmap\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*(req)).hdl)) as *const u32)) };
}
 };
                    { let mut __ms: u64 = (((30 as i32)) as u64);
'__kf_loop_102: while ({ let __old = __ms; let __nv = (__old).wrapping_sub(1); __ms = __nv; __old }) != 0 {
    udelay((((1000 as i32)) as u64));
}
 };
                }
                if !(({ let __old = retry_cnt; let __nv = (__old).wrapping_sub(1); retry_cnt = __nv; __nv }) != 0) { break '__kf_loop_1; }
            }
            resp = ((buf) as *mut smmu_proxy_unmap_resp);
            if (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).ret)) as *const i32)) != 0 {
                ret = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).ret)) as *const i32);
                { {
}
_printk(((b"\x013%s: Unmap call failed on remote VM, rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_unmap\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).ret)) as *const i32)) };
            }
            if ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).msg_type)) as *const u32)) != ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: received incorrect msg (type: %d) for hdl:0x%x\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_unmap\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).msg_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(req)).hdl)) as *const u32)) };
            }
        } // label: free_buf
        kfree(((buf) as *const core::ffi::c_void));
    } // label: out
    mutex_unlock((((&raw mut (sender_mutex))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smmu_proxy_switch_sid(mut client_dev: *mut device, mut op: u32) -> i32 {
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut req: *mut smmu_proxy_switch_sid_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smmu_proxy_switch_sid_req);
    let mut resp: *mut smmu_proxy_switch_sid_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smmu_proxy_switch_sid_resp);
    let mut retry_cnt: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ms: u64 = 0 as u64;
    '__lbl_out: {
        '__lbl_free_buf: {
            mutex_lock((((&raw mut (sender_mutex))) as *mut mutex));
            buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((240 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((240 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
            if (!(!(buf).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                { {
}
_printk(((b"\x013%s: Failed to allocate memory!\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_switch_sid\0".as_ptr()) as *const u8)) };
                break '__lbl_out;
            }
            req = ((buf) as *mut smmu_proxy_switch_sid_req);
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(req)).hdr)) as *mut smmu_proxy_msg_hdr)).msg_type)) as *mut u32, (((5 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(req)).hdr)) as *mut smmu_proxy_msg_hdr)).msg_size)) as *mut u32, (((16u64)) as u32));
            ret = of_property_read_u32((((*(client_dev)).of_node) as *const device_node), ((b"qti,smmu-proxy-cb-id\0".as_ptr()) as *const u8), (((&raw mut (*(req)).cb_id)) as *mut u32));
            if (ret) != 0 {
                { {
}
_dev_err(((client_dev) as *const device), ((b"%s: Err reading 'qti,smmu-proxy-cb-id' rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_switch_sid\0".as_ptr()) as *const u8), ret);
 };
                break '__lbl_free_buf;
            }
            match ((op) as i128) {
                1 => '__kf_sw_1: {
                    core::ptr::write_unaligned(((&raw mut (*(req)).switch_dir)) as *mut u32, (((1 as i32)) as u32));
                    break '__kf_sw_1;
                },
                0 => '__kf_sw_1: {
                    core::ptr::write_unaligned(((&raw mut (*(req)).switch_dir)) as *mut u32, (0 as u32));
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_buf;
                },
            }
            ret = gh_msgq_send(msgq_hdl, ((req) as *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(req)).hdr)) as *mut smmu_proxy_msg_hdr)).msg_size)) as *const u32)) as u64), (0 as u64));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: failed to send switch message rc: %d cb_id: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_switch_sid\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*(req)).cb_id)) as *const u32)) };
                break '__lbl_free_buf;
            }
            retry_cnt = (10 as i32);
            '__kf_loop_2: loop {
                '__kf_dw_2: {
                    ret = gh_msgq_recv(msgq_hdl, buf, (12u64), (((&raw mut (size))) as *mut u64), (0 as u64));
                    if ((ret) >= ((0 as i32))) {
                        break '__kf_loop_2;
                    }
                    if ((retry_cnt) == ((1 as i32))) {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"smmu_proxy_switch_sid\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: failed to receive message rc: %d cb_id: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_switch_sid\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*(req)).cb_id)) as *const u32)) };
}
 };
                        break '__lbl_free_buf;
                    }
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"smmu_proxy_switch_sid\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: failed to receive message rc: %d, retry cb_id: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_switch_sid\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*(req)).cb_id)) as *const u32)) };
}
 };
                    { let mut __ms: u64 = (((30 as i32)) as u64);
'__kf_loop_103: while ({ let __old = __ms; let __nv = (__old).wrapping_sub(1); __ms = __nv; __old }) != 0 {
    udelay((((1000 as i32)) as u64));
}
 };
                }
                if !(({ let __old = retry_cnt; let __nv = (__old).wrapping_sub(1); retry_cnt = __nv; __nv }) != 0) { break '__kf_loop_2; }
            }
            resp = ((buf) as *mut smmu_proxy_switch_sid_resp);
            if (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).ret)) as *const i32)) != 0 {
                ret = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).ret)) as *const i32);
                { {
}
_printk(((b"\x013%s: Switch call failed on remote VM, rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_switch_sid\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).ret)) as *const i32)) };
            }
            if ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).msg_type)) as *const u32)) != ((((6 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: received incorrect msg (type: %d) for cb_id: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_switch_sid\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).msg_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(req)).cb_id)) as *const u32)) };
            }
        } // label: free_buf
        kfree(((buf) as *const core::ffi::c_void));
    } // label: out
    mutex_unlock((((&raw mut (sender_mutex))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smmu_proxy_map(mut client_dev: *mut device, mut proxy_iova: *mut sg_table, mut dmabuf: *mut dma_buf) -> i32 {
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut n_acl_entries: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vmids: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut perms: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut csf_version: csf_version = core::mem::zeroed::<csf_version>();
    let mut arg: mem_buf_lend_kernel_arg = core::mem::zeroed::<mem_buf_lend_kernel_arg>();
    let mut req: *mut smmu_proxy_map_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smmu_proxy_map_req);
    let mut resp: *mut smmu_proxy_map_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smmu_proxy_map_resp);
    let mut retry_cnt: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ms: u64 = 0 as u64;
    '__lbl_out: {
        '__lbl_free_buf: {
            ret = (0 as i32);
            vmids = { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (45 as i32);
__init[1] = (49 as i32);
__init };
            perms = { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (6 as i32);
__init[1] = (6 as i32);
__init };
            arg = { let mut __init: mem_buf_lend_kernel_arg = core::mem::zeroed();
__init.nr_acl_entries = (0 as u32);
__init };
            ret = smmu_proxy_get_csf_version((((&raw mut (csf_version))) as *mut csf_version));
            if (ret) != 0 {
                return ret;
            }
            n_acl_entries = (if (((csf_version).min_ver) == ((((1 as i32)) as u32))) { (2 as i32) } else { (1 as i32) });
            mutex_lock((((&raw mut (sender_mutex))) as *mut mutex));
            buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((240 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((240 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
            if (!(!(buf).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            if mem_buf_dma_buf_exclusive_owner(dmabuf) {
                (arg).vmids = (((&raw mut (vmids))) as *mut i32);
                (arg).perms = (((&raw mut (perms))) as *mut i32);
                (arg).nr_acl_entries = ((n_acl_entries) as u32);
                ret = mem_buf_lend(dmabuf, (((&raw mut (arg))) as *mut mem_buf_lend_kernel_arg));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s: Failed to lend buf rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_map\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_free_buf;
                }
            }
            req = ((buf) as *mut smmu_proxy_map_req);
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(req)).acl_desc)) as *mut gh_acl_desc)).n_acl_entries)) as *mut u32, ((n_acl_entries) as u32));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (n_acl_entries))) { break '__kf_loop_1; }
                    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(((&raw mut (*(req)).acl_desc)) as *mut gh_acl_desc)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset((i) as isize))).vmid)) as *mut u16, (((*((((&raw mut (vmids))) as *mut i32)).wrapping_offset((i) as isize))) as u16));
                    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(((&raw mut (*(req)).acl_desc)) as *mut gh_acl_desc)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset((i) as isize))).perms)) as *mut u8, (((*((((&raw mut (perms))) as *mut i32)).wrapping_offset((i) as isize))) as u8));
                }
            }
            ret = mem_buf_dma_buf_get_memparcel_hdl(dmabuf, (((&raw mut (*(req)).hdl)) as *mut u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to get memparcel handle rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_map\0".as_ptr()) as *const u8), ret) };
                break '__lbl_free_buf;
            }
            ret = of_property_read_u32((((*(client_dev)).of_node) as *const device_node), ((b"qti,smmu-proxy-cb-id\0".as_ptr()) as *const u8), (((&raw mut (*(req)).cb_id)) as *mut u32));
            if (ret) != 0 {
                { {
}
_dev_err(((client_dev) as *const device), ((b"%s: Err reading 'qti,smmu-proxy-cb-id' rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_map\0".as_ptr()) as *const u8), ret);
 };
                break '__lbl_free_buf;
            }
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(req)).hdr)) as *mut smmu_proxy_msg_hdr)).msg_type)) as *mut u32, (0 as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(req)).hdr)) as *mut smmu_proxy_msg_hdr)).msg_size)) as *mut u32, (((((20 as u64)).wrapping_add(((((n_acl_entries) as u64)).wrapping_mul((4 as u64)))))) as u32));
            ret = gh_msgq_send(msgq_hdl, ((req) as *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(req)).hdr)) as *mut smmu_proxy_msg_hdr)).msg_size)) as *const u32)) as u64), (0 as u64));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: failed to send message rc: %d hdl:0x%x\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_map\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*(req)).hdl)) as *const u32)) };
                break '__lbl_free_buf;
            }
            retry_cnt = (10 as i32);
            resp = ((buf) as *mut smmu_proxy_map_resp);
            flags = (0 as u64);
            '__kf_loop_2: loop {
                '__kf_dw_2: {
                    ret = gh_msgq_recv(msgq_hdl, buf, (28u64), (((&raw mut (size))) as *mut u64), flags);
                    if ((ret) >= ((0 as i32))) {
                        if (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).ret)) as *const i32)) != 0 {
                            ret = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).ret)) as *const i32);
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"smmu_proxy_map\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Map call failed on remote VM, rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_map\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).ret)) as *const i32)) };
}
 };
                            break '__lbl_free_buf;
                        }
                        if ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).msg_type)) as *const u32)) != ((((1 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013%s: received incorrect msg (type: %d) for hdl:0x%x\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_map\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(resp)).hdr)) as *mut smmu_proxy_resp_hdr)).msg_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(req)).hdl)) as *const u32)) };
                            flags = (4294967296 as u64);
                        } else {
                            break '__kf_loop_2;
                        }
                    }
                    if ((retry_cnt) == ((1 as i32))) {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"smmu_proxy_map\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: failed to receive message rc: %d hdl:0x%x\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_map\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*(req)).hdl)) as *const u32)) };
}
 };
                        break '__lbl_free_buf;
                    }
                    { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"smmu_proxy_map\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: failed to receive message rc: %d, retry hdl:0x%x\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_map\0".as_ptr()) as *const u8), ret, core::ptr::read_unaligned(((&raw mut (*(req)).hdl)) as *const u32)) };
}
 };
                    { let mut __ms: u64 = (((30 as i32)) as u64);
'__kf_loop_103: while ({ let __old = __ms; let __nv = (__old).wrapping_sub(1); __ms = __nv; __old }) != 0 {
    udelay((((1000 as i32)) as u64));
}
 };
                }
                if !(({ let __old = retry_cnt; let __nv = (__old).wrapping_sub(1); retry_cnt = __nv; __nv }) != 0) { break '__kf_loop_2; }
            }
            ret = mem_buf_dma_buf_set_destructor(dmabuf, Some(smmu_proxy_unmap), ((dmabuf) as *mut core::ffi::c_void));
            if (ret) != 0 {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"smmu_proxy_map\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Failed to set vmperm destructor, rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_map\0".as_ptr()) as *const u8), ret) };
}
 };
                break '__lbl_free_buf;
            }
            (*((*(proxy_iova)).sgl)).dma_address = core::ptr::read_unaligned(((&raw mut (*(resp)).iova)) as *const u64);
            (*((*(proxy_iova)).sgl)).dma_length = ((core::ptr::read_unaligned(((&raw mut (*(resp)).mapping_len)) as *const u64)) as u32);
            (*(proxy_iova)).nents = (((1 as i32)) as u32);
        } // label: free_buf
        kfree(((buf) as *const core::ffi::c_void));
    } // label: out
    mutex_unlock((((&raw mut (sender_mutex))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smmu_proxy_unmap_nop(mut client_dev: *mut device, mut table: *mut sg_table, mut dmabuf: *mut dma_buf) {
}

// source line 337
unsafe extern "C" fn smmu_proxy_dev_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut dir: u32 = ((((cmd) >> (((30 as i32)) as u32))) & ((((3 as i32)) as u32)));
    let mut ioctl_arg: smmu_proxy_ioctl_arg = core::mem::zeroed::<smmu_proxy_ioctl_arg>();
    let mut ret: i32 = 0 as i32;
    if ((((((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) as u64)) > ((16u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (ioctl_arg))) as *mut smmu_proxy_ioctl_arg)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (!((((dir) & ((1 as u32)))) != 0)) {
        memset((((((&raw mut (ioctl_arg))) as *mut smmu_proxy_ioctl_arg)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    }
    match ((cmd) as i128) {
        2148553984 => '__kf_sw_1: {
            {
                let mut csf_version: *mut csf_version = (((&raw mut (ioctl_arg).csf_version)) as *mut csf_version);
                ret = smmu_proxy_get_csf_version(csf_version);
                if (ret) != 0 {
                    return ((ret) as i64);
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            return ((((25 as i32)).wrapping_neg()) as i64);
        },
    }
    if (((dir) & ((2 as u32)))) != 0 {
        if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (ioctl_arg))) as *mut smmu_proxy_ioctl_arg)) as *const core::ffi::c_void), ((((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) as u64))) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
    }
    return (0 as i64);
}

// source line 384
unsafe extern "C" fn sender_probe_handler(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut csf_version: csf_version = core::mem::zeroed::<csf_version>();
    '__lbl_free_msgq: {
        '__lbl_set_callbacks_null: {
            msgq_hdl = gh_msgq_register((10 as i32));
            if __kforge_is_err(((msgq_hdl) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((msgq_hdl) as *const core::ffi::c_void))) as i32);
                { {
}
_printk(((b"\x013%s: Queue registration failed rc: %ld!\n\0".as_ptr()) as *const u8), ((b"sender_probe_handler\0".as_ptr()) as *const u8), __kforge_ptr_err(((msgq_hdl) as *const core::ffi::c_void))) };
                return ret;
            }
            ret = smmu_proxy_get_csf_version((((&raw mut (csf_version))) as *mut csf_version));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to get CSF version rc: %d\n\0".as_ptr()) as *const u8), ((b"sender_probe_handler\0".as_ptr()) as *const u8), ret) };
                break '__lbl_free_msgq;
            }
            if (((((csf_version).arch_ver) == ((((2 as i32)) as u32)))) && ((((csf_version).max_ver) == ((0 as u32))))) {
                ret = qti_smmu_proxy_register_callbacks((Option::<unsafe extern "C" fn(*mut device, *mut sg_table, *mut dma_buf) -> i32>::None), (Option::<unsafe extern "C" fn(*mut device, *mut sg_table, *mut dma_buf)>::None));
            } else {
                if (((((csf_version).arch_ver) == ((((2 as i32)) as u32)))) && ((((csf_version).max_ver) == ((((5 as i32)) as u32))))) {
                    ret = qti_smmu_proxy_register_callbacks(Some(smmu_proxy_map), Some(smmu_proxy_unmap_nop));
                } else {
                    { {
}
_printk(((b"\x013%s: Invalid CSF version: %d.%d\n\0".as_ptr()) as *const u8), ((b"sender_probe_handler\0".as_ptr()) as *const u8), (csf_version).arch_ver, (csf_version).max_ver) };
                    break '__lbl_free_msgq;
                }
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to set SMMU proxy callbacks rc: %d\n\0".as_ptr()) as *const u8), ((b"sender_probe_handler\0".as_ptr()) as *const u8), ret) };
                break '__lbl_free_msgq;
            }
            ret = smmu_proxy_create_dev((((&raw const (smmu_proxy_dev_fops))) as *const file_operations));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to create character device rc: %d\n\0".as_ptr()) as *const u8), ((b"sender_probe_handler\0".as_ptr()) as *const u8), ret) };
                break '__lbl_set_callbacks_null;
            }
            return (0 as i32);
        } // label: set_callbacks_null
        qti_smmu_proxy_register_callbacks((Option::<unsafe extern "C" fn(*mut device, *mut sg_table, *mut dma_buf) -> i32>::None), (Option::<unsafe extern "C" fn(*mut device, *mut sg_table, *mut dma_buf)>::None));
    } // label: free_msgq
    gh_msgq_unregister(msgq_hdl);
    return ret;
    0 as i32
}

// source line 446
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn init_smmu_proxy_driver() -> i32 {
    return __platform_driver_register((((&raw mut (smmu_proxy_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"smmu_proxy_dlkm\0".as_ptr()) as *const u8));
}

