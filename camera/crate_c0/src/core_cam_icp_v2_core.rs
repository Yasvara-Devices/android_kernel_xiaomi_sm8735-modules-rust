// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_v2_core
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/icp_proc/icp_v2_hw/cam_icp_v2_core.c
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
    pub static hfi_icp_v2_ops: hfi_ops = unsafe { { let mut __init: hfi_ops = core::mem::zeroed();
__init.irq_raise = Some(cam_icp_v2_irq_raise);
__init.irq_enable = Some(cam_icp_v2_irq_enable);
__init.iface_addr = Some(cam_icp_v2_iface_addr);
__init } };
}
use __globals::hfi_icp_v2_ops;

// source line 39
unsafe extern "C" fn cam_icp_v2_fw_coredump(mut pdev: *mut platform_device) {
    let mut rc: i32 = 0 as i32;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut res: resource = core::mem::zeroed::<resource>();
    let mut phys_mem: u64 = 0 as u64;
    let mut res_size: u64 = 0 as u64;
    let mut cpu_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_unmap_iomem: {
        rc = (0 as i32);
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        res = { let mut __init: resource = core::mem::zeroed();
__init.start = (0 as u64);
__init };
        phys_mem = (0 as u64);
        res_size = (0 as u64);
        cpu_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (0 as i32));
        if (!(!(node).is_null())) {
            return;
        }
        rc = of_address_to_resource(node, (0 as i32), (((&raw mut (res))) as *mut resource));
        of_node_put(node);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_fw_coredump\0".as_ptr()) as *const u8), (55 as i32), ((b"Failed to get firmware resource address rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return;
        }
        phys_mem = (res).start;
        res_size = resource_size((((((&raw mut (res))) as *mut resource)) as *const resource));
        cpu_addr = memremap(phys_mem, res_size, (((4 as i32)) as u64));
        if (!(!(cpu_addr).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_fw_coredump\0".as_ptr()) as *const u8), (64 as i32), ((b"Unable to map firmware carve out\0".as_ptr()) as *const u8));
 };
            return;
        }
        data = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof(res_size);
    {
    }
} else {
    _res = vmalloc_noprof(res_size);
}
_res } };
        if (!(!(data).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_fw_coredump\0".as_ptr()) as *const u8), (71 as i32), ((b"Failed to dynamically allocate memory of size: %llu\0".as_ptr()) as *const u8), res_size);
 };
            break '__lbl_unmap_iomem;
        }
        memcpy(data, ((cpu_addr) as *const core::ffi::c_void), res_size);
        dev_coredumpv((((&raw mut (*(pdev)).dev)) as *mut device), data, res_size, (3264 as u32));
    } // label: unmap_iomem
    memunmap(cpu_addr);
}

// source line 82
unsafe extern "C" fn cam_icp_v2_ubwc_configure(mut soc_info: *mut cam_hw_soc_info, mut core_info: *mut cam_icp_v2_core_info, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut soc_priv: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    let mut ubwc_cmd: *mut cam_icp_ubwc_cfg_cmd = ((args) as *mut cam_icp_ubwc_cfg_cmd);
    let mut ubwc_proc_cmd: cam_icp_proc_ubwc_cfg_cmd = core::mem::zeroed::<cam_icp_proc_ubwc_cfg_cmd>();
    if (((((!(!(soc_info).is_null()))) || ((!(!(core_info).is_null()))))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_ubwc_configure\0".as_ptr()) as *const u8), (93 as i32), ((b"Invalid args: soc info is %s core info is %s cmd args is %s\0".as_ptr()) as *const u8), (if !(soc_info).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(core_info).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((arg_size) as u64)) != ((8u64))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_ubwc_configure\0".as_ptr()) as *const u8), (99 as i32), ((b"Invalid ubwc cfg arg size: %u\0".as_ptr()) as *const u8), arg_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_priv = (((*(soc_info)).soc_private) as *mut cam_icp_soc_info);
    (ubwc_proc_cmd).ubwc_cfg = (((&raw mut ((*(soc_priv)).uconfig).ubwc_cfg_ext)) as *mut cam_icp_ubwc_cfg);
    (ubwc_proc_cmd).ubwc_cfg_dev_mask = (*(ubwc_cmd)).ubwc_cfg_dev_mask;
    return cam_icp_proc_ubwc_configure((((&raw mut (ubwc_proc_cmd))) as *mut cam_icp_proc_ubwc_cfg_cmd), (*(ubwc_cmd)).disable_ubwc_comp, (*(core_info)).hfi_handle);
}

