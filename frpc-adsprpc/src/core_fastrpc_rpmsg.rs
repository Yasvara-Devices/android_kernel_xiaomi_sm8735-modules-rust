// ===========================================================================
// LAYER 1: Module Core Logic — fastrpc_rpmsg
// Source: qcom/opensource/dsp-kernel/dsp/fastrpc_rpmsg.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_frpc_adsprpc_t1_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut domains: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"adsp\0".as_ptr()) as *const u8);
__init[1] = ((b"mdsp\0".as_ptr()) as *const u8);
__init[2] = ((b"sdsp\0".as_ptr()) as *const u8);
__init[3] = ((b"cdsp\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static fastrpc_rpmsg_of_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 102u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 115u8;
__init[0].compatible[8] = 116u8;
__init[0].compatible[9] = 114u8;
__init[0].compatible[10] = 112u8;
__init[0].compatible[11] = 99u8;
__init } };
    pub static mut fastrpc_driver: rpmsg_driver = unsafe { { let mut __init: rpmsg_driver = core::mem::zeroed();
__init.probe = Some(fastrpc_rpmsg_probe);
__init.remove = Some(fastrpc_rpmsg_remove);
__init.callback = Some(fastrpc_rpmsg_callback);
__init.drv.name = ((b"qcom,fastrpc\0".as_ptr()) as *const u8);
__init.drv.of_match_table = (((&raw const (fastrpc_rpmsg_of_match))) as *const of_device_id);
__init } };
}
use __globals::domains;
use __globals::fastrpc_rpmsg_of_match;
use __globals::fastrpc_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_frpc_adsprpc__of__fastrpc_rpmsg_of_match\n.set __mod_device_table__kmod_frpc_adsprpc__of__fastrpc_rpmsg_of_match, fastrpc_rpmsg_of_match\n.type __mod_device_table__kmod_frpc_adsprpc__of__fastrpc_rpmsg_of_match, %object\n.size __mod_device_table__kmod_frpc_adsprpc__of__fastrpc_rpmsg_of_match, 400");

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_current_channel_ctx(mut dev: *mut device) -> *mut fastrpc_channel_ctx {
    return ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut fastrpc_channel_ctx);
}

// source line 37
unsafe extern "C" fn fastrpc_rpmsg_probe(mut rpdev: *mut rpmsg_device) -> i32 {
    let mut rdev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut data: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut i: i32 = 0 as i32;
    let mut err: i32 = 0 as i32;
    let mut domain_id: i32 = 0 as i32;
    let mut vmcount: i32 = 0 as i32;
    let mut domain: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut secure_dsp: bool = false;
    let mut vmids: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_populate_error: {
        '__lbl_fdev_error: {
            rdev = (((&raw mut (*(rpdev)).dev)) as *mut device);
            domain_id = ((1 as i32)).wrapping_neg();
            { {
}
_dev_info(((rdev) as *const device), ((b"%s started\n\0".as_ptr()) as *const u8), ((b"fastrpc_rpmsg_probe\0".as_ptr()) as *const u8));
 };
            err = of_property_read_string((((*(rdev)).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (((&raw mut (domain))) as *mut *const u8));
            if (err) != 0 {
                { {
}
_dev_info(((rdev) as *const device), ((b"FastRPC Domain not specified in DT\n\0".as_ptr()) as *const u8));
 };
                return err;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) <= ((3 as i32)))) { break '__kf_loop_1; }
                    if (!((strcmp((*((((&raw mut (domains))) as *mut *const u8)).wrapping_offset((i) as isize)), domain)) != 0)) {
                        domain_id = i;
                        break '__kf_loop_1;
                    }
                }
            }
            if ((domain_id) < ((0 as i32))) {
                { {
}
_dev_info(((rdev) as *const device), ((b"FastRPC Invalid Domain ID %d\n\0".as_ptr()) as *const u8), domain_id);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (of_reserved_mem_device_init_by_idx(rdev, (*(rdev)).of_node, (0 as i32))) != 0 {
                { {
}
_dev_info(((rdev) as *const device), ((b"no reserved DMA memory for FASTRPC\n\0".as_ptr()) as *const u8));
 };
            }
            vmcount = of_property_read_variable_u32_array((((*(rdev)).of_node) as *const device_node), ((b"qcom,vmids\0".as_ptr()) as *const u8), (((((((&raw mut (vmids))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (0 as u64), (((16 as i32)) as u64));
            if ((vmcount) < ((0 as i32))) {
                vmcount = (0 as i32);
            } else {
                if (!(qcom_scm_is_available())) {
                    return ((517 as i32)).wrapping_neg();
                }
            }
            data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fastrpc_channel_ctx);
            if (!(!(data).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            err = fastrpc_init_privileged_gids(rdev, ((b"qcom,fastrpc-gids\0".as_ptr()) as *mut u8), (((&raw mut (*(data)).gidlist)) as *mut gid_list));
            if (err) != 0 {
                { {
}
_dev_err(((rdev) as *const device), ((b"Privileged gids init failed.\n\0".as_ptr()) as *const u8));
 };
            }
            if (vmcount) != 0 {
                (*(data)).vmcount = vmcount;
                (*(data)).perms = (8 as u64);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(data)).vmcount))) { break '__kf_loop_2; }
                        ((*((((&raw mut (*(data)).vmperms)) as *mut qcom_scm_vmperm)).wrapping_offset((i) as isize))).vmid = (((*((((&raw mut (vmids))) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                        ((*((((&raw mut (*(data)).vmperms)) as *mut qcom_scm_vmperm)).wrapping_offset((i) as isize))).perm = (7 as i32);
                    }
                }
            }
            atomic_set((((&raw mut (*(data)).teardown)) as *mut atomic_t), (0 as i32));
            secure_dsp = (!(of_property_read_bool((((*(rdev)).of_node) as *const device_node), ((b"qcom,non-secure-domain\0".as_ptr()) as *const u8))));
            (*(data)).secure = secure_dsp;
            of_property_read_u32((((*(rdev)).of_node) as *const device_node), ((b"qcom,rpc-latency-us\0".as_ptr()) as *const u8), (((&raw mut (*(data)).qos_latency)) as *mut u32));
            fastrpc_lowest_capacity_corecount(rdev, data);
            if (((((*(data)).lowest_capacity_core_count) > ((0 as u32)))) && ((((of_property_read_bool((((*(rdev)).of_node) as *const device_node), ((b"qcom,single-core-latency-vote\0".as_ptr()) as *const u8))) as i32)) != 0)) {
                (*(data)).lowest_capacity_core_count = (((1 as i32)) as u32);
            }
            kref_init((((&raw mut (*(data)).refcount)) as *mut kref));
            dev_set_drvdata((((&raw mut (*(rpdev)).dev)) as *mut device), ((data) as *mut core::ffi::c_void));
            (*(rdev)).dma_mask = (((&raw mut (*(data)).dma_mask)) as *mut u64);
            dma_set_mask_and_coherent(rdev, (4294967295 as u64));
            INIT_LIST_HEAD((((&raw mut (*(data)).users)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut (*(data)).gmaps)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut ((*(data)).rootheap_bufs).list)) as *mut list_head));
            {
                __mutex_init((((&raw mut (*(data)).wake_mutex)) as *mut mutex), ((b"&data->wake_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                spinlock_check((((&raw mut (*(data)).lock)) as *mut spinlock));
                (*((((&raw mut (*(data)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            {
                spinlock_check((((&raw mut ((*(data)).gmsg_log).tx_lock)) as *mut spinlock));
                (*((((&raw mut ((*(data)).gmsg_log).tx_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            {
                spinlock_check((((&raw mut ((*(data)).gmsg_log).rx_lock)) as *mut spinlock));
                (*((((&raw mut ((*(data)).gmsg_log).rx_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            idr_init((((&raw mut (*(data)).ctx_idr)) as *mut idr));
            ida_init((((&raw mut (*(data)).tgid_frpc_ida)) as *mut ida));
            init_completion((((&raw mut (*(data)).ssr_complete)) as *mut completion));
            {
                __init_waitqueue_head((((&raw mut (*(data)).ssr_wait_queue)) as *mut wait_queue_head), ((b"&data->ssr_wait_queue\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            (*(data)).domain_id = domain_id;
            (*(data)).max_sess_per_proc = (4 as i32);
            (*(data)).rpdev = rpdev;
            err = of_platform_populate((*(rdev)).of_node, (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id), (core::ptr::null_mut::<core::ffi::c_void>() as *const of_dev_auxdata), rdev);
            if (err) != 0 {
                break '__lbl_populate_error;
            }
            match ((domain_id) as i128) {
                0 | 1 | 2 => '__kf_sw_3: {
                    (*(data)).unsigned_support = ((0 as i32)) != 0;
                    err = fastrpc_device_register(rdev, data, secure_dsp, (*((((&raw mut (domains))) as *mut *const u8)).wrapping_offset((domain_id) as isize)));
                    if (err) != 0 {
                        break '__lbl_fdev_error;
                    }
                    (*(data)).cpuinfo_todsp = (0 as u64);
                    break '__kf_sw_3;
                },
                3 => '__kf_sw_3: {
                    (*(data)).unsigned_support = ((1 as i32)) != 0;
                    err = fastrpc_device_register(rdev, data, ((1 as i32)) != 0, (*((((&raw mut (domains))) as *mut *const u8)).wrapping_offset((domain_id) as isize)));
                    if (err) != 0 {
                        break '__lbl_fdev_error;
                    }
                    err = fastrpc_device_register(rdev, data, ((0 as i32)) != 0, (*((((&raw mut (domains))) as *mut *const u8)).wrapping_offset((domain_id) as isize)));
                    if (err) != 0 {
                        break '__lbl_fdev_error;
                    }
                    (*(data)).cpuinfo_todsp = (((1 as i32)) as u64);
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    err = ((22 as i32)).wrapping_neg();
                    break '__lbl_fdev_error;
                },
            }
            if ((domain_id) == ((0 as i32))) {
                err = fastrpc_setup_service_locator(data, ((b"audio_pdr_adsp\0".as_ptr()) as *mut u8), ((b"avs/audio\0".as_ptr()) as *mut u8), ((b"msm/adsp/audio_pd\0".as_ptr()) as *mut u8), (0 as i32));
                if (err) != 0 {
                    break '__lbl_fdev_error;
                }
                err = fastrpc_setup_service_locator(data, ((b"sensors_pdr_adsp\0".as_ptr()) as *mut u8), ((b"tms/servreg\0".as_ptr()) as *mut u8), ((b"msm/adsp/sensor_pd\0".as_ptr()) as *mut u8), (1 as i32));
                if (err) != 0 {
                    break '__lbl_fdev_error;
                }
                err = fastrpc_setup_service_locator(data, ((b"ois_pdr_adsprpc\0".as_ptr()) as *mut u8), ((b"tms/servreg\0".as_ptr()) as *mut u8), ((b"msm/adsp/ois_pd\0".as_ptr()) as *mut u8), (2 as i32));
                if (err) != 0 {
                    break '__lbl_fdev_error;
                }
            } else {
                if ((domain_id) == ((2 as i32))) {
                    err = fastrpc_setup_service_locator(data, ((b"sensors_pdr_slpi\0".as_ptr()) as *mut u8), ((b"tms/servreg\0".as_ptr()) as *mut u8), ((b"msm/slpi/sensor_pd\0".as_ptr()) as *mut u8), (0 as i32));
                    if (err) != 0 {
                        break '__lbl_fdev_error;
                    }
                }
            }
            mutex_lock((((&raw mut (*(data)).wake_mutex)) as *mut mutex));
            if !((*(data)).fdevice).is_null() {
                fastrpc_register_wakeup_source(((*((*(data)).fdevice)).miscdev).this_device, ((b"fastrpc-non_secure\0".as_ptr()) as *const u8), (((&raw mut (*(data)).wake_source)) as *mut *mut wakeup_source));
            }
            if !((*(data)).secure_fdevice).is_null() {
                fastrpc_register_wakeup_source(((*((*(data)).secure_fdevice)).miscdev).this_device, ((b"fastrpc-secure\0".as_ptr()) as *const u8), (((&raw mut (*(data)).wake_source_secure)) as *mut *mut wakeup_source));
            }
            mutex_unlock((((&raw mut (*(data)).wake_mutex)) as *mut mutex));
            fastrpc_update_gctx(data, (1 as i32));
            { {
}
_dev_info(((rdev) as *const device), ((b"Opened rpmsg channel for %s\0".as_ptr()) as *const u8), domain);
 };
            return (0 as i32);
        } // label: fdev_error
        if !((*(data)).fdevice).is_null() {
            misc_deregister((((&raw mut (*((*(data)).fdevice)).miscdev)) as *mut miscdevice));
        }
        if !((*(data)).secure_fdevice).is_null() {
            misc_deregister((((&raw mut (*((*(data)).secure_fdevice)).miscdev)) as *mut miscdevice));
        }
    } // label: populate_error
    kfree(((((*(data)).gidlist).gids) as *const core::ffi::c_void));
    ((*(data)).gidlist).gids = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    kfree(((data) as *const core::ffi::c_void));
    return err;
    0 as i32
}

// source line 204
unsafe extern "C" fn fastrpc_rpmsg_remove(mut rpdev: *mut rpmsg_device) {
    let mut cctx: *mut fastrpc_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_channel_ctx);
    let mut user: *mut fastrpc_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_user);
    let mut flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cctx = ((dev_get_drvdata((((((&raw mut (*(rpdev)).dev)) as *mut device)) as *const device))) as *mut fastrpc_channel_ctx);
                i = (0 as i32);
                { {
}
_dev_info((((*(cctx)).dev) as *const device), ((b"%s started\0".as_ptr()) as *const u8), ((b"fastrpc_rpmsg_remove\0".as_ptr()) as *const u8));
 };
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                atomic_set((((&raw mut (*(cctx)).teardown)) as *mut atomic_t), (1 as i32));
                (*(cctx)).staticpd_status = ((0 as i32)) != 0;
                {
                    user = { {
}
((((((((*((((&raw mut (*(cctx)).users)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut fastrpc_user = { {
}
(((((((((*(user)).user).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) }; user = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(user)).user)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cctx)).users)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        fastrpc_queue_pd_status(user, (*(cctx)).domain_id, (4 as i32), (*(user)).sessionid);
                        fastrpc_notify_users(user);
                        fastrpc_ssr_dspsignal_cancel_wait(user);
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                if !((*(cctx)).fdevice).is_null() {
                    misc_deregister((((&raw mut (*((*(cctx)).fdevice)).miscdev)) as *mut miscdevice));
                }
                if !((*(cctx)).secure_fdevice).is_null() {
                    misc_deregister((((&raw mut (*((*(cctx)).secure_fdevice)).miscdev)) as *mut miscdevice));
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                        if !(((*((((&raw mut (*(cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((i) as isize))).pdrhandle).is_null() {
                            pdr_handle_release(((((*((((&raw mut (*(cctx)).spd)) as *mut fastrpc_static_pd)).wrapping_offset((i) as isize))).pdrhandle) as *mut pdr_handle));
                        }
                    }
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                '__kf_loop_3: while (((*(cctx)).invoke_cnt) > ((0 as u32))) {
                    spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                    { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((((*(cctx)).invoke_cnt) == ((0 as u32))))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_204: loop {
        __int = prepare_to_wait_event((((&raw mut (*(cctx)).ssr_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (((*(cctx)).invoke_cnt) == ((0 as u32))) {
            break '__kf_loop_204;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (((*(cctx)).invoke_cnt) == ((0 as u32))) {
            break '__kf_loop_204;
        }
    }
}
finish_wait((((&raw mut (*(cctx)).ssr_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cctx)).lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(cctx)).lock)) as *mut spinlock), flags);
                {
                    user = { {
}
((((((((*((((&raw mut (*(cctx)).users)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) };
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut fastrpc_user = { {
}
(((((((((*(user)).user).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fastrpc_user) }; user = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(user)).user)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cctx)).users)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                        fastrpc_free_user(user);
                    }
                }
                mutex_lock((((&raw mut (*(cctx)).wake_mutex)) as *mut mutex));
                if !((*(cctx)).wake_source).is_null() {
                    wakeup_source_unregister((*(cctx)).wake_source);
                    (*(cctx)).wake_source = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wakeup_source);
                }
                if !((*(cctx)).wake_source_secure).is_null() {
                    wakeup_source_unregister((*(cctx)).wake_source_secure);
                    (*(cctx)).wake_source_secure = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wakeup_source);
                }
                mutex_unlock((((&raw mut (*(cctx)).wake_mutex)) as *mut mutex));
                { {
}
_dev_info((((*(cctx)).dev) as *const device), ((b"Closing rpmsg channel for %s\0".as_ptr()) as *const u8), (*((((&raw mut (domains))) as *mut *const u8)).wrapping_offset(((*(cctx)).domain_id) as isize)));
 };
                kfree(((((*(cctx)).gidlist).gids) as *const core::ffi::c_void));
                of_platform_depopulate((((&raw mut (*(rpdev)).dev)) as *mut device));
                fastrpc_mmap_remove_ssr(cctx);
                (*(cctx)).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
                (*(cctx)).rpdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_device);
                complete_all((((&raw mut (*(cctx)).ssr_complete)) as *mut completion));
                fastrpc_update_gctx(cctx, (0 as i32));
                fastrpc_channel_ctx_put(cctx);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 281
unsafe extern "C" fn fastrpc_rpmsg_callback(mut rpdev: *mut rpmsg_device, mut data: *mut core::ffi::c_void, mut len: i32, mut r#priv: *mut core::ffi::c_void, mut addr: u32) -> i32 {
    let mut cctx: *mut fastrpc_channel_ctx = ((dev_get_drvdata((((((&raw mut (*(rpdev)).dev)) as *mut device)) as *const device))) as *mut fastrpc_channel_ctx);
    return fastrpc_handle_rpc_response(cctx, data, len);
}

// source line 305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_transport_send(mut cctx: *mut fastrpc_channel_ctx, mut rpc_msg: *mut core::ffi::c_void, mut rpc_msg_size: u32) -> i32 {
    let mut err: i32 = (0 as i32);
    if (atomic_read((((((&raw mut (*(cctx)).teardown)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return ((32 as i32)).wrapping_neg();
    }
    err = rpmsg_send((*((*(cctx)).rpdev)).ept, ((rpc_msg) as *const core::ffi::c_void), ((rpc_msg_size) as i32));
    if ((err) == (((5 as i32)).wrapping_neg())) {
        { {
}
_printk(((b"\x013fastrpc: failed to send message due to SSR\n\0".as_ptr()) as *const u8)) };
        err = ((32 as i32)).wrapping_neg();
    }
    return err;
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_transport_init() -> i32 {
    let mut ret: i32 = __register_rpmsg_driver((((&raw mut (fastrpc_driver))) as *mut rpmsg_driver), (((&raw mut (__this_module))) as *mut module));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013fastrpc: failed to register rpmsg driver\n\0".as_ptr()) as *const u8)) };
        return ret;
    }
    return (0 as i32);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fastrpc_transport_deinit() {
    unregister_rpmsg_driver((((&raw mut (fastrpc_driver))) as *mut rpmsg_driver));
}