// source line 112
unsafe extern "C" fn cam_icp_v2_cpas_vote(mut core_info: *mut cam_icp_v2_core_info, mut vote: *mut cam_icp_cpas_vote) -> i32 {
    if (!(!(core_info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return cam_icp_proc_cpas_vote((*(core_info)).cpas_handle, vote);
}

// source line 121
unsafe extern "C" fn cam_icp_v2_cpas_cb(mut handle: u32, mut user_data: *mut core::ffi::c_void, mut irq_data: *mut cam_cpas_irq_data) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    user_data;
    if (!(!(irq_data).is_null())) {
        return ((0 as i32)) != 0;
    }
    match (((*(irq_data)).irq_type) as i128) {
        13 => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_v2_cpas_cb\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_v2_cpas_cb\0".as_ptr()) as *const u8), (134 as i32), ((b"IPE/BPS UBWC decode error status=0x%08x\0".as_ptr()) as *const u8), ((((*(irq_data)).u).dec_err).decerr_status).value);
 };
 };
            ret = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_v2_cpas_cb\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_v2_cpas_cb\0".as_ptr()) as *const u8), (140 as i32), ((b"IPE/BPS UBWC encode error status=0x%08x\0".as_ptr()) as *const u8), ((((*(irq_data)).u).enc_err).encerr_status).value);
 };
 };
            ret = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_cpas_register(mut icp_v2_intf: *mut cam_hw_intf) -> i32 {
    let mut params: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut icp_v2_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut rc: i32 = 0 as i32;
    if (!(!(icp_v2_intf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    icp_v2_info = (((*(icp_v2_intf)).hw_priv) as *mut cam_hw_info);
    (params).dev = ((*(icp_v2_info)).soc_info).dev;
    (params).cell_index = (*(icp_v2_intf)).hw_idx;
    (params).cam_cpas_client_cb = Some(cam_icp_v2_cpas_cb);
    (params).userdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    sized_strscpy((((&raw mut (params).identifier)) as *mut u8), ((b"icp\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
    rc = cam_cpas_register_client((((&raw mut (params))) as *mut cam_cpas_register_params));
    if (rc) != 0 {
        return rc;
    }
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    (*(core_info)).cpas_handle = (params).client_handle;
    return rc;
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_cpas_unregister(mut icp_v2_intf: *mut cam_hw_intf) -> i32 {
    let mut icp_v2_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    if (!(!(icp_v2_intf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    icp_v2_info = (((*(icp_v2_intf)).hw_priv) as *mut cam_hw_info);
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    return cam_cpas_unregister_client((*(core_info)).cpas_handle);
}

// source line 193
unsafe extern "C" fn __icp_v2_cpas_start(mut core_info: *mut cam_icp_v2_core_info, mut vote: *mut cam_icp_cpas_vote) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((!(!(core_info).is_null()))) || (((((*(core_info)).cpas_start) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_cpas_start((*(core_info)).cpas_handle, (((&raw mut (*(vote)).ahb_vote)) as *mut cam_ahb_vote), (((&raw mut (*(vote)).axi_vote)) as *mut cam_axi_vote));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__icp_v2_cpas_start\0".as_ptr()) as *const u8), (204 as i32), ((b"failed to start cpas rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(core_info)).cpas_start = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 213
unsafe extern "C" fn cam_icp_v2_cpas_start(mut core_info: *mut cam_icp_v2_core_info) -> i32 {
    let mut vote: cam_icp_cpas_vote = core::mem::zeroed::<cam_icp_cpas_vote>();
    ((vote).ahb_vote).r#type = (0 as u32);
    (((vote).ahb_vote).vote).level = (((2 as i32)) as u32);
    ((vote).axi_vote).num_paths = (((1 as i32)) as u32);
    ((*((((&raw mut ((vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
    ((*((((&raw mut ((vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (0 as u32);
    ((*((((&raw mut ((vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((40000000 as i32)) as u64);
    ((*((((&raw mut ((vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((40000000 as i32)) as u64);
    ((*((((&raw mut ((vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((40000000 as i32)) as u64);
    return __icp_v2_cpas_start(core_info, (((&raw mut (vote))) as *mut cam_icp_cpas_vote));
}

// source line 230
unsafe extern "C" fn cam_icp_v2_cpas_stop(mut core_info: *mut cam_icp_v2_core_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((!(!(core_info).is_null()))) || ((!((*(core_info)).cpas_start)))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_cpas_stop((*(core_info)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_cpas_stop\0".as_ptr()) as *const u8), (239 as i32), ((b"failed to stop cpas rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(core_info)).cpas_start = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_hw_init(mut r#priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut icp_v2: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut send_freq_info: bool = false;
    let mut clk_rate: i32 = 0 as i32;
    '__lbl_soc_fail: {
        icp_v2 = ((r#priv) as *mut cam_hw_info);
        if (((!(!(icp_v2).is_null()))) || ((!(!(args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_hw_init\0".as_ptr()) as *const u8), (259 as i32), ((b"Invalid parameters: icp hw info is %s args is %s\0".as_ptr()) as *const u8), (if !(icp_v2).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((arg_size) as u64)) != ((1u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_hw_init\0".as_ptr()) as *const u8), (264 as i32), ((b"Invalid hw init cmd args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        send_freq_info = (*(((args) as *mut bool)));
        core_info = (((*(icp_v2)).core_info) as *mut cam_icp_v2_core_info);
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v2)).hw_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (((*(icp_v2)).hw_state) == ((((1 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(core_info)).power_on_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            spin_unlock_irqrestore((((&raw mut (*(icp_v2)).hw_lock)) as *mut spinlock), flags);
            return (0 as i32);
        }
        spin_unlock_irqrestore((((&raw mut (*(icp_v2)).hw_lock)) as *mut spinlock), flags);
        rc = cam_vmrm_soc_acquire_resources((((((14080 as i32)) as u32)).wrapping_add(((*(icp_v2)).soc_info).index)));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_hw_init\0".as_ptr()) as *const u8), (282 as i32), ((b"ICP hw id %x acquire ownership failed\0".as_ptr()) as *const u8), (((((14080 as i32)) as u32)).wrapping_add(((*(icp_v2)).soc_info).index)));
 };
            return rc;
        }
        rc = cam_icp_v2_cpas_start((((*(icp_v2)).core_info) as *mut cam_icp_v2_core_info));
        if (rc) != 0 {
            return rc;
        }
        rc = cam_icp_soc_resources_enable((((&raw mut (*(icp_v2)).soc_info)) as *mut cam_hw_soc_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_hw_init\0".as_ptr()) as *const u8), (292 as i32), ((b"failed to enable soc resources rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_soc_fail;
        } else {
            if send_freq_info {
                clk_rate = (0 as i32);
                clk_rate = ((cam_wrapper_clk_get_rate((*((((&raw mut ((*(icp_v2)).soc_info).clk)) as *mut *mut clk)).wrapping_offset((((*(icp_v2)).soc_info).src_clk_idx) as isize)), (*((((&raw mut ((*(icp_v2)).soc_info).clk_name)) as *mut *const u8)).wrapping_offset((((*(icp_v2)).soc_info).src_clk_idx) as isize)))) as i32);
                hfi_send_freq_info((*(core_info)).hfi_handle, clk_rate);
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v2)).hw_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*(icp_v2)).hw_state = (((1 as i32)) as u32);
        { let __lp = ((&raw mut (*(core_info)).power_on_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        spin_unlock_irqrestore((((&raw mut (*(icp_v2)).hw_lock)) as *mut spinlock), flags);
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v2_hw_init\0".as_ptr()) as *const u8), (309 as i32), ((b"ICP%u powered on\0".as_ptr()) as *const u8), ((*(icp_v2)).soc_info).index);
 };
}
 };
        return (0 as i32);
    } // label: soc_fail
    cam_icp_v2_cpas_stop((((*(icp_v2)).core_info) as *mut cam_icp_v2_core_info));
    return rc;
    0 as i32
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_hw_deinit(mut r#priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut icp_v2_info: *mut cam_hw_info = ((r#priv) as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut send_freq_info: bool = false;
    if (((!(!(icp_v2_info).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_hw_deinit\0".as_ptr()) as *const u8), (329 as i32), ((b"ICP device info is %s cmd args is %s\0".as_ptr()) as *const u8), (if !(icp_v2_info).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((arg_size) as u64)) != ((1u64))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_hw_deinit\0".as_ptr()) as *const u8), (334 as i32), ((b"Invalid hw deinit cmd args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    send_freq_info = (*(((args) as *mut bool)));
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(icp_v2_info)).hw_state) == ((0 as u32))) {
        spin_unlock_irqrestore((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock), flags);
        return (0 as i32);
    }
    { let __lp = ((&raw mut (*(core_info)).power_on_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((*(core_info)).power_on_cnt) != 0 {
        spin_unlock_irqrestore((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock), flags);
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v2_hw_deinit\0".as_ptr()) as *const u8), (351 as i32), ((b"power on reference still held %u\0".as_ptr()) as *const u8), (*(core_info)).power_on_cnt);
 };
}
 };
        return (0 as i32);
    }
    spin_unlock_irqrestore((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock), flags);
    if send_freq_info {
        hfi_send_freq_info((*(core_info)).hfi_handle, (0 as i32));
    }
    rc = cam_icp_soc_resources_disable((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_v2_hw_deinit\0".as_ptr()) as *const u8), (362 as i32), ((b"failed to disable soc resources rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_icp_v2_cpas_stop((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_v2_hw_deinit\0".as_ptr()) as *const u8), (366 as i32), ((b"cpas stop failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(icp_v2_info)).hw_state = (0 as u32);
    spin_unlock_irqrestore((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock), flags);
    rc = cam_vmrm_soc_release_resources((((((14080 as i32)) as u32)).wrapping_add(((*(icp_v2_info)).soc_info).index)));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_hw_deinit\0".as_ptr()) as *const u8), (375 as i32), ((b"ICP hw id %x release ownership failed\0".as_ptr()) as *const u8), (((((14080 as i32)) as u32)).wrapping_add(((*(icp_v2_info)).soc_info).index)));
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v2_hw_deinit\0".as_ptr()) as *const u8), (379 as i32), ((b"ICP%u powered off\0".as_ptr()) as *const u8), ((*(icp_v2_info)).soc_info).index);
 };
}
 };
    return rc;
}

// source line 382
unsafe extern "C" fn prepare_boot(mut icp_v2_info: *mut cam_hw_info, mut args: *mut cam_icp_boot_args) -> i32 {
    let mut core_info: *mut cam_icp_v2_core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    let mut flags: u64 = 0 as u64;
    if (!(!(core_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"prepare_boot\0".as_ptr()) as *const u8), (389 as i32), ((b"invalid args: core_info is NULL icp_v2_info=%pK args=%pK\0".as_ptr()) as *const u8), icp_v2_info, args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(args)).use_sec_pil)) {
        ((*(core_info)).fw_params).fw_buf = ((*(args)).firmware).iova;
        ((*(core_info)).fw_params).fw_kva_addr = ((*(args)).firmware).kva;
        ((*(core_info)).fw_params).fw_buf_len = ((*(args)).firmware).len;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ((*(core_info)).irq_cb).data = ((*(args)).irq_cb).data;
    ((*(core_info)).irq_cb).cb = ((*(args)).irq_cb).cb;
    spin_unlock_irqrestore((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 407
unsafe extern "C" fn cam_icp_v2_prepare_boot(mut icp_v2_info: *mut cam_hw_info, mut args: *mut cam_icp_boot_args, mut arg_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((!(!(icp_v2_info).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_prepare_boot\0".as_ptr()) as *const u8), (413 as i32), ((b"invalid args: icp_v2_info=%pK args=%pK\0".as_ptr()) as *const u8), icp_v2_info, args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((arg_size) as u64)) != ((48u64))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_prepare_boot\0".as_ptr()) as *const u8), (418 as i32), ((b"invalid boot args size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = prepare_boot(icp_v2_info, args);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_prepare_boot\0".as_ptr()) as *const u8), (424 as i32), ((b"prepare boot failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (*((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info))).use_sec_pil = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 433
unsafe extern "C" fn prepare_shutdown(mut icp_v2_info: *mut cam_hw_info) -> i32 {
    let mut core_info: *mut cam_icp_v2_core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    let mut flags: u64 = 0 as u64;
    if (!(!(core_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"prepare_shutdown\0".as_ptr()) as *const u8), (439 as i32), ((b"invalid args:core_info is NULL icp_v2_info=%pK\0".as_ptr()) as *const u8), icp_v2_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(core_info)).fw_params).fw_buf = (0 as u32);
    ((*(core_info)).fw_params).fw_kva_addr = (0 as u64);
    ((*(core_info)).fw_params).fw_buf_len = (0 as u64);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ((*(core_info)).irq_cb).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(core_info)).irq_cb).cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>::None);
    spin_unlock_irqrestore((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 454
unsafe extern "C" fn cam_icp_v2_prepare_shutdown(mut icp_v2_info: *mut cam_hw_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!(icp_v2_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_prepare_shutdown\0".as_ptr()) as *const u8), (459 as i32), ((b"invalid args: icp_v2_info is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = prepare_shutdown(icp_v2_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_prepare_shutdown\0".as_ptr()) as *const u8), (465 as i32), ((b"prepare shutdown failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (*((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info))).use_sec_pil = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 474
unsafe extern "C" fn __cam_icp_v2_power_collapse(mut icp_v2_info: *mut cam_hw_info) -> i32 {
    let mut sys_base_idx: i32 = 0 as i32;
    let mut status: u32 = (0 as u32);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    if (!(!(icp_v2_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_v2_power_collapse\0".as_ptr()) as *const u8), (482 as i32), ((b"invalid ICP dev info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    sys_base_idx = (*((((&raw mut (*(core_info)).reg_base_idx)) as *mut i32)).wrapping_offset(((3 as i32)) as isize));
    if ((sys_base_idx) < ((0 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_v2_power_collapse\0".as_ptr()) as *const u8), (491 as i32), ((b"No reg base idx found for ICP_SYS: %d\0".as_ptr()) as *const u8), sys_base_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    base = ((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((sys_base_idx) as isize))).mem_base;
    if (cam_common_read_poll_timeout((((base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void), (((100 as i32)) as u64), (((10000 as i32)) as u64), (((128 as i32)) as u32), (((128 as i32)) as u32), (((&raw mut (status))) as *mut u32))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_v2_power_collapse\0".as_ptr()) as *const u8), (506 as i32), ((b"WFI poll timed out: status=0x%08x\0".as_ptr()) as *const u8), status);
 };
        return ((110 as i32)).wrapping_neg();
    }
    cam_io_w_mb((0 as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 515
unsafe extern "C" fn __cam_icp_v2_power_resume(mut icp_v2_info: *mut cam_hw_info) -> i32 {
    let mut sys_base_idx: i32 = 0 as i32;
    let mut dom_mask_base_idx: i32 = 0 as i32;
    let mut sys_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dom_mask_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soc_priv: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    if (!(!(icp_v2_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_v2_power_resume\0".as_ptr()) as *const u8), (524 as i32), ((b"invalid ICP dev info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    soc_priv = (((*(soc_info)).soc_private) as *mut cam_icp_soc_info);
    sys_base_idx = (*((((&raw mut (*(core_info)).reg_base_idx)) as *mut i32)).wrapping_offset(((3 as i32)) as isize));
    dom_mask_base_idx = (*((((&raw mut (*(core_info)).reg_base_idx)) as *mut i32)).wrapping_offset(((4 as i32)) as isize));
    if ((sys_base_idx) < ((0 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_v2_power_resume\0".as_ptr()) as *const u8), (536 as i32), ((b"No reg base idx found for ICP_SYS: %d\0".as_ptr()) as *const u8), sys_base_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    sys_base = ((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((sys_base_idx) as isize))).mem_base;
    cam_io_w_mb((((16 as i32)) as u32), (((sys_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void));
    if (((*(soc_info)).index) == ((((1 as i32)) as u32))) {
        let mut addr_trans_data: cam_cpas_addr_trans_data = core::mem::zeroed::<cam_cpas_addr_trans_data>();
        (addr_trans_data).enable = ((1 as i32)) != 0;
        (addr_trans_data).val_offset0 = (((134217728 as i32)) as u32);
        (addr_trans_data).val_base1 = (((67108864 as i32)) as u32);
        (addr_trans_data).val_offset1 = (0 as u32);
        (addr_trans_data).val_base2 = (4227858432 as u32);
        (addr_trans_data).val_offset2 = (0 as u32);
        (addr_trans_data).val_base3 = (4227858432 as u32);
        (addr_trans_data).val_offset3 = (0 as u32);
        cam_cpas_set_addr_trans((*(core_info)).cpas_handle, (((&raw mut (addr_trans_data))) as *mut cam_cpas_addr_trans_data));
    }
    if ((*(soc_priv)).qos_val) != 0 {
        cam_io_w_mb((*(soc_priv)).qos_val, (((sys_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void));
    }
    if ((dom_mask_base_idx) >= ((0 as i32))) {
        dom_mask_base = ((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((dom_mask_base_idx) as isize))).mem_base;
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"__cam_icp_v2_power_resume\0".as_ptr()) as *const u8), (576 as i32), ((b"domain_cfg0, offset: 0x%x: 0x%x, domain_cfg1, offset: 0x%x: 0x%x\0".as_ptr()) as *const u8), (0 as i32), (16711935 as i32), (32 as i32), (4278255360 as u32));
 };
}
 };
        cam_io_w_mb((((16711935 as i32)) as u32), (((dom_mask_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((4278255360 as u32), (((dom_mask_base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void));
    }
    cam_io_w_mb((((512 as i32)) as u32), (((sys_base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 592
unsafe extern "C" fn __cam_non_sec_load_fw(mut device_priv: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fw_size: u32 = 0 as u32;
    let mut firmware_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut fw_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut fw_start: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut icp_v2_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    '__lbl_fw_download_failed: {
        rc = (0 as i32);
        firmware_name = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        fw_start = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        icp_v2_dev = ((device_priv) as *mut cam_hw_info);
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
        if (!(!(device_priv).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_non_sec_load_fw\0".as_ptr()) as *const u8), (605 as i32), ((b"Invalid cam_dev_info\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        soc_info = (((&raw mut (*(icp_v2_dev)).soc_info)) as *mut cam_hw_soc_info);
        core_info = (((*(icp_v2_dev)).core_info) as *mut cam_icp_v2_core_info);
        pdev = (*(soc_info)).pdev;
        rc = of_property_read_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"fw_name\0".as_ptr()) as *const u8), (((&raw mut (fw_name))) as *mut *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_non_sec_load_fw\0".as_ptr()) as *const u8), (622 as i32), ((b"FW image name not found\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        if ((strlen(fw_name)) >= ((((28 as i32)) as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_non_sec_load_fw\0".as_ptr()) as *const u8), (628 as i32), ((b"Invalid fw name %s\0".as_ptr()) as *const u8), fw_name);
 };
            return ((22 as i32)).wrapping_neg();
        }
        scnprintf((((&raw mut (firmware_name))) as *mut u8), (32 as u64), ((b"%s.elf\0".as_ptr()) as *const u8), fw_name);
        rc = firmware_request_nowarn((((&raw mut ((*(core_info)).fw_params).fw_elf)) as *mut *const firmware), (((((&raw mut (firmware_name))) as *mut u8)) as *const u8), (((&raw mut (*(pdev)).dev)) as *mut device));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_non_sec_load_fw\0".as_ptr()) as *const u8), (639 as i32), ((b"Failed to locate %s fw: %d\0".as_ptr()) as *const u8), (((&raw mut (firmware_name))) as *mut u8), rc);
 };
            return rc;
        }
        if (!(!(((*(core_info)).fw_params).fw_elf).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_non_sec_load_fw\0".as_ptr()) as *const u8), (644 as i32), ((b"Invalid elf size\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_fw_download_failed;
        }
        fw_start = (*(((*(core_info)).fw_params).fw_elf)).data;
        rc = cam_icp_validate_fw(fw_start, (((94 as i32)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_non_sec_load_fw\0".as_ptr()) as *const u8), (653 as i32), ((b"fw elf validation failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_fw_download_failed;
        }
        rc = cam_icp_get_fw_size(fw_start, (((&raw mut (fw_size))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_non_sec_load_fw\0".as_ptr()) as *const u8), (659 as i32), ((b"unable to get fw size\0".as_ptr()) as *const u8));
 };
            break '__lbl_fw_download_failed;
        }
        if ((((*(core_info)).fw_params).fw_buf_len) < (((fw_size) as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_non_sec_load_fw\0".as_ptr()) as *const u8), (665 as i32), ((b"mismatch in fw size: %u %llu\0".as_ptr()) as *const u8), fw_size, ((*(core_info)).fw_params).fw_buf_len);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_fw_download_failed;
        }
        rc = cam_icp_program_fw(fw_start, ((*(core_info)).fw_params).fw_kva_addr);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_non_sec_load_fw\0".as_ptr()) as *const u8), (673 as i32), ((b"fw program is failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_fw_download_failed;
        }
    } // label: fw_download_failed
    release_firmware(((*(core_info)).fw_params).fw_elf);
    return rc;
    0 as i32
}

// source line 696
unsafe extern "C" fn cam_icp_v2_non_sec_boot(mut icp_v2_info: *mut cam_hw_info, mut args: *mut cam_icp_boot_args, mut arg_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_priv: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    '__lbl_err: {
        if (((!(!(icp_v2_info).is_null()))) || ((!(!(args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_non_sec_boot\0".as_ptr()) as *const u8), (707 as i32), ((b"invalid args: icp_v2_dev=%pK args=%pK\0".as_ptr()) as *const u8), icp_v2_info, args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((arg_size) as u64)) != ((48u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_non_sec_boot\0".as_ptr()) as *const u8), (712 as i32), ((b"invalid boot args size\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        soc_priv = ((((*(icp_v2_info)).soc_info).soc_private) as *mut cam_icp_soc_info);
        if ((((*(icp_v2_info)).soc_info).num_mem_block) > ((((5 as i32)) as u32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_non_sec_boot\0".as_ptr()) as *const u8), (719 as i32), ((b"check reg config in DT v 0x%x n %d\0".as_ptr()) as *const u8), (*(soc_priv)).hw_version, ((*(icp_v2_info)).soc_info).num_mem_block);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = prepare_boot(icp_v2_info, args);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_non_sec_boot\0".as_ptr()) as *const u8), (725 as i32), ((b"prepare boot failed\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        rc = __cam_non_sec_load_fw(((icp_v2_info) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_non_sec_boot\0".as_ptr()) as *const u8), (733 as i32), ((b"firmware download failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_err;
        }
        rc = __cam_icp_v2_power_resume(icp_v2_info);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_non_sec_boot\0".as_ptr()) as *const u8), (739 as i32), ((b"ICP boot failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_err;
        }
        return (0 as i32);
    } // label: err
    prepare_shutdown(icp_v2_info);
    return rc;
    0 as i32
}

// source line 751
unsafe extern "C" fn __load_firmware(mut pdev: *mut platform_device, mut fw_pas_id: u32) -> i32 {
    let mut fw_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut firmware: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut firmware_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut res: resource = core::mem::zeroed::<resource>();
    let mut res_start: u64 = 0 as u64;
    let mut res_size: u64 = 0 as u64;
    let mut fw_size: i64 = 0 as i64;
    let mut rc: i32 = 0 as i32;
    '__lbl_out: {
        firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        firmware_name = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (!(!(pdev).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__load_firmware\0".as_ptr()) as *const u8), (766 as i32), ((b"invalid args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = of_property_read_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"fw_name\0".as_ptr()) as *const u8), (((&raw mut (fw_name))) as *mut *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__load_firmware\0".as_ptr()) as *const u8), (773 as i32), ((b"FW image name not found\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        if ((strlen(fw_name)) >= ((((28 as i32)) as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__load_firmware\0".as_ptr()) as *const u8), (779 as i32), ((b"Invalid fw name %s\0".as_ptr()) as *const u8), fw_name);
 };
            return ((22 as i32)).wrapping_neg();
        }
        scnprintf((((&raw mut (firmware_name))) as *mut u8), (32 as u64), ((b"%s.mbn\0".as_ptr()) as *const u8), fw_name);
        node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (0 as i32));
        if (!(!(node).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__load_firmware\0".as_ptr()) as *const u8), (788 as i32), ((b"firmware memory region not found\0".as_ptr()) as *const u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        rc = of_address_to_resource(node, (0 as i32), (((&raw mut (res))) as *mut resource));
        of_node_put(node);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__load_firmware\0".as_ptr()) as *const u8), (795 as i32), ((b"missing firmware resource address rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        res_start = (res).start;
        res_size = resource_size((((((&raw mut (res))) as *mut resource)) as *const resource));
        rc = firmware_request_nowarn((((&raw mut (firmware))) as *mut *const firmware), (((((&raw mut (firmware_name))) as *mut u8)) as *const u8), (((&raw mut (*(pdev)).dev)) as *mut device));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__load_firmware\0".as_ptr()) as *const u8), (806 as i32), ((b"error requesting %s firmware rc=%d\0".as_ptr()) as *const u8), (((&raw mut (firmware_name))) as *mut u8), rc);
 };
            return rc;
        }
        fw_size = qcom_mdt_get_size(firmware);
        if ((((fw_size) < ((0 as i64)))) || (((res_size) < (((fw_size) as u64))))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__load_firmware\0".as_ptr()) as *const u8), (815 as i32), ((b"carveout[sz=%zu] not big enough for firmware[sz=%zd]\0".as_ptr()) as *const u8), res_size, fw_size);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        vaddr = __ioremap_prot(res_start, res_size, { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((8 as u64)));
__init });
        if (!(!(vaddr).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__load_firmware\0".as_ptr()) as *const u8), (822 as i32), ((b"unable to map firmware carveout\0".as_ptr()) as *const u8));
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        rc = qcom_mdt_load((((&raw mut (*(pdev)).dev)) as *mut device), firmware, (((((&raw mut (firmware_name))) as *mut u8)) as *const u8), ((fw_pas_id) as i32), vaddr, res_start, res_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__load_firmware\0".as_ptr()) as *const u8), (830 as i32), ((b"failed to load firmware rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_out;
        }
    } // label: out
    if !(vaddr).is_null() {
        iounmap(((vaddr) as *mut core::ffi::c_void));
    }
    release_firmware(firmware);
    return rc;
    0 as i32
}

// source line 843
unsafe extern "C" fn cam_icp_v2_boot(mut icp_v2_info: *mut cam_hw_info, mut args: *mut cam_icp_boot_args, mut arg_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut soc_priv: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    '__lbl_err: {
        rc = (0 as i32);
        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
        if (((!(!(icp_v2_info).is_null()))) || ((!(!(args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_boot\0".as_ptr()) as *const u8), (856 as i32), ((b"invalid args: icp_v2_info=%pK args=%pK\0".as_ptr()) as *const u8), icp_v2_info, args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((arg_size) as u64)) != ((48u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_boot\0".as_ptr()) as *const u8), (861 as i32), ((b"invalid boot args size\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
        soc_priv = ((((*(icp_v2_info)).soc_info).soc_private) as *mut cam_icp_soc_info);
        rc = prepare_boot(icp_v2_info, args);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_boot\0".as_ptr()) as *const u8), (870 as i32), ((b"prepare boot failed\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        rc = __load_firmware(((*(icp_v2_info)).soc_info).pdev, (*(soc_priv)).fw_pas_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_boot\0".as_ptr()) as *const u8), (877 as i32), ((b"firmware loading failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_err;
        }
        rc = qcom_scm_pas_auth_and_reset((*(soc_priv)).fw_pas_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_boot\0".as_ptr()) as *const u8), (884 as i32), ((b"auth and reset failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_err;
        }
        (*(core_info)).use_sec_pil = ((1 as i32)) != 0;
        return (0 as i32);
    } // label: err
    prepare_shutdown(icp_v2_info);
    return rc;
    0 as i32
}

// source line 895
unsafe extern "C" fn cam_icp_v2_shutdown(mut icp_v2_info: *mut cam_hw_info, mut args: *mut bool, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut fw_dump: bool = ((0 as i32)) != 0;
    let mut core_info: *mut cam_icp_v2_core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    let mut soc_priv: *mut cam_icp_soc_info = ((((*(icp_v2_info)).soc_info).soc_private) as *mut cam_icp_soc_info);
    rc = prepare_shutdown(icp_v2_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_shutdown\0".as_ptr()) as *const u8), (907 as i32), ((b"prepare shutdown failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    if ((((arg_size) as u64)) != ((1u64))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_shutdown\0".as_ptr()) as *const u8), (912 as i32), ((b"Invalid args size %u\0".as_ptr()) as *const u8), arg_size);
 };
    } else {
        fw_dump = (*(args));
    }
    if (*(core_info)).use_sec_pil {
        rc = qcom_scm_pas_shutdown((*(soc_priv)).fw_pas_id);
        if fw_dump {
            cam_icp_v2_fw_coredump(((*(icp_v2_info)).soc_info).pdev);
        }
    } else {
        let mut sys_base_idx: i32 = (*((((&raw mut (*(core_info)).reg_base_idx)) as *mut i32)).wrapping_offset(((3 as i32)) as isize));
        let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if ((sys_base_idx) < ((0 as i32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_shutdown\0".as_ptr()) as *const u8), (926 as i32), ((b"No reg base idx found for ICP_SYS: %d\0".as_ptr()) as *const u8), sys_base_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        base = ((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((sys_base_idx) as isize))).mem_base;
        cam_io_w_mb((0 as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
    }
    (*(core_info)).use_sec_pil = ((0 as i32)) != 0;
    return rc;
}

// source line 938
unsafe extern "C" fn __cam_icp_v2_core_reg_dump(mut icp_v2_info: *mut cam_hw_info, mut dump_type: u32) {
    let mut i: i32 = 0 as i32;
    let mut csr_base_idx: i32 = 0 as i32;
    let mut len: u64 = (0 as u64);
    let mut log_info: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut core_info: *mut cam_icp_v2_core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    let mut irq_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut csr_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut csr_gp_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    csr_base_idx = (*((((&raw mut (*(core_info)).reg_base_idx)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    csr_base = ((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((csr_base_idx) as isize))).mem_base;
    csr_gp_base = (((csr_base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void);
    irq_base = ((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((*(core_info)).irq_regbase_idx) as isize))).mem_base;
    if (((((dump_type) as u64)) & ((1 as u64)))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"__cam_icp_v2_core_reg_dump\0".as_ptr()) as *const u8), (955 as i32), ((b"ICP PFault status:0x%x\0".as_ptr()) as *const u8), cam_io_r_mb((((irq_base) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).pfault_info) as isize) as *mut core::ffi::c_void)));
 };
    }
    if (((((dump_type) as u64)) & ((2 as u64)))) != 0 {
        {
            i = (0 as i32);
            '__kf_loop_1: while ((i) < ((24 as i32))) {
                cam_print_to_buffer((((&raw mut (log_info))) as *mut u8), (((512 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((8 as i32)) as u64), ((b"GP_%d: 0x%x GP_%d: 0x%x GP_%d: 0x%x GP_%d: 0x%x\0".as_ptr()) as *const u8), i, cam_io_r_mb((((csr_gp_base) as *mut u8).wrapping_offset((((i) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)), ((i).wrapping_add((1 as i32))), cam_io_r_mb((((csr_gp_base) as *mut u8).wrapping_offset((((((i).wrapping_add((1 as i32)))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)), ((i).wrapping_add((2 as i32))), cam_io_r_mb((((csr_gp_base) as *mut u8).wrapping_offset((((((i).wrapping_add((2 as i32)))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)), ((i).wrapping_add((3 as i32))), cam_io_r_mb((((csr_gp_base) as *mut u8).wrapping_offset((((((i).wrapping_add((3 as i32)))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)));
                { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv };
            }
        }
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"__cam_icp_v2_core_reg_dump\0".as_ptr()) as *const u8), (968 as i32), ((b"ICP CSR GP registers - %s\0".as_ptr()) as *const u8), (((&raw mut (log_info))) as *mut u8));
 };
    }
}

// source line 973
unsafe extern "C" fn cam_icp_v2_core_control(mut icp_v2_info: *mut cam_hw_info, mut state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core_info: *mut cam_icp_v2_core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    let mut soc_priv: *mut cam_icp_soc_info = ((((*(icp_v2_info)).soc_info).soc_private) as *mut cam_icp_soc_info);
    if (*(core_info)).use_sec_pil {
        rc = qcom_scm_set_remote_state(state, (*(soc_priv)).fw_pas_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_core_control\0".as_ptr()) as *const u8), (987 as i32), ((b"remote state set to %s failed rc=%d\0".as_ptr()) as *const u8), (if ((state) == ((((1 as i32)) as u32))) { ((b"resume\0".as_ptr()) as *mut u8) } else { ((b"suspend\0".as_ptr()) as *mut u8) }), rc);
 };
            __cam_icp_v2_core_reg_dump(icp_v2_info, (((1 as u64)) as u32));
        }
    } else {
        if cam_presil_mode_enabled() {
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_v2_core_control\0".as_ptr()) as *const u8), (992 as i32), ((b"PRESIL-ICP-B2B-HFI-INIT no PC no resume return 0\0".as_ptr()) as *const u8));
 };
            return (0 as i32);
        }
        if ((state) == ((((1 as i32)) as u32))) {
            rc = __cam_icp_v2_power_resume(icp_v2_info);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_core_control\0".as_ptr()) as *const u8), (999 as i32), ((b"ICP resume failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            }
        } else {
            rc = __cam_icp_v2_power_collapse(icp_v2_info);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_core_control\0".as_ptr()) as *const u8), (1003 as i32), ((b"ICP collapse failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            }
        }
    }
    return rc;
}

// source line 1010
#[inline(always)]
unsafe extern "C" fn cam_icp_v2_download_fw(mut icp_v2_info: *mut cam_hw_info, mut args: *mut cam_icp_boot_args, mut arg_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_v2_download_fw\0".as_ptr()) as *const u8), (1015 as i32), ((b"Loading Secure PIL : %s\0".as_ptr()) as *const u8), (if ((((*(args)).use_sec_pil) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
    if (*(args)).use_sec_pil {
        rc = cam_icp_v2_boot(icp_v2_info, args, arg_size);
    } else {
        rc = cam_icp_v2_non_sec_boot(icp_v2_info, args, arg_size);
    }
    return rc;
}

// source line 1027
unsafe extern "C" fn __cam_icp_v2_update_clk_rate(mut icp_v2_info: *mut cam_hw_info, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut clk_level: i32 = (0 as i32);
    let mut rc: i32 = 0 as i32;
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    if (!(!(args).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_v2_update_clk_rate\0".as_ptr()) as *const u8), (1036 as i32), ((b"Invalid args is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    if (((!(!(core_info).is_null()))) || ((!(!(soc_info).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_v2_update_clk_rate\0".as_ptr()) as *const u8), (1043 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((arg_size) as u64)) != ((4u64))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_v2_update_clk_rate\0".as_ptr()) as *const u8), (1048 as i32), ((b"Invalid icp update clk args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    clk_level = (*(((args) as *mut i32)));
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"__cam_icp_v2_update_clk_rate\0".as_ptr()) as *const u8), (1054 as i32), ((b"Update ICP clock to level [%d]\0".as_ptr()) as *const u8), clk_level);
 };
}
 };
    rc = cam_icp_soc_update_clk_rate(soc_info, clk_level, (*(core_info)).hfi_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"__cam_icp_v2_update_clk_rate\0".as_ptr()) as *const u8), (1059 as i32), ((b"Failed to update clk to level: %d rc: %d\0".as_ptr()) as *const u8), clk_level, rc);
 };
    }
    (ahb_vote).r#type = (0 as u32);
    ((ahb_vote).vote).level = ((clk_level) as u32);
    rc = cam_cpas_update_ahb_vote((*(core_info)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"__cam_icp_v2_update_clk_rate\0".as_ptr()) as *const u8), (1067 as i32), ((b"Failed to update ahb vote rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 1072
unsafe extern "C" fn __cam_icp_v2_fw_mini_dump(mut core_info: *mut cam_icp_v2_core_info, mut args: *mut cam_icp_hw_dump_args) -> i32 {
    if (!(!(core_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_v2_fw_mini_dump\0".as_ptr()) as *const u8), (1076 as i32), ((b"Invalid param %pK\0".as_ptr()) as *const u8), core_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return cam_icp_proc_mini_dump(args, ((*(core_info)).fw_params).fw_kva_addr, ((*(core_info)).fw_params).fw_buf_len);
}

// source line 1084
unsafe extern "C" fn cam_icp_v2_send_fw_init(mut core_info: *mut cam_icp_v2_core_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!(core_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_send_fw_init\0".as_ptr()) as *const u8), (1089 as i32), ((b"Core info is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = hfi_send_system_cmd((*(core_info)).hfi_handle, (((65537 as i32)) as u32), (0 as u64), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_send_fw_init\0".as_ptr()) as *const u8), (1096 as i32), ((b"Fail to send sys init command for hfi handle: %d\0".as_ptr()) as *const u8), (*(core_info)).hfi_handle);
 };
        return rc;
    }
    return (0 as i32);
}

// source line 1103
unsafe extern "C" fn cam_icp_v2_pc_prep(mut core_info: *mut cam_icp_v2_core_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!(core_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_pc_prep\0".as_ptr()) as *const u8), (1108 as i32), ((b"Invalid core info is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = hfi_send_system_cmd((*(core_info)).hfi_handle, (((65538 as i32)) as u32), (0 as u64), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_pc_prep\0".as_ptr()) as *const u8), (1115 as i32), ((b"Fail to send PC collapse command for hfi handle: %d\0".as_ptr()) as *const u8), (*(core_info)).hfi_handle);
 };
        return rc;
    }
    return (0 as i32);
}

// source line 1122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_set_hfi_handle(mut core_info: *mut cam_icp_v2_core_info, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    if (((!(!(core_info).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_set_hfi_handle\0".as_ptr()) as *const u8), (1127 as i32), ((b"Core info is %s and args is %s\0".as_ptr()) as *const u8), (if !(core_info).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((arg_size) as u64)) != ((4u64))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_set_hfi_handle\0".as_ptr()) as *const u8), (1133 as i32), ((b"Invalid set hfi handle command arg size:%u\0".as_ptr()) as *const u8), arg_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(core_info)).hfi_handle = (*(((args) as *mut i32)));
    return (0 as i32);
}

// source line 1142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_process_cmd(mut r#priv: *mut core::ffi::c_void, mut cmd_type: u32, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut icp_v2_info: *mut cam_hw_info = ((r#priv) as *mut cam_hw_info);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (!(!(icp_v2_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_process_cmd\0".as_ptr()) as *const u8), (1149 as i32), ((b"ICP device info cannot be NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        16 => '__kf_sw_1: {
            rc = cam_icp_v2_set_hfi_handle((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info), args, arg_size);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            rc = cam_icp_v2_shutdown(icp_v2_info, ((args) as *mut bool), arg_size);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = cam_icp_v2_download_fw(icp_v2_info, ((args) as *mut cam_icp_boot_args), arg_size);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = cam_icp_v2_core_control(icp_v2_info, (0 as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = cam_icp_v2_core_control(icp_v2_info, (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            rc = cam_icp_v2_cpas_vote((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info), ((args) as *mut cam_icp_cpas_vote));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            rc = __icp_v2_cpas_start((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info), ((args) as *mut cam_icp_cpas_vote));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            rc = cam_icp_v2_cpas_stop((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            rc = cam_icp_v2_ubwc_configure((((&raw mut (*(icp_v2_info)).soc_info)) as *mut cam_hw_soc_info), (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info), args, arg_size);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            rc = cam_icp_v2_send_fw_init((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            rc = cam_icp_v2_pc_prep((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            {
                rc = __cam_icp_v2_update_clk_rate(icp_v2_info, args, arg_size);
                break '__kf_sw_1;
            }
        },
        13 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            {
                rc = __cam_icp_v2_fw_mini_dump((((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info), ((args) as *mut cam_icp_hw_dump_args));
                break '__kf_sw_1;
            }
        },
        15 => '__kf_sw_1: {
            {
                let mut dump_type: u32 = 0 as u32;
                if (!(!(args).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_process_cmd\0".as_ptr()) as *const u8), (1204 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                }
                dump_type = (*(((args) as *mut u32)));
                __cam_icp_v2_core_reg_dump(icp_v2_info, dump_type);
                rc = (0 as i32);
                break '__kf_sw_1;
            }
        },
        17 => '__kf_sw_1: {
            rc = cam_icp_v2_prepare_boot(icp_v2_info, ((args) as *mut cam_icp_boot_args), arg_size);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            rc = cam_icp_v2_prepare_shutdown(icp_v2_info);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_process_cmd\0".as_ptr()) as *const u8), (1220 as i32), ((b"invalid command type=%u\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_handle_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut icp_v2_info: *mut cam_hw_info = ((data) as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut recover: bool = ((0 as i32)) != 0;
    let mut status: u32 = (0 as u32);
    let mut wd0_base_idx: i32 = 0 as i32;
    let mut irq_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(icp_v2_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_handle_irq\0".as_ptr()) as *const u8), (1237 as i32), ((b"invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return (0 as u32);
    }
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    irq_base = ((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((*(core_info)).irq_regbase_idx) as isize))).mem_base;
    status = cam_io_r_mb((((irq_base) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).ob_irq_status) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v2_handle_irq\0".as_ptr()) as *const u8), (1246 as i32), ((b"irq icp[%d] received status 0x%x\0".as_ptr()) as *const u8), ((*(icp_v2_info)).soc_info).index, status);
 };
}
 };
    cam_io_w_mb(status, (((irq_base) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).ob_irq_clear) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((2 as i32)) as u32), (((irq_base) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).ob_irq_cmd) as isize) as *mut core::ffi::c_void));
    if (*(core_info)).is_irq_test {
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_v2_handle_irq\0".as_ptr()) as *const u8), (1251 as i32), ((b"ICP_V2 IRQ verified (status=0x%x)\0".as_ptr()) as *const u8), status);
 };
        (*(core_info)).is_irq_test = ((0 as i32)) != 0;
        complete((((&raw mut (*(icp_v2_info)).hw_complete)) as *mut completion));
        return (((1 as i32)) as u32);
    }
    if (((status) & ((((16 as i32)) as u32)))) != 0 {
        wd0_base_idx = (*((((&raw mut (*(core_info)).reg_base_idx)) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
        cam_io_w_mb((0 as u32), (((((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((wd0_base_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((wd0_base_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void));
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_v2_handle_irq\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_v2_handle_irq\0".as_ptr()) as *const u8), (1267 as i32), ((b"Fatal: Watchdog Bite from ICP\0".as_ptr()) as *const u8));
 };
 };
        recover = ((1 as i32)) != 0;
    }
    spin_lock((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock));
    if (((*(core_info)).irq_cb).cb).is_some() {
        ((((*(core_info)).irq_cb).cb).unwrap_unchecked())(((*(core_info)).irq_cb).data, recover);
    }
    spin_unlock((((&raw mut (*(icp_v2_info)).hw_lock)) as *mut spinlock));
    return (((1 as i32)) as u32);
}

// source line 1280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_irq_raise(mut r#priv: *mut core::ffi::c_void) {
    let mut icp_v2_info: *mut cam_hw_info = ((r#priv) as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    if (!(!(icp_v2_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_irq_raise\0".as_ptr()) as *const u8), (1286 as i32), ((b"Invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return;
    }
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((*(core_info)).irq_regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).host2icpint) as isize) as *mut core::ffi::c_void));
}

// source line 1296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_irq_enable(mut r#priv: *mut core::ffi::c_void) {
    let mut icp_v2_info: *mut cam_hw_info = ((r#priv) as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    if (!(!(icp_v2_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_irq_enable\0".as_ptr()) as *const u8), (1302 as i32), ((b"Invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return;
    }
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    cam_io_w_mb((((20 as i32)) as u32), (((((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((*(core_info)).irq_regbase_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).ob_irq_mask) as isize) as *mut core::ffi::c_void));
}

// source line 1312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_test_irq_line(mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut icp_v2_info: *mut cam_hw_info = ((r#priv) as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut irq_membase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rem_jiffies: u64 = 0 as u64;
    let mut send_freq_info: bool = ((0 as i32)) != 0;
    if (!(!(icp_v2_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_test_irq_line\0".as_ptr()) as *const u8), (1321 as i32), ((b"invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    irq_membase = ((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((*(core_info)).irq_regbase_idx) as isize))).mem_base;
    reinit_completion((((&raw mut (*(icp_v2_info)).hw_complete)) as *mut completion));
    (*(core_info)).is_irq_test = ((1 as i32)) != 0;
    cam_icp_v2_hw_init(r#priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
    cam_io_w_mb((((8 as i32)) as u32), (((irq_membase) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).ob_irq_mask) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((8 as i32)) as u32), (((irq_membase) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).ob_irq_set) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((irq_membase) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).ob_irq_cmd) as isize) as *mut core::ffi::c_void));
    rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(icp_v2_info)).hw_complete)) as *mut completion), msecs_to_jiffies((((1000 as i32)) as u32)));
    if (!((rem_jiffies) != 0)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_test_irq_line\0".as_ptr()) as *const u8), (1340 as i32), ((b"ICP IRQ verification timed out\0".as_ptr()) as *const u8));
 };
    }
    cam_io_w_mb((0 as u32), (((irq_membase) as *mut u8).wrapping_offset(((*((*(core_info)).hw_info)).ob_irq_mask) as isize) as *mut core::ffi::c_void));
    cam_icp_v2_hw_deinit(r#priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
    (*(core_info)).is_irq_test = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 1350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_iface_addr(mut r#priv: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    let mut csr_base_idx: i32 = 0 as i32;
    let mut icp_v2_info: *mut cam_hw_info = ((r#priv) as *mut cam_hw_info);
    let mut core_info: *mut cam_icp_v2_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v2_core_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(icp_v2_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_iface_addr\0".as_ptr()) as *const u8), (1358 as i32), ((b"invalid icp device info\0".as_ptr()) as *const u8));
 };
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    core_info = (((*(icp_v2_info)).core_info) as *mut cam_icp_v2_core_info);
    csr_base_idx = (*((((&raw mut (*(core_info)).reg_base_idx)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    base = ((*((((&raw mut ((*(icp_v2_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((csr_base_idx) as isize))).mem_base;
    return (((base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void);
}

// source line 1369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_populate_hfi_ops(mut hfi_proc_ops: *mut *const hfi_ops) {
    if (!(!(hfi_proc_ops).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_populate_hfi_ops\0".as_ptr()) as *const u8), (1372 as i32), ((b"Invalid hfi ops argument\0".as_ptr()) as *const u8));
 };
        return;
    }
    (*(hfi_proc_ops)) = (((&raw const (hfi_icp_v2_ops))) as *const hfi_ops);
}

// source line 1379
unsafe extern "C" fn cam_icp_v2_setup_register_base_indexes(mut soc_info: *mut cam_hw_soc_info, mut hw_version: u32, mut regbase_index: *mut i32, mut num_reg_map: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut index: u32 = 0 as u32;
    if ((num_reg_map) > ((5 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_setup_register_base_indexes\0".as_ptr()) as *const u8), (1388 as i32), ((b"Number of reg maps: %d exceeds max: %d\0".as_ptr()) as *const u8), num_reg_map, (5 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(soc_info)).num_mem_block) > ((((8 as i32)) as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_setup_register_base_indexes\0".as_ptr()) as *const u8), (1394 as i32), ((b"Invalid number of mem blocks: %d\0".as_ptr()) as *const u8), (*(soc_info)).num_mem_block);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"icp_csr\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((0 as i32)) as isize)) = ((index) as i32);
    } else {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_setup_register_base_indexes\0".as_ptr()) as *const u8), (1405 as i32), ((b"Failed to get index for icp_csr, rc: %d index: %u num_reg_map: %u\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"icp_wd0\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((2 as i32)) as isize)) = ((index) as i32);
    } else {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_setup_register_base_indexes\0".as_ptr()) as *const u8), (1416 as i32), ((b"Failed to get index for icp_wd0, rc: %d index: %u num_reg_map: %u\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((hw_version) == ((((512 as i32)) as u32))) {
        rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"icp_cirq\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
        if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
            (*(regbase_index).wrapping_offset(((1 as i32)) as isize)) = ((index) as i32);
        } else {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_setup_register_base_indexes\0".as_ptr()) as *const u8), (1428 as i32), ((b"Failed to get index for icp_cirq, rc: %d index: %u num_reg_map: %u\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        (*(regbase_index).wrapping_offset(((1 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"icp_sys\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((3 as i32)) as isize)) = ((index) as i32);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v2_setup_register_base_indexes\0".as_ptr()) as *const u8), (1444 as i32), ((b"Failed to get index for icp_sys, rc: %d index: %u num_reg_map: %u\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
        (*(regbase_index).wrapping_offset(((3 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"icp_dom_mask\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((4 as i32)) as isize)) = ((index) as i32);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v2_setup_register_base_indexes\0".as_ptr()) as *const u8), (1456 as i32), ((b"Failed to get index for icp_dom_mask, rc: %d index: %u num_reg_map: %u\0".as_ptr()) as *const u8), rc, index, num_reg_map);
 };
}
 };
        (*(regbase_index).wrapping_offset(((4 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v2_core_init(mut soc_info: *mut cam_hw_soc_info, mut core_info: *mut cam_icp_v2_core_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_priv: *mut cam_icp_soc_info = (((*(soc_info)).soc_private) as *mut cam_icp_soc_info);
    rc = cam_icp_v2_setup_register_base_indexes(soc_info, (*(soc_priv)).hw_version, (((&raw mut (*(core_info)).reg_base_idx)) as *mut i32), (5 as i32));
    if (rc) != 0 {
        return rc;
    }
    match (((*(soc_priv)).hw_version) as i128) {
        513 => '__kf_sw_1: {
            (*(core_info)).irq_regbase_idx = (((*((((&raw mut (*(core_info)).reg_base_idx)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        512 => '__kf_sw_1: {
            (*(core_info)).irq_regbase_idx = (((*((((&raw mut (*(core_info)).reg_base_idx)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v2_core_init\0".as_ptr()) as *const u8), (1489 as i32), ((b"Unsupported ICP HW version: %u\0".as_ptr()) as *const u8), (*(soc_priv)).hw_version);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    (*(core_info)).hfi_handle = (2 as i32);
    return rc;
}

