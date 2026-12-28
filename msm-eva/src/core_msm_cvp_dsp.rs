// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp_dsp
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp_dsp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_eva_t15_INIT_MSM_CVP_LIST"]
    fn INIT_MSM_CVP_LIST(mlist: *mut msm_cvp_list);
    #[link_name = "__kabi_wrap_msm_eva_t15_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut nr_maps: atomic_t = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut gfa_cv: cvp_dsp_apps = unsafe { core::mem::zeroed() };
    pub static cvp_dsp_rpmsg_match: [rpmsg_device_id; 2] = unsafe { { let mut __init: [rpmsg_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 99u8;
__init[0].name[1] = 118u8;
__init[0].name[2] = 112u8;
__init[0].name[3] = 45u8;
__init[0].name[4] = 103u8;
__init[0].name[5] = 108u8;
__init[0].name[6] = 105u8;
__init[0].name[7] = 110u8;
__init[0].name[8] = 107u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 97u8;
__init[0].name[11] = 112u8;
__init[0].name[12] = 112u8;
__init[0].name[13] = 115u8;
__init[0].name[14] = 45u8;
__init[0].name[15] = 100u8;
__init[0].name[16] = 115u8;
__init[0].name[17] = 112u8;
__init } };
    pub static mut cvp_dsp_rpmsg_client: rpmsg_driver = unsafe { { let mut __init: rpmsg_driver = core::mem::zeroed();
__init.id_table = (((&raw const (cvp_dsp_rpmsg_match))) as *const rpmsg_device_id);
__init.probe = Some(cvp_dsp_rpmsg_probe);
__init.remove = Some(cvp_dsp_rpmsg_remove);
__init.callback = Some(cvp_dsp_rpmsg_callback);
__init.drv.name = ((b"qcom,msm_cvp_dsp_rpmsg\0".as_ptr()) as *const u8);
__init } };
    pub static cvp_fastrpc_client: fastrpc_driver = unsafe { { let mut __init: fastrpc_driver = core::mem::zeroed();
__init.probe = Some(cvp_fastrpc_probe);
__init.callback = Some(cvp_fastrpc_callback);
__init } };
}
use __globals::nr_maps;
pub use __globals::gfa_cv;
use __globals::cvp_dsp_rpmsg_match;
use __globals::cvp_dsp_rpmsg_client;
use __globals::cvp_fastrpc_client;

// source line 29
unsafe extern "C" fn __fastrpc_driver_register(mut driver: *mut fastrpc_driver) -> i32 {
    return fastrpc_driver_register(driver);
}

// source line 38
unsafe extern "C" fn __fastrpc_driver_unregister(mut driver: *mut fastrpc_driver) {
    fastrpc_driver_unregister(driver);
    return;
}

// source line 46
unsafe extern "C" fn __fastrpc_driver_invoke(mut dev: *mut fastrpc_device, mut invoke_num: u32, mut invoke_param: u64) -> i32 {
    return ((fastrpc_driver_invoke(dev, invoke_num, invoke_param)) as i32);
}

// source line 54
unsafe extern "C" fn cvp_dsp_send_cmd(mut cmd: *mut cvp_dsp_cmd_msg, mut len: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    '__lbl_exit: {
        rc = (0 as i32);
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: cmd = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_send_cmd\0".as_ptr()) as *const u8), (*(cmd)).r#type) };
                    }
                }
            }
        }
        if IS_ERR_OR_NULL((((*(me)).chan) as *const core::ffi::c_void)) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: DSP GLink is not ready\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_cmd\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = rpmsg_send((*((*(me)).chan)).ept, ((cmd) as *const core::ffi::c_void), ((len) as i32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: DSP rpmsg_send failed rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_cmd\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: CDSP SSR received\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_cmd\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 84
unsafe extern "C" fn cvp_dsp_send_cmd_sync(mut cmd: *mut cvp_dsp_cmd_msg, mut len: u32, mut rsp: *mut cvp_dsp_rsp_msg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    '__lbl_exit: {
        rc = (0 as i32);
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: cmd = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_send_cmd_sync\0".as_ptr()) as *const u8), (*(cmd)).r#type) };
                    }
                }
            }
        }
        ((*(me)).pending_dsp2cpu_rsp).r#type = (*(cmd)).r#type;
        rc = cvp_dsp_send_cmd(cmd, len);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvp_dsp_send_cmd failed rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_cmd_sync\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        if (!((wait_for_completion_timeout((((((((&raw mut (*(me)).completions)) as *mut completion)).wrapping_offset(((*(cmd)).r#type) as isize))) as *mut completion), msecs_to_jiffies((((600 as i32)) as u32)))) != 0)) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s cmd %d timeout\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_cmd_sync\0".as_ptr()) as *const u8), (*(cmd)).r#type) };
                        }
                    }
                }
            }
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
    } // label: exit
    (*(rsp)).ret = ((*(me)).pending_dsp2cpu_rsp).ret;
    (*(rsp)).dsp_state = ((*(me)).pending_dsp2cpu_rsp).dsp_state;
    ((*(me)).pending_dsp2cpu_rsp).r#type = (3135109838 as u32);
    return rc;
    0 as i32
}

// source line 114
unsafe extern "C" fn cvp_dsp_send_cmd_hfi_queue(mut phys_addr: *mut u64, mut size_in_bytes: u32, mut rsp: *mut cvp_dsp_rsp_msg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cmd: cvp_dsp_cmd_msg = core::mem::zeroed::<cvp_dsp_cmd_msg>();
    '__lbl_exit: {
        rc = (0 as i32);
        (cmd).r#type = (0 as u32);
        (cmd).msg_ptr = ((phys_addr) as u64);
        (cmd).msg_ptr_len = size_in_bytes;
        (cmd).ddr_type = cvp_of_fdt_get_ddrtype();
        if (((cmd).ddr_type) < ((0 as i32))) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Incorrect DDR type value %d, use default %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_dsp_send_cmd_hfi_queue\0".as_ptr()) as *const u8), (cmd).ddr_type, (9 as i32)) };
                        }
                    }
                }
            }
            (cmd).ddr_type = (9 as i32);
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: address of buffer, PA=0x%pK  size_buff=%d ddr_type=%d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_send_cmd_hfi_queue\0".as_ptr()) as *const u8), phys_addr, size_in_bytes, (cmd).ddr_type) };
                    }
                }
            }
        }
        rc = cvp_dsp_send_cmd_sync((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg), (((112u64)) as u32), rsp);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvp_dsp_send_cmd failed rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_cmd_hfi_queue\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 148
unsafe extern "C" fn cvp_hyp_assign_to_dsp(mut addr: u64, mut size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut hlosVMid: u64 = (8 as u64);
    let mut dspVM: [qcom_scm_vmperm; 2] = { let mut __init: [qcom_scm_vmperm; 2] = core::mem::zeroed();
__init[0].vmid = (3 as i32);
__init[0].perm = (7 as i32);
__init[1].vmid = (30 as i32);
__init[1].perm = (7 as i32);
__init };
    if (!((*(me)).hyp_assigned)) {
        rc = qcom_scm_assign_mem(addr, ((size) as u64), (((&raw mut (hlosVMid))) as *mut u64), (((((&raw mut (dspVM))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((2 as i32)) as u32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s failed. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_hyp_assign_to_dsp\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            return rc;
        }
        (*(me)).addr = addr;
        (*(me)).size = size;
        (*(me)).hyp_assigned = ((1 as i32)) != 0;
    }
    return rc;
}

// source line 173
unsafe extern "C" fn cvp_hyp_assign_from_dsp() -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut dspVMids: u64 = (1073741832 as u64);
    let mut hlosVM: [qcom_scm_vmperm; 1] = { let mut __init: [qcom_scm_vmperm; 1] = core::mem::zeroed();
__init[0].vmid = (3 as i32);
__init[0].perm = (7 as i32);
__init };
    if (*(me)).hyp_assigned {
        rc = qcom_scm_assign_mem((*(me)).addr, (((*(me)).size) as u64), (((&raw mut (dspVMids))) as *mut u64), (((((&raw mut (hlosVM))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((1 as i32)) as u32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s failed. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_hyp_assign_from_dsp\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            return rc;
        }
        (*(me)).addr = (0 as u64);
        (*(me)).size = (0 as u32);
        (*(me)).hyp_assigned = ((0 as i32)) != 0;
    }
    return rc;
}

// source line 197
unsafe extern "C" fn cvp_dsp_rpmsg_probe(mut rpdev: *mut rpmsg_device) -> i32 {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut edge_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = (0 as i32);
    ret = of_property_read_string((((*(((*(rpdev)).dev).parent)).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (((&raw mut (edge_name))) as *mut *const u8));
    if (ret) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: glink edge 'label' not found in node\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ret;
    }
    if (strcmp(edge_name, ((b"cdsp\0".as_ptr()) as *const u8))) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to probe rpmsg device.Node name:%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_rpmsg_probe\0".as_ptr()) as *const u8), edge_name) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    (*(me)).chan = rpdev;
    (*(me)).state = (((2 as i32)) as u32);
    mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    complete((((((((&raw mut (*(me)).completions)) as *mut completion)).wrapping_offset(((8 as i32)) as isize))) as *mut completion));
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: glink probed, DSP driver ready!\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32))) };
                }
            }
        }
    }
    return ret;
}

// source line 231
unsafe extern "C" fn delete_dsp_session(mut inst: *mut msm_cvp_inst, mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry) -> i32 {
    let mut buf_list: *mut msm_cvp_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_list);
    let mut ptr_dsp_buf: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_dsp_buf: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut buf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut task: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut rc: i32 = 0 as i32;
    if (!(!(inst).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    buf_list = (((&raw mut (*(inst)).cvpdspbufs)) as *mut msm_cvp_list);
    mutex_lock((((&raw mut (*(buf_list)).lock)) as *mut mutex));
    ptr_dsp_buf = (((&raw mut (*(buf_list)).list)) as *mut list_head);
    {
        { { let __v: *mut list_head = (*((((&raw mut (*(buf_list)).list)) as *mut list_head))).next; ptr_dsp_buf = __v; __v }; { let __v: *mut list_head = (*(ptr_dsp_buf)).next; next_dsp_buf = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next_dsp_buf; ptr_dsp_buf = __v; __v }; { let __v: *mut list_head = (*(ptr_dsp_buf)).next; next_dsp_buf = __v; __v } }; }
            if !((!((list_is_head(((ptr_dsp_buf) as *const list_head), (((((&raw mut (*(buf_list)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!(ptr_dsp_buf).is_null())) {
                break '__kf_loop_1;
            }
            buf = { {
}
(((((((ptr_dsp_buf) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
            if !(buf).is_null() {
                {
                    if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: fd in list 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), (*(buf)).fd) };
                            }
                        }
                    }
                }
                if (!(!((*(buf)).smem).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Empyt smem\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32))) };
                                }
                            }
                        }
                    }
                    continue '__kf_loop_1;
                }
                {
                    if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s find device addr 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"delete_dsp_session\0".as_ptr()) as *const u8), (*((*(buf)).smem)).device_addr) };
                            }
                        }
                    }
                }
                rc = eva_fastrpc_dev_unmap_dma((*(frpc_node)).cvp_fastrpc_device, buf);
                if (rc) != 0 {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"delete_dsp_session\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016msm_cvp: %4s: %s Failed to unmap buffer 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"delete_dsp_session\0".as_ptr()) as *const u8), rc) };
}
 };
                        }
                    }
                }
                rc = cvp_release_dsp_buffers(inst, buf);
                if (rc) != 0 {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to free buffer 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"delete_dsp_session\0".as_ptr()) as *const u8), rc) };
                            }
                        }
                    }
                }
                list_del((((&raw mut (*(buf)).list)) as *mut list_head));
                cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((buf) as *mut core::ffi::c_void));
            }
        }
    }
    mutex_unlock((((&raw mut (*(buf_list)).lock)) as *mut mutex));
    task = (*(inst)).task;
    spin_lock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
    if (((((*((*(inst)).core)).resources).pm_qos).off_vote_cnt) > ((0 as u32))) {
        { let __lp = ((&raw mut (((*((*(inst)).core)).resources).pm_qos).off_vote_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } else {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Unexpected pm_qos off vote %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"delete_dsp_session\0".as_ptr()) as *const u8), (((*((*(inst)).core)).resources).pm_qos).off_vote_cnt) };
                }
            }
        }
    }
    spin_unlock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
    ops_tbl = (*((*(inst)).core)).dev_ops;
    (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).pm_qos_update).is_some())) { (((*(ops_tbl)).pm_qos_update).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
    rc = msm_cvp_close(((inst) as *mut core::ffi::c_void));
    if (rc) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Warning: Failed to close cvp instance\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    if !(task).is_null() {
        put_task_struct(task);
    }
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s DSP2CPU_DETELE_SESSION Done\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"delete_dsp_session\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return rc;
}

// source line 310
unsafe extern "C" fn eva_fastrpc_driver_get_name(mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(me)).cvp_fastrpc_name)) as *mut driver_name)).wrapping_offset((i) as isize))).status) == ((((1 as i32)) as u32))) {
                (*(frpc_node)).driver_name_idx = ((i) as u32);
                (((*(frpc_node)).cvp_fastrpc_driver).driver).name = (((((&raw mut ((*((((&raw mut (*(me)).cvp_fastrpc_name)) as *mut driver_name)).wrapping_offset((i) as isize))).name)) as *mut u8)) as *const u8);
                ((*((((&raw mut (*(me)).cvp_fastrpc_name)) as *mut driver_name)).wrapping_offset((i) as isize))).status = (((2 as i32)) as u32);
                {
                    if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s -> handle 0x%x get name %s\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_driver_get_name\0".as_ptr()) as *const u8), ((*(frpc_node)).cvp_fastrpc_driver).handle, (((*(frpc_node)).cvp_fastrpc_driver).driver).name) };
                            }
                        }
                    }
                }
                return (0 as i32);
            }
        }
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 331
unsafe extern "C" fn eva_fastrpc_driver_release_name(mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry) {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    ((*((((&raw mut (*(me)).cvp_fastrpc_name)) as *mut driver_name)).wrapping_offset(((*(frpc_node)).driver_name_idx) as isize))).status = (((1 as i32)) as u32);
}

// source line 340
unsafe extern "C" fn dequeue_frpc_node(mut node: *mut cvp_dsp_fastrpc_driver_entry) -> bool {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut refcount: u32 = 0 as u32;
    let mut max_count: u32 = 0 as u32;
    let mut rc: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
                frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
                ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                max_count = (((10 as i32)) as u32);
                rc = ((0 as i32)) != 0;
                if (!(!(node).is_null())) {
                    return rc;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: search_again
            1 => {
                ptr = (((&raw mut ((*(me)).fastrpc_driver_list).list)) as *mut list_head);
                mutex_lock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
                {
                    { { let __v: *mut list_head = (*((((&raw mut ((*(me)).fastrpc_driver_list).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
                        if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut ((*(me)).fastrpc_driver_list).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        frpc_node = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_dsp_fastrpc_driver_entry) };
                        if ((frpc_node) == (node)) {
                            refcount = ((atomic_read((((((&raw mut (*(frpc_node)).refcount)) as *mut atomic_t)) as *const atomic_t))) as u32);
                            if ((refcount) > ((0 as u32))) {
                                mutex_unlock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
                                usleep_range((((5000 as i32)) as u64), (((10000 as i32)) as u64));
                                if (({ let __old = max_count; let __nv = (__old).wrapping_sub(1); max_count = __nv; __old }) == ((0 as u32))) {
                                    {
                                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                {
                                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s timeout %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"dequeue_frpc_node\0".as_ptr()) as *const u8), refcount) };
                                                }
                                            }
                                        }
                                    }
                                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_eva_msm_cvp_dsp_81();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                                    __kforge_lbl = 2; continue '__kforge_sm;
                                }
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            list_del((((&raw mut (*(frpc_node)).list)) as *mut list_head));
                            rc = ((1 as i32)) != 0;
                            break '__kf_loop_1;
                        }
                    }
                }
                mutex_unlock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: exit
            2 => {
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

// source line 382
unsafe extern "C" fn pop_frpc_node() -> *mut cvp_dsp_fastrpc_driver_entry {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut refcount: u32 = 0 as u32;
    let mut max_count: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
                frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
                ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                max_count = (((10 as i32)) as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: search_again
            1 => {
                ptr = (((&raw mut ((*(me)).fastrpc_driver_list).list)) as *mut list_head);
                if (!(!(ptr).is_null())) {
                    frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                mutex_lock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
                {
                    { { let __v: *mut list_head = (*((((&raw mut ((*(me)).fastrpc_driver_list).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
                        if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut ((*(me)).fastrpc_driver_list).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        if (!(!(ptr).is_null())) {
                            break '__kf_loop_1;
                        }
                        frpc_node = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_dsp_fastrpc_driver_entry) };
                        if !(frpc_node).is_null() {
                            refcount = ((atomic_read((((((&raw mut (*(frpc_node)).refcount)) as *mut atomic_t)) as *const atomic_t))) as u32);
                            if ((refcount) > ((0 as u32))) {
                                mutex_unlock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
                                usleep_range((((5000 as i32)) as u64), (((10000 as i32)) as u64));
                                if (({ let __old = max_count; let __nv = (__old).wrapping_sub(1); max_count = __nv; __old }) == ((0 as u32))) {
                                    {
                                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                {
                                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s timeout\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"pop_frpc_node\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                        }
                                    }
                                    frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
                                    __kforge_lbl = 2; continue '__kforge_sm;
                                }
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            list_del((((&raw mut (*(frpc_node)).list)) as *mut list_head));
                            break '__kf_loop_1;
                        }
                    }
                }
                mutex_unlock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: exit
            2 => {
                return frpc_node;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry)
}

// source line 426
unsafe extern "C" fn cvp_dsp_rpmsg_remove(mut rpdev: *mut rpmsg_device) {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut max_num_retries: u32 = (((100 as i32)) as u32);
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: CDSP SSR triggered\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_dsp_rpmsg_remove\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(me)).rx_lock)) as *mut mutex));
    '__kf_loop_1: while ((max_num_retries) > ((0 as u32))) {
        if ((((*(me)).pending_dsp2cpu_cmd).r#type) != ((3135109838 as u32))) {
            mutex_unlock((((&raw mut (*(me)).rx_lock)) as *mut mutex));
            usleep_range((((1000 as i32)) as u64), (((5000 as i32)) as u64));
            mutex_lock((((&raw mut (*(me)).rx_lock)) as *mut mutex));
        } else {
            break '__kf_loop_1;
        }
        { let __old = max_num_retries; let __nv = (__old).wrapping_sub(1); max_num_retries = __nv; __old };
    }
    if (!((max_num_retries) != 0)) {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: stuck processing pending DSP cmds\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    cvp_hyp_assign_from_dsp();
    (*(me)).chan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_device);
    (*(me)).state = (((1 as i32)) as u32);
    mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(me)).rx_lock)) as *mut mutex));
    usleep_range((((20000 as i32)) as u64), (((50000 as i32)) as u64));
    cvp_remove_dsp_sessions();
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: CDSP SSR handled nr_maps %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_dsp_rpmsg_remove\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (nr_maps))) as *mut atomic_t)) as *const atomic_t))) };
                }
            }
        }
    }
}

// source line 465
unsafe extern "C" fn cvp_dsp_rpmsg_callback(mut rpdev: *mut rpmsg_device, mut data: *mut core::ffi::c_void, mut len: i32, mut r#priv: *mut core::ffi::c_void, mut addr: u32) -> i32 {
    let mut rsp: *mut cvp_dsp_rsp_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_rsp_msg);
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    '__lbl_exit: {
        rsp = ((data) as *mut cvp_dsp_rsp_msg);
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: type = 0x%x ret = 0x%x len = 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_rpmsg_callback\0".as_ptr()) as *const u8), (*(rsp)).r#type, (*(rsp)).ret, len) };
                    }
                }
            }
        }
        if (((((*(rsp)).r#type) < ((((8 as i32)) as u32)))) && (((((len) as u64)) == ((28u64))))) {
            if ((((*(me)).pending_dsp2cpu_rsp).r#type) == ((*(rsp)).r#type)) {
                memcpy((((((&raw mut (*(me)).pending_dsp2cpu_rsp)) as *mut cvp_dsp_rsp_msg)) as *mut core::ffi::c_void), ((rsp) as *const core::ffi::c_void), (28u64));
                complete((((((((&raw mut (*(me)).completions)) as *mut completion)).wrapping_offset(((*(rsp)).r#type) as isize))) as *mut completion));
            } else {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: CPU2DSP resp %d, pending %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_rpmsg_callback\0".as_ptr()) as *const u8), (*(rsp)).r#type, ((*(me)).pending_dsp2cpu_rsp).r#type) };
                            }
                        }
                    }
                }
                break '__lbl_exit;
            }
        } else {
            if (((((*(rsp)).r#type) < ((((24 as i32)) as u32)))) && (((((len) as u64)) == ((432u64))))) {
                if ((((*(me)).pending_dsp2cpu_cmd).r#type) != ((3135109838 as u32))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: DSP2CPU cmd:%d pending %d %d expect %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_rpmsg_callback\0".as_ptr()) as *const u8), (*(rsp)).r#type, ((*(me)).pending_dsp2cpu_cmd).r#type, len, (432u64)) };
                                }
                            }
                        }
                    }
                    break '__lbl_exit;
                }
                memcpy((((((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd)) as *mut core::ffi::c_void), ((rsp) as *const core::ffi::c_void), (432u64));
                complete((((((((&raw mut (*(me)).completions)) as *mut completion)).wrapping_offset(((8 as i32)) as isize))) as *mut completion));
            } else {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid type: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_rpmsg_callback\0".as_ptr()) as *const u8), (*(rsp)).r#type) };
                            }
                        }
                    }
                }
                return (0 as i32);
            }
        }
        return (0 as i32);
    } // label: exit
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: concurrent dsp cmd type = %d, rsp type = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((*(me)).pending_dsp2cpu_cmd).r#type, ((*(me)).pending_dsp2cpu_rsp).r#type) };
                }
            }
        }
    }
    return (0 as i32);
    0 as i32
}

// source line 512
unsafe extern "C" fn dsp_session_exist() -> bool {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
        {
            inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(inst)).session_type) == ((((4 as i32)) as u32))) {
                    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                    return ((1 as i32)) != 0;
                }
            }
        }
        mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    }
    return ((0 as i32)) != 0;
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_suspend(mut force: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cmd: cvp_dsp_cmd_msg = core::mem::zeroed::<cvp_dsp_cmd_msg>();
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut rsp: cvp_dsp_rsp_msg = core::mem::zeroed::<cvp_dsp_rsp_msg>();
    let mut retried: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
                retried = ((0 as i32)) != 0;
                if ((((force) as i32)) == ((0 as i32))) {
                    if dsp_session_exist() {
                        if (((*(me)).state) != ((((4 as i32)) as u32))) {
                            return ((16 as i32)).wrapping_neg();
                        }
                    }
                }
                (cmd).r#type = (((1 as i32)) as u32);
                mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
                if (((*(me)).state) != ((((3 as i32)) as u32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                rc = cvp_dsp_send_cmd_sync((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg), (((112u64)) as u32), (((&raw mut (rsp))) as *mut cvp_dsp_rsp_msg));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvp_dsp_send_cmd failed rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_suspend\0".as_ptr()) as *const u8), rc) };
                                }
                            }
                        }
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (((rsp).ret) == ((3 as i32))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((rsp).ret) == ((2 as i32))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: suspend dsp got EFATAL error\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_suspend\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    if (!(retried)) {
                        mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
                        retried = ((1 as i32)) != 0;
                        rc = cvp_reinit_dsp();
                        mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
                        if (rc) != 0 {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        } else {
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    } else {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                (*(me)).state = (((4 as i32)) as u32);
                {
                    if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: DSP suspended, nr_map: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), atomic_read((((((&raw mut (nr_maps))) as *mut atomic_t)) as *const atomic_t))) };
                            }
                        }
                    }
                }
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: fatal_exit
            2 => {
                (*(me)).state = (0 as u32);
                cvp_hyp_assign_from_dsp();
                rc = ((524 as i32)).wrapping_neg();
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: exit
            3 => {
                mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_resume() -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd: cvp_dsp_cmd_msg = core::mem::zeroed::<cvp_dsp_cmd_msg>();
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    (cmd).r#type = (((2 as i32)) as u32);
    if (((*(me)).state) != ((((4 as i32)) as u32))) {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s DSP not in SUSPEND state\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_dsp_resume\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return rc;
}

// source line 616
unsafe extern "C" fn cvp_remove_dsp_sessions() {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut s: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_s: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__kf_loop_1: while !({ let __v: *mut cvp_dsp_fastrpc_driver_entry = pop_frpc_node(); frpc_node = __v; __v }).is_null() {
        s = (((&raw mut ((*(frpc_node)).dsp_sessions).list)) as *mut list_head);
        if (((!(!(s).is_null()))) || ((!(!((*(s)).next).is_null())))) {
            return;
        }
        {
            { { let __v: *mut list_head = (*((((&raw mut ((*(frpc_node)).dsp_sessions).list)) as *mut list_head))).next; s = __v; __v }; { let __v: *mut list_head = (*(s)).next; next_s = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut list_head = next_s; s = __v; __v }; { let __v: *mut list_head = (*(s)).next; next_s = __v; __v } }; }
                if !((!((list_is_head(((s) as *const list_head), (((((&raw mut ((*(frpc_node)).dsp_sessions).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (((!(!(s).is_null()))) || ((!(!(next_s).is_null())))) {
                    return;
                }
                inst = { {
}
(((((((s) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
                if !(inst).is_null() {
                    mutex_lock((((&raw mut ((*(frpc_node)).dsp_sessions).lock)) as *mut mutex));
                    list_del((((&raw mut (*(inst)).dsp_list)) as *mut list_head));
                    { let __lp = ((&raw mut (*(frpc_node)).session_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    mutex_unlock((((&raw mut ((*(frpc_node)).dsp_sessions).lock)) as *mut mutex));
                    delete_dsp_session(inst, frpc_node);
                }
            }
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s DEINIT_MSM_CVP_LIST 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_remove_dsp_sessions\0".as_ptr()) as *const u8), (*(frpc_node)).dsp_sessions) };
                    }
                }
            }
        }
        DEINIT_MSM_CVP_LIST((((&raw mut (*(frpc_node)).dsp_sessions)) as *mut msm_cvp_list));
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s list_del fastrpc node 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_remove_dsp_sessions\0".as_ptr()) as *const u8), frpc_node) };
                    }
                }
            }
        }
        __fastrpc_driver_unregister((((&raw mut (*(frpc_node)).cvp_fastrpc_driver)) as *mut fastrpc_driver));
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s Unregistered fastrpc handle 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_remove_dsp_sessions\0".as_ptr()) as *const u8), (*(frpc_node)).handle) };
                    }
                }
            }
        }
        mutex_lock((((&raw mut (*(me)).driver_name_lock)) as *mut mutex));
        eva_fastrpc_driver_release_name(frpc_node);
        mutex_unlock((((&raw mut (*(me)).driver_name_lock)) as *mut mutex));
        kfree(((frpc_node) as *const core::ffi::c_void));
        frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    }
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: EVA SSR handled for CDSP\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_remove_dsp_sessions\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_shutdown() -> i32 {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut rc: i32 = 0 as i32;
    let mut cmd: cvp_dsp_cmd_msg = core::mem::zeroed::<cvp_dsp_cmd_msg>();
    let mut rsp: cvp_dsp_rsp_msg = core::mem::zeroed::<cvp_dsp_rsp_msg>();
    '__lbl_exit: {
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        rc = (0 as i32);
        (cmd).r#type = (((3 as i32)) as u32);
        mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
        if (((*(me)).state) == ((0 as u32))) {
            break '__lbl_exit;
        }
        (*(me)).state = (((5 as i32)) as u32);
        rc = cvp_dsp_send_cmd_sync((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg), (((112u64)) as u32), (((&raw mut (rsp))) as *mut cvp_dsp_rsp_msg));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvp_dsp_send_cmd failed with rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_shutdown\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            cvp_hyp_assign_from_dsp();
            break '__lbl_exit;
        }
        rc = cvp_hyp_assign_from_dsp();
    } // label: exit
    mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 707
unsafe extern "C" fn cvp_register_rpmsg_driver(mut rpmsg_driver: *mut rpmsg_driver) -> i32 {
    return __register_rpmsg_driver(rpmsg_driver, (((&raw mut (__this_module))) as *mut module));
}

// source line 716
unsafe extern "C" fn cvp_unregister_rpmsg_driver(mut rpmsg_driver: *mut rpmsg_driver) {
    unregister_rpmsg_driver(rpmsg_driver);
    return;
}

// source line 723
unsafe extern "C" fn cvp_dsp_set_queue_hdr_defaults(mut q_hdr: *mut cvp_hfi_queue_header) {
    (*(q_hdr)).qhdr_status = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_type = (((16842752 as i32)) as u32);
    (*(q_hdr)).qhdr_q_size = (((204800 as i32)) as u32);
    (*(q_hdr)).qhdr_pkt_size = (0 as u32);
    (*(q_hdr)).qhdr_rx_wm = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_tx_wm = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_rx_req = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_tx_req = (0 as u32);
    (*(q_hdr)).qhdr_rx_irq_status = (0 as u32);
    (*(q_hdr)).qhdr_tx_irq_status = (0 as u32);
    (*(q_hdr)).qhdr_read_idx = (0 as u32);
    (*(q_hdr)).qhdr_write_idx = (0 as u32);
}

// source line 739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_init_hfi_queue_hdr(mut device: *mut iris_hfi_device) {
    let mut i: u32 = 0 as u32;
    let mut q_tbl_hdr: *mut cvp_hfi_queue_table_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_queue_table_header);
    let mut q_hdr: *mut cvp_hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_queue_header);
    let mut iface_q: *mut cvp_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_iface_q_info);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            iface_q = (((((((&raw mut (*(device)).dsp_iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset((i) as isize))) as *mut cvp_iface_q_info);
            (*(iface_q)).q_hdr = ((((((*(device)).dsp_iface_q_table).align_virtual_addr).wrapping_offset(((288u64)) as isize)).wrapping_offset((((((i) as u64)).wrapping_mul((56u64)))) as isize)) as *mut core::ffi::c_void);
            cvp_dsp_set_queue_hdr_defaults((((*(iface_q)).q_hdr) as *mut cvp_hfi_queue_header));
        }
    }
    q_tbl_hdr = ((((*(device)).dsp_iface_q_table).align_virtual_addr) as *mut cvp_hfi_queue_table_header);
    (*(q_tbl_hdr)).qtbl_version = (0 as u32);
    (*(q_tbl_hdr)).device_addr = ((device) as *mut core::ffi::c_void);
    sized_strscpy((((&raw mut (*(q_tbl_hdr)).name)) as *mut u8), ((b"msm_cvp\0".as_ptr()) as *const u8), (256 as u64));
    (*(q_tbl_hdr)).qtbl_size = (((456 as u64)) as u32);
    (*(q_tbl_hdr)).qtbl_qhdr0_offset = (((288u64)) as u32);
    (*(q_tbl_hdr)).qtbl_qhdr_size = (((56u64)) as u32);
    (*(q_tbl_hdr)).qtbl_num_q = (((3 as i32)) as u32);
    (*(q_tbl_hdr)).qtbl_num_active_q = (((3 as i32)) as u32);
    iface_q = (((((((&raw mut (*(device)).dsp_iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cvp_iface_q_info);
    q_hdr = (((*(iface_q)).q_hdr) as *mut cvp_hfi_queue_header);
    (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
    { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    iface_q = (((((((&raw mut (*(device)).dsp_iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((1 as i32)) as isize))) as *mut cvp_iface_q_info);
    q_hdr = (((*(iface_q)).q_hdr) as *mut cvp_hfi_queue_header);
    (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
    { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    iface_q = (((((((&raw mut (*(device)).dsp_iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((2 as i32)) as isize))) as *mut cvp_iface_q_info);
    q_hdr = (((*(iface_q)).q_hdr) as *mut cvp_hfi_queue_header);
    (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
    { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    (*(q_hdr)).qhdr_rx_req = (0 as u32);
}

// source line 785
unsafe extern "C" fn __reinit_dsp() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut addr: u64 = 0 as u64;
    let mut size: u32 = 0 as u32;
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut rsp: cvp_dsp_rsp_msg = core::mem::zeroed::<cvp_dsp_rsp_msg>();
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    '__lbl_exit: {
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        core = (*(cvp_driver)).cvp_core;
        if ((!(core).is_null()) && (!((*(core)).dev_ops).is_null())) {
            device = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
        } else {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(device).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: NULL device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__reinit_dsp\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = cvp_dsp_shutdown();
        if (rc) != 0 {
            return rc;
        }
        cvp_remove_dsp_sessions();
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Reinit EVA DSP interface: nr_map %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), atomic_read((((((&raw mut (nr_maps))) as *mut atomic_t)) as *const atomic_t))) };
                    }
                }
            }
        }
        mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
        if (!(!(((*(device)).dsp_iface_q_table).align_virtual_addr).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: DSP HFI queue released\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__reinit_dsp\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        addr = (((*(device)).dsp_iface_q_table).mem_data).dma_handle;
        size = (((*(device)).dsp_iface_q_table).mem_data).size;
        if (((!((addr) != 0))) || ((!((size) != 0)))) {
            {
                if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: HFI queue is not ready\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__reinit_dsp\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        rc = cvp_hyp_assign_to_dsp(addr, size);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvp_hyp_assign_to_dsp. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__reinit_dsp\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        rc = cvp_dsp_send_cmd_hfi_queue(((addr) as *mut u64), size, (((&raw mut (rsp))) as *mut cvp_dsp_rsp_msg));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Send HFI Queue failed rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__reinit_dsp\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        if ((rsp).ret) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: DSP error %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__reinit_dsp\0".as_ptr()) as *const u8), (rsp).ret, (rsp).dsp_state) };
                        }
                    }
                }
            }
            rc = ((19 as i32)).wrapping_neg();
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 859
unsafe extern "C" fn cvp_reinit_dsp() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    rc = __reinit_dsp();
    if (rc) != 0 {
        mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
        (*(me)).state = (0 as u32);
        cvp_hyp_assign_from_dsp();
        mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    }
    return rc;
}

// source line 874
unsafe extern "C" fn cvp_put_fastrpc_node(mut node: *mut cvp_dsp_fastrpc_driver_entry) {
    if ((!(node).is_null()) && (((atomic_read((((((&raw mut (*(node)).refcount)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))))) {
        atomic_dec((((&raw mut (*(node)).refcount)) as *mut atomic_t));
    }
}

// source line 880
unsafe extern "C" fn cvp_get_fastrpc_node_with_handle(mut handle: u32) -> *mut cvp_dsp_fastrpc_driver_entry {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut tmp_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    mutex_lock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut ((*(me)).fastrpc_driver_list).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut ((*(me)).fastrpc_driver_list).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!(ptr).is_null())) {
                break '__kf_loop_1;
            }
            tmp_node = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_dsp_fastrpc_driver_entry) };
            if ((handle) == ((*(tmp_node)).handle)) {
                frpc_node = tmp_node;
                atomic_inc((((&raw mut (*(frpc_node)).refcount)) as *mut atomic_t));
                {
                    if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Find tmp_node with handle 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), handle) };
                            }
                        }
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s found fastrpc probe handle %pK pid 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_get_fastrpc_node_with_handle\0".as_ptr()) as *const u8), frpc_node, handle) };
                }
            }
        }
    }
    return frpc_node;
}

// source line 910
unsafe extern "C" fn cvp_fastrpc_probe(mut rpc_dev: *mut fastrpc_device) -> i32 {
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s fastrpc probe handle 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_fastrpc_probe\0".as_ptr()) as *const u8), (*(rpc_dev)).handle) };
                }
            }
        }
    }
    frpc_node = cvp_get_fastrpc_node_with_handle((((*(rpc_dev)).handle) as u32));
    if !(frpc_node).is_null() {
        (*(frpc_node)).cvp_fastrpc_device = rpc_dev;
        complete((((&raw mut (*(frpc_node)).fastrpc_probe_completion)) as *mut completion));
        cvp_put_fastrpc_node(frpc_node);
    }
    return (0 as i32);
}

// source line 927
unsafe extern "C" fn cvp_fastrpc_callback(mut rpc_dev: *mut fastrpc_device, mut fastrpc_proc_num: u32) -> i32 {
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s handle 0x%x, proc %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_fastrpc_callback\0".as_ptr()) as *const u8), (*(rpc_dev)).handle, fastrpc_proc_num) };
                }
            }
        }
    }
    eva_fastrpc_driver_unregister((((*(rpc_dev)).handle) as u32), ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 949
unsafe extern "C" fn eva_fastrpc_dev_map_dma(mut frpc_device: *mut fastrpc_device, mut buf: *mut cvp_internal_buf, mut dsp_remote_map: u32, mut v_dsp_addr: *mut u64) -> i32 {
    let mut frpc_map_buf: fastrpc_dev_map_dma = { let mut __init: fastrpc_dev_map_dma = core::mem::zeroed();
__init.buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
__init };
    let mut rc: i32 = (0 as i32);
    if ((dsp_remote_map) == ((((1 as i32)) as u32))) {
        (frpc_map_buf).buf = (*((*(buf)).smem)).dma_buf;
        (frpc_map_buf).size = (((*((*(buf)).smem)).size) as u64);
        (frpc_map_buf).attrs = (0 as u32);
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s frpc_map_buf size %d, dma_buf %pK, map %pK, 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_dev_map_dma\0".as_ptr()) as *const u8), (frpc_map_buf).size, (frpc_map_buf).buf, (((&raw mut (frpc_map_buf))) as *mut fastrpc_dev_map_dma), (((((&raw mut (frpc_map_buf))) as *mut fastrpc_dev_map_dma)) as u64)) };
                    }
                }
            }
        }
        rc = __fastrpc_driver_invoke(frpc_device, (((1 as i32)) as u32), (((((&raw mut (frpc_map_buf))) as *mut fastrpc_dev_map_dma)) as u64));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to map buffer 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"eva_fastrpc_dev_map_dma\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            return rc;
        }
        (*(buf)).fd = (((frpc_map_buf).v_dsp_addr) as i32);
        (*(v_dsp_addr)) = (frpc_map_buf).v_dsp_addr;
        atomic_inc((((&raw mut (nr_maps))) as *mut atomic_t));
    } else {
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s Buffer not mapped to dsp\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_dev_map_dma\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        (*(buf)).fd = (0 as i32);
    }
    return rc;
}

// source line 988
unsafe extern "C" fn eva_fastrpc_dev_unmap_dma(mut frpc_device: *mut fastrpc_device, mut buf: *mut cvp_internal_buf) -> i32 {
    let mut frpc_unmap_buf: fastrpc_dev_unmap_dma = { let mut __init: fastrpc_dev_unmap_dma = core::mem::zeroed();
__init.buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
__init };
    let mut rc: i32 = (0 as i32);
    if (((*(buf)).fd) != ((0 as i32))) {
        (frpc_unmap_buf).buf = (*((*(buf)).smem)).dma_buf;
        rc = __fastrpc_driver_invoke(frpc_device, (((2 as i32)) as u32), (((((&raw mut (frpc_unmap_buf))) as *mut fastrpc_dev_unmap_dma)) as u64));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"eva_fastrpc_dev_unmap_dma\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016msm_cvp: %4s: %s Failed to unmap buffer %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"eva_fastrpc_dev_unmap_dma\0".as_ptr()) as *const u8), rc) };
}
 };
                    }
                }
            }
            return rc;
        }
        if ((atomic_read((((((&raw mut (nr_maps))) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) {
            atomic_dec((((&raw mut (nr_maps))) as *mut atomic_t));
        }
    } else {
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s buffer not mapped to dsp\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_dev_unmap_dma\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 1017
unsafe extern "C" fn eva_fastrpc_dev_get_pid(mut frpc_device: *mut fastrpc_device, mut pid: *mut i32) -> i32 {
    let mut get_pid: fastrpc_dev_get_hlos_pid = { let mut __init: fastrpc_dev_get_hlos_pid = core::mem::zeroed();
__init.hlos_pid = (0 as i32);
__init };
    let mut rc: i32 = (0 as i32);
    rc = __fastrpc_driver_invoke(frpc_device, (((3 as i32)) as u32), (((((&raw mut (get_pid))) as *mut fastrpc_dev_get_hlos_pid)) as u64));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to get PID %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"eva_fastrpc_dev_get_pid\0".as_ptr()) as *const u8), rc) };
                    }
                }
            }
        }
        return rc;
    }
    (*(pid)) = (get_pid).hlos_pid;
    return rc;
}

// source line 1038
unsafe extern "C" fn eva_fastrpc_driver_add_sess(mut frpc: *mut cvp_dsp_fastrpc_driver_entry, mut inst: *mut msm_cvp_inst) {
    mutex_lock((((&raw mut ((*(frpc)).dsp_sessions).lock)) as *mut mutex));
    if !(inst).is_null() {
        list_add_tail((((&raw mut (*(inst)).dsp_list)) as *mut list_head), (((&raw mut ((*(frpc)).dsp_sessions).list)) as *mut list_head));
    } else {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect input %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"eva_fastrpc_driver_add_sess\0".as_ptr()) as *const u8), inst) };
                }
            }
        }
    }
    { let __lp = ((&raw mut (*(frpc)).session_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut ((*(frpc)).dsp_sessions).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: add dsp sess %pK fastrpc_driver %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), inst, frpc) };
                }
            }
        }
    }
}

// source line 1052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_fastrpc_unmap(mut handle: u32, mut buf: *mut cvp_internal_buf) -> i32 {
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut frpc_device: *mut fastrpc_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device);
    let mut rc: i32 = (0 as i32);
    frpc_node = cvp_get_fastrpc_node_with_handle(handle);
    if (!(!(frpc_node).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s no frpc node for dsp handle %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_fastrpc_unmap\0".as_ptr()) as *const u8), handle) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    frpc_device = (*(frpc_node)).cvp_fastrpc_device;
    rc = eva_fastrpc_dev_unmap_dma(frpc_device, buf);
    if (rc) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Fail to unmap buffer 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_fastrpc_unmap\0".as_ptr()) as *const u8), rc) };
                }
            }
        }
    }
    cvp_put_fastrpc_node(frpc_node);
    return rc;
}

// source line 1074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_del_sess(mut handle: u32, mut inst: *mut msm_cvp_inst) -> i32 {
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut sess: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut found: bool = ((0 as i32)) != 0;
    frpc_node = cvp_get_fastrpc_node_with_handle(handle);
    if (!(!(frpc_node).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s no frpc node for dsp handle %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_del_sess\0".as_ptr()) as *const u8), handle) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*(frpc_node)).dsp_sessions).lock)) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut ((*(frpc_node)).dsp_sessions).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut ((*(frpc_node)).dsp_sessions).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!(ptr).is_null())) {
                break '__kf_loop_1;
            }
            sess = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
            if ((sess) == (inst)) {
                {
                    if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s Find sess %pK to be deleted\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_del_sess\0".as_ptr()) as *const u8), inst) };
                            }
                        }
                    }
                }
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if found {
        list_del((((&raw mut (*(inst)).dsp_list)) as *mut list_head));
        { let __lp = ((&raw mut (*(frpc_node)).session_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    mutex_unlock((((&raw mut ((*(frpc_node)).dsp_sessions).lock)) as *mut mutex));
    cvp_put_fastrpc_node(frpc_node);
    return (0 as i32);
}

// source line 1110
unsafe extern "C" fn eva_fastrpc_driver_register(mut handle: u32) -> i32 {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut rc: i32 = 0 as i32;
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut skip_deregister: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_fastrpc_driver_get_name: {
        '__lbl_fail_fastrpc_driver_register: {
            me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
            rc = (0 as i32);
            frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
            skip_deregister = ((1 as i32)) != 0;
            {
                if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s -> cvp_get_fastrpc_node_with_handle hdl 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_driver_register\0".as_ptr()) as *const u8), handle) };
                        }
                    }
                }
            }
            frpc_node = cvp_get_fastrpc_node_with_handle(handle);
            if ((frpc_node) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry))) {
                {
                    if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s new fastrpc node hdl 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_driver_register\0".as_ptr()) as *const u8), handle) };
                            }
                        }
                    }
                }
                frpc_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((312u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((312u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_dsp_fastrpc_driver_entry);
                if (!(!(frpc_node).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s allocate frpc node fail\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_driver_register\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                memset(((frpc_node) as *mut core::ffi::c_void), (0 as i32), (312u64));
                (*(frpc_node)).handle = handle;
                (*(frpc_node)).cvp_fastrpc_driver = cvp_fastrpc_client;
                ((*(frpc_node)).cvp_fastrpc_driver).handle = ((handle) as i32);
                mutex_lock((((&raw mut (*(me)).driver_name_lock)) as *mut mutex));
                rc = eva_fastrpc_driver_get_name(frpc_node);
                mutex_unlock((((&raw mut (*(me)).driver_name_lock)) as *mut mutex));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s fastrpc get name fail err %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"eva_fastrpc_driver_register\0".as_ptr()) as *const u8), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_fastrpc_driver_get_name;
                }
                init_completion((((&raw mut (*(frpc_node)).fastrpc_probe_completion)) as *mut completion));
                mutex_lock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
                list_add_tail((((&raw mut (*(frpc_node)).list)) as *mut list_head), (((&raw mut ((*(me)).fastrpc_driver_list).list)) as *mut list_head));
                INIT_MSM_CVP_LIST((((&raw mut (*(frpc_node)).dsp_sessions)) as *mut msm_cvp_list));
                mutex_unlock((((&raw mut ((*(me)).fastrpc_driver_list).lock)) as *mut mutex));
                {
                    if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Add frpc node 0x%x to list\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), frpc_node) };
                            }
                        }
                    }
                }
                rc = __fastrpc_driver_register((((&raw mut (*(frpc_node)).cvp_fastrpc_driver)) as *mut fastrpc_driver));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s fastrpc driver reg fail err %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"eva_fastrpc_driver_register\0".as_ptr()) as *const u8), rc) };
                                }
                            }
                        }
                    }
                    skip_deregister = ((1 as i32)) != 0;
                    break '__lbl_fail_fastrpc_driver_register;
                }
                if (!((wait_for_completion_timeout((((&raw mut (*(frpc_node)).fastrpc_probe_completion)) as *mut completion), msecs_to_jiffies((((600 as i32)) as u32)))) != 0)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s fastrpc driver_register timeout %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"eva_fastrpc_driver_register\0".as_ptr()) as *const u8), (*(frpc_node)).handle) };
                                }
                            }
                        }
                    }
                    skip_deregister = ((0 as i32)) != 0;
                    break '__lbl_fail_fastrpc_driver_register;
                }
            } else {
                {
                    if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s fastrpc probe frpc_node %pK hdl 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_driver_register\0".as_ptr()) as *const u8), frpc_node, handle) };
                            }
                        }
                    }
                }
                cvp_put_fastrpc_node(frpc_node);
            }
            return rc;
        } // label: fail_fastrpc_driver_register
        dequeue_frpc_node(frpc_node);
        if (!(skip_deregister)) {
            __fastrpc_driver_unregister((((&raw mut (*(frpc_node)).cvp_fastrpc_driver)) as *mut fastrpc_driver));
        }
        mutex_lock((((&raw mut (*(me)).driver_name_lock)) as *mut mutex));
        eva_fastrpc_driver_release_name(frpc_node);
        mutex_unlock((((&raw mut (*(me)).driver_name_lock)) as *mut mutex));
    } // label: fail_fastrpc_driver_get_name
    kfree(((frpc_node) as *const core::ffi::c_void));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1194
unsafe extern "C" fn eva_fastrpc_driver_unregister(mut handle: u32, mut force_exit: bool) {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s Unregister fastrpc driver hdl %#x hdl %#x, f %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_driver_unregister\0".as_ptr()) as *const u8), handle, (*(dsp2cpu_cmd)).pid, ((force_exit) as u32)) };
                }
            }
        }
    }
    if ((handle) != ((((*(dsp2cpu_cmd)).pid) as u32))) {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Unregister pid != hndl %#x %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), handle, (*(dsp2cpu_cmd)).pid) };
                }
            }
        }
    }
    frpc_node = cvp_get_fastrpc_node_with_handle(handle);
    if ((frpc_node) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry))) {
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s fastrpc handle 0x%x unregistered\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_driver_unregister\0".as_ptr()) as *const u8), handle) };
                    }
                }
            }
        }
        return;
    }
    if (((((*(frpc_node)).session_cnt) == ((0 as u32)))) || ((((force_exit) as i32)) != 0)) {
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s session cnt %d, force %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"eva_fastrpc_driver_unregister\0".as_ptr()) as *const u8), (*(frpc_node)).session_cnt, ((force_exit) as u32)) };
                    }
                }
            }
        }
        DEINIT_MSM_CVP_LIST((((&raw mut (*(frpc_node)).dsp_sessions)) as *mut msm_cvp_list));
        cvp_put_fastrpc_node(frpc_node);
        if (!(dequeue_frpc_node(frpc_node))) {
            return;
        }
        __fastrpc_driver_unregister((((&raw mut (*(frpc_node)).cvp_fastrpc_driver)) as *mut fastrpc_driver));
        mutex_lock((((&raw mut (*(me)).driver_name_lock)) as *mut mutex));
        eva_fastrpc_driver_release_name(frpc_node);
        mutex_unlock((((&raw mut (*(me)).driver_name_lock)) as *mut mutex));
        kfree(((frpc_node) as *const core::ffi::c_void));
    } else {
        cvp_put_fastrpc_node(frpc_node);
    }
}

// source line 1237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_send_debug_mask() {
    let mut cmd: cvp_dsp_cmd_msg = core::mem::zeroed::<cvp_dsp_cmd_msg>();
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut rsp: cvp_dsp_rsp_msg = core::mem::zeroed::<cvp_dsp_rsp_msg>();
    let mut rc: i32 = 0 as i32;
    (cmd).r#type = (((7 as i32)) as u32);
    (cmd).eva_dsp_debug_mask = (*(me)).debug_mask;
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: debug mask 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_send_debug_mask\0".as_ptr()) as *const u8), (cmd).eva_dsp_debug_mask) };
                }
            }
        }
    }
    rc = cvp_dsp_send_cmd_sync((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg), (((112u64)) as u32), (((&raw mut (rsp))) as *mut cvp_dsp_rsp_msg));
    if (rc) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvp_dsp_send_cmd failed rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_debug_mask\0".as_ptr()) as *const u8), rc) };
                }
            }
        }
    }
}

// source line 1258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_send_hfi_queue() {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut rsp: cvp_dsp_rsp_msg = core::mem::zeroed::<cvp_dsp_rsp_msg>();
    let mut addr: u64 = 0 as u64;
    let mut size: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        rsp = { let mut __init: cvp_dsp_rsp_msg = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
        core = (*(cvp_driver)).cvp_core;
        if ((!(core).is_null()) && (!((*(core)).dev_ops).is_null())) {
            device = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
        } else {
            return;
        }
        if (!(!(device).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: NULL device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return;
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Entering %s\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
        mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
        if (!(!(((*(device)).dsp_iface_q_table).align_virtual_addr).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: DSP HFI queue released\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        addr = (((*(device)).dsp_iface_q_table).mem_data).dma_handle;
        size = (((*(device)).dsp_iface_q_table).mem_data).size;
        if (((!((addr) != 0))) || ((!((size) != 0)))) {
            {
                if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: HFI queue is not ready\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        if (((((*(me)).state) != ((((2 as i32)) as u32)))) && ((((*(me)).state) != ((((5 as i32)) as u32))))) {
            {
                if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: DSP is not probed or  not in proper state. me->state = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8), (*(me)).state) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: DSP probed successfully, me->state = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), (*(me)).state) };
                    }
                }
            }
        }
        rc = cvp_hyp_assign_to_dsp(addr, size);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvp_hyp_assign_to_dsp. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        if (((*(me)).state) == ((((2 as i32)) as u32))) {
            cvp_dsp_init_hfi_queue_hdr(device);
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Done init of HFI queue headers\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
        }
        rc = cvp_dsp_send_cmd_hfi_queue(((addr) as *mut u64), size, (((&raw mut (rsp))) as *mut cvp_dsp_rsp_msg));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Send HFI Queue failed rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        if (((rsp).ret) == ((5 as i32))) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s unsupported cmd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8), (rsp).r#type) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        if (((((rsp).ret) == ((2 as i32)))) || ((((rsp).ret) == ((3 as i32))))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s fatal error returned %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8), (rsp).dsp_state, (rsp).ret) };
                        }
                    }
                }
            }
            (*(me)).state = (0 as u32);
            cvp_hyp_assign_from_dsp();
            break '__lbl_exit;
        } else {
            if (((rsp).ret) == ((4 as i32))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s dsp invalid state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8), (rsp).dsp_state) };
                            }
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
                if (cvp_reinit_dsp()) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s reinit dsp fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
                    return;
                }
                mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
            }
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: dsp initialized\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"cvp_dsp_send_hfi_queue\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        (*(me)).state = (((3 as i32)) as u32);
    } // label: exit
    mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
}

// source line 1359
unsafe extern "C" fn get_inst_from_dsp(mut session_cpu_high: u32, mut session_cpu_low: u32) -> *mut core::ffi::c_void {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut sess_inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut inst: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((((session_cpu_high) == ((0 as u32)))) && (false)) {
        inst = ((((session_cpu_low) as u64)) as *mut core::ffi::c_void);
    } else {
        if ((((session_cpu_high) != ((0 as u32)))) && (true)) {
            inst = ((((((((session_cpu_high) as u64)) << (((32 as i32)) as u32))) | (((session_cpu_low) as u64)))) as *mut core::ffi::c_void);
        } else {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid _cpu_high = 0x%x _cpu_low = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"get_inst_from_dsp\0".as_ptr()) as *const u8), session_cpu_high, session_cpu_low) };
                        }
                    }
                }
            }
            inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            return inst;
        }
    }
    core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
        {
            sess_inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(sess_inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; sess_inst = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(sess_inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(sess_inst)).session_type) == ((((4 as i32)) as u32))) {
                    if ((sess_inst) == (((inst) as *mut msm_cvp_inst))) {
                        mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                        return inst;
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
        inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return inst;
}

// source line 1398
unsafe extern "C" fn print_power(mut pwr_req: *const eva_power_req) {
    if !(pwr_req).is_null() {
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Clock: Fdu %d Ica %d Od %d Mpu %d Fw %d\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), (*(pwr_req)).clock_fdu, (*(pwr_req)).clock_ica, (*(pwr_req)).clock_od, (*(pwr_req)).clock_mpu, (*(pwr_req)).clock_fw) };
                    }
                }
            }
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: OpClock: Fdu %d Ica %d Od %d Mpu %d Fw %d\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), (*(pwr_req)).op_clock_fdu, (*(pwr_req)).op_clock_ica, (*(pwr_req)).op_clock_od, (*(pwr_req)).op_clock_mpu, (*(pwr_req)).op_clock_fw) };
                    }
                }
            }
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Actual Bw: Ddr %d, SysCache %d\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), (*(pwr_req)).bw_ddr, (*(pwr_req)).bw_sys_cache) };
                    }
                }
            }
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: OpBw: Ddr %d, SysCache %d\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), (*(pwr_req)).op_bw_ddr, (*(pwr_req)).op_bw_sys_cache) };
                    }
                }
            }
        }
    }
}

// source line 1416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_sess_create(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut inst_handle: u64 = 0 as u64;
    let mut pid: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp2cpu_cmd);
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut pid_s: *mut pid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pid);
    let mut task: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut frpc_device: *mut fastrpc_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device);
    '__lbl_fail_lookup: {
        '__lbl_fail_pid: {
            '__lbl_fail_msm_cvp_open: {
                '__lbl_fail_get_session_info: {
                    me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
                    inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
                    inst_handle = (0 as u64);
                    rc = (0 as i32);
                    dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
                    frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
                    pid_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pid);
                    task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
                    (*(cmd)).ret = (0 as i32);
                    {
                        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s sess Type %d Mask %d Prio %d Sec %d hdl 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_type, (*(dsp2cpu_cmd)).kernel_mask, (*(dsp2cpu_cmd)).session_prio, (*(dsp2cpu_cmd)).is_secure, (*(dsp2cpu_cmd)).pid) };
                                }
                            }
                        }
                    }
                    rc = eva_fastrpc_driver_register((((*(dsp2cpu_cmd)).pid) as u32));
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Register fastrpc driver fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                        }
                        (*(cmd)).ret = ((1 as i32)).wrapping_neg();
                        return;
                    }
                    frpc_node = cvp_get_fastrpc_node_with_handle((((*(dsp2cpu_cmd)).pid) as u32));
                    if (!(!(frpc_node).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s cannot get fastrpc node from pid %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).pid) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_lookup;
                    }
                    if (!(!((*(frpc_node)).cvp_fastrpc_device).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid fastrpc device from pid %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).pid) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_pid;
                    }
                    frpc_device = (*(frpc_node)).cvp_fastrpc_device;
                    rc = eva_fastrpc_dev_get_pid(frpc_device, (((((&raw mut (pid))) as *mut u32)) as *mut i32));
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to map buffer 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8), rc) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_pid;
                    }
                    pid_s = find_get_pid(((pid) as i32));
                    if ((pid_s) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut pid))) {
                        {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect pid %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8), pid) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_pid;
                    }
                    {
                        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s get pid_s 0x%x from hdl 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8), pid_s, (*(dsp2cpu_cmd)).pid) };
                                }
                            }
                        }
                    }
                    task = get_pid_task(pid_s, (((1 as i32)) as u32));
                    if (!(!(task).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s task doesn't exist\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_pid;
                    }
                    inst = msm_cvp_open((4 as i32), task);
                    if (!(!(inst).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed create instance\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_msm_cvp_open;
                    }
                    (*(inst)).dsp_handle = (((*(dsp2cpu_cmd)).pid) as u32);
                    ((*(inst)).prop).kernel_mask = (*(dsp2cpu_cmd)).kernel_mask;
                    ((*(inst)).prop).r#type = (*(dsp2cpu_cmd)).session_type;
                    ((*(inst)).prop).priority = (*(dsp2cpu_cmd)).session_prio;
                    ((*(inst)).prop).is_secure = (*(dsp2cpu_cmd)).is_secure;
                    ((*(inst)).prop).dsp_mask = (*(dsp2cpu_cmd)).dsp_access_mask;
                    eva_fastrpc_driver_add_sess(frpc_node, inst);
                    rc = msm_cvp_session_create(inst);
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Warning: send Session Create failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_get_session_info;
                    } else {
                        {
                            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s DSP Session Create done\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                        }
                    }
                    rc = msm_cvp_get_session_info(inst, (((&raw mut (*(cmd)).session_id)) as *mut u32));
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Warning: get session index failed %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_get_session_info;
                    }
                    inst_handle = ((inst) as u64);
                    (*(cmd)).session_cpu_high = ((((((inst_handle) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
                    (*(cmd)).session_cpu_low = ((((inst_handle) & ((((4294967295 as i64)) as u64)))) as u32);
                    cvp_put_fastrpc_node(frpc_node);
                    (*(inst)).task = task;
                    {
                        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s CREATE_SESS id 0x%x, cpu_low 0x%x, cpu_high 0x%x inst %pK, inst->session %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_create\0".as_ptr()) as *const u8), (*(cmd)).session_id, (*(cmd)).session_cpu_low, (*(cmd)).session_cpu_high, inst, (*(inst)).session) };
                                }
                            }
                        }
                    }
                    spin_lock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
                    { let __lp = ((&raw mut (((*((*(inst)).core)).resources).pm_qos).off_vote_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    spin_unlock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
                    ops_tbl = (*((*(inst)).core)).dev_ops;
                    (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).pm_qos_update).is_some())) { (((*(ops_tbl)).pm_qos_update).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
                    return;
                } // label: fail_get_session_info
                msm_cvp_close(((inst) as *mut core::ffi::c_void));
            } // label: fail_msm_cvp_open
            put_task_struct(task);
        } // label: fail_pid
        cvp_put_fastrpc_node(frpc_node);
    } // label: fail_lookup
    eva_fastrpc_driver_unregister((((*(dsp2cpu_cmd)).pid) as u32), ((0 as i32)) != 0);
    (*(cmd)).ret = ((1 as i32)).wrapping_neg();
}

// source line 1541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_sess_delete(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut rc: i32 = 0 as i32;
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp2cpu_cmd);
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    let mut task: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    '__lbl_dsp_fail_delete: {
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
        frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
        task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
        (*(cmd)).ret = (0 as i32);
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s sess id 0x%x low 0x%x high 0x%x, pid 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_delete\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_id, (*(dsp2cpu_cmd)).session_cpu_low, (*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).pid) };
                    }
                }
            }
        }
        inst = ((get_inst_from_dsp((*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).session_cpu_low)) as *mut msm_cvp_inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect session ID\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_sess_delete\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            break '__lbl_dsp_fail_delete;
        }
        frpc_node = cvp_get_fastrpc_node_with_handle((((*(dsp2cpu_cmd)).pid) as u32));
        if (!(!(frpc_node).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s pid 0x%x not registered with fastrpc, but allow delete session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_sess_delete\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).pid) };
                        }
                    }
                }
            }
        }
        if !(frpc_node).is_null() {
            cvp_put_fastrpc_node(frpc_node);
        }
        task = (*(inst)).task;
        spin_lock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
        if (((((*((*(inst)).core)).resources).pm_qos).off_vote_cnt) > ((0 as u32))) {
            { let __lp = ((&raw mut (((*((*(inst)).core)).resources).pm_qos).off_vote_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        } else {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Unexpected pm_qos off vote %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__dsp_cvp_sess_delete\0".as_ptr()) as *const u8), (((*((*(inst)).core)).resources).pm_qos).off_vote_cnt) };
                    }
                }
            }
        }
        spin_unlock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
        ops_tbl = (*((*(inst)).core)).dev_ops;
        (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).pm_qos_update).is_some())) { (((*(ops_tbl)).pm_qos_update).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
        rc = msm_cvp_close(((inst) as *mut core::ffi::c_void));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Warning: Failed to close cvp instance\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            break '__lbl_dsp_fail_delete;
        }
        if !(frpc_node).is_null() {
            eva_fastrpc_driver_unregister((((*(dsp2cpu_cmd)).pid) as u32), ((0 as i32)) != 0);
        }
        if !(task).is_null() {
            put_task_struct(task);
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s DSP2CPU_DETELE_SESSION Done, nr_maps %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_delete\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (nr_maps))) as *mut atomic_t)) as *const atomic_t))) };
                    }
                }
            }
        }
    } // label: dsp_fail_delete
    return;
}

// source line 1615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_power_req(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut rc: i32 = 0 as i32;
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp2cpu_cmd);
    '__lbl_dsp_fail_power_req: {
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
        (*(cmd)).ret = (0 as i32);
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s sess id 0x%x, low 0x%x, high 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_power_req\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_id, (*(dsp2cpu_cmd)).session_cpu_low, (*(dsp2cpu_cmd)).session_cpu_high) };
                    }
                }
            }
        }
        inst = ((get_inst_from_dsp((*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).session_cpu_low)) as *mut msm_cvp_inst);
        if (!(!(inst).is_null())) {
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            break '__lbl_dsp_fail_power_req;
        }
        print_power((((((&raw mut (*(dsp2cpu_cmd)).power_req)) as *mut eva_power_req)) as *const eva_power_req));
        (*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(dsp2cpu_cmd)).power_req).clock_fdu;
        (*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((*(dsp2cpu_cmd)).power_req).clock_ica;
        (*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((*(dsp2cpu_cmd)).power_req).clock_od;
        (*((((&raw mut ((*(inst)).prop).cycles)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(dsp2cpu_cmd)).power_req).clock_mpu;
        ((*(inst)).prop).fw_cycles = ((*(dsp2cpu_cmd)).power_req).clock_fw;
        ((*(inst)).prop).ddr_bw = ((*(dsp2cpu_cmd)).power_req).bw_ddr;
        ((*(inst)).prop).ddr_cache = ((*(dsp2cpu_cmd)).power_req).bw_sys_cache;
        (*((((&raw mut ((*(inst)).prop).op_cycles)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(dsp2cpu_cmd)).power_req).op_clock_fdu;
        (*((((&raw mut ((*(inst)).prop).op_cycles)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((*(dsp2cpu_cmd)).power_req).op_clock_ica;
        (*((((&raw mut ((*(inst)).prop).op_cycles)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((*(dsp2cpu_cmd)).power_req).op_clock_od;
        (*((((&raw mut ((*(inst)).prop).op_cycles)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(dsp2cpu_cmd)).power_req).op_clock_mpu;
        ((*(inst)).prop).fw_op_cycles = ((*(dsp2cpu_cmd)).power_req).op_clock_fw;
        ((*(inst)).prop).ddr_op_bw = ((*(dsp2cpu_cmd)).power_req).op_bw_ddr;
        ((*(inst)).prop).ddr_op_cache = ((*(dsp2cpu_cmd)).power_req).op_bw_sys_cache;
        rc = msm_cvp_update_power(inst);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed update power\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_power_req\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            break '__lbl_dsp_fail_power_req;
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s DSP2CPU_POWER_REQUEST Done\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_power_req\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
    } // label: dsp_fail_power_req
    return;
}

// source line 1671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_buf_register(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut kmd: *mut eva_kmd_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_arg);
    let mut kmd_buf: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut rc: i32 = 0 as i32;
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp2cpu_cmd);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_dsp_fail_buf_reg: {
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
        (*(cmd)).ret = (0 as i32);
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s sess id 0x%x, low 0x%x, high 0x%x, pid 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_buf_register\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_id, (*(dsp2cpu_cmd)).session_cpu_low, (*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).pid) };
                    }
                }
            }
        }
        inst = ((get_inst_from_dsp((*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).session_cpu_low)) as *mut msm_cvp_inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect session ID\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_buf_register\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            return;
        }
        kmd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut eva_kmd_arg);
        if (!(!(kmd).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s kzalloc failure\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_buf_register\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            return;
        }
        (*(kmd)).r#type = (((268439555 as i32)) as u32);
        kmd_buf = (((&raw mut ((*(kmd)).data).regbuf)) as *mut eva_kmd_buffer);
        (*(kmd_buf)).r#type = (((1 as i32)) as u32);
        (*(kmd_buf)).index = ((*(dsp2cpu_cmd)).sbuf).index;
        (*(kmd_buf)).fd = ((*(dsp2cpu_cmd)).sbuf).fd;
        (*(kmd_buf)).size = ((*(dsp2cpu_cmd)).sbuf).size;
        (*(kmd_buf)).offset = ((*(dsp2cpu_cmd)).sbuf).offset;
        (*(kmd_buf)).pixelformat = (0 as u32);
        (*(kmd_buf)).flags = (0 as u32);
        rc = msm_cvp_register_buffer(inst, kmd_buf);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to register buffer\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_buf_register\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            break '__lbl_dsp_fail_buf_reg;
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s register buffer done\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_buf_register\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        ((*(cmd)).sbuf).iova = (*((((&raw mut (*(kmd_buf)).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        ((*(cmd)).sbuf).size = (*(kmd_buf)).size;
        ((*(cmd)).sbuf).fd = (*(kmd_buf)).fd;
        ((*(cmd)).sbuf).index = (*(kmd_buf)).index;
        ((*(cmd)).sbuf).offset = (*(kmd_buf)).offset;
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: fd %d, iova 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_buf_register\0".as_ptr()) as *const u8), ((*(cmd)).sbuf).fd, ((*(cmd)).sbuf).iova) };
                    }
                }
            }
        }
    } // label: dsp_fail_buf_reg
    kfree(((kmd) as *const core::ffi::c_void));
}

// source line 1734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_buf_deregister(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut kmd: *mut eva_kmd_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_arg);
    let mut kmd_buf: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut rc: i32 = 0 as i32;
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp2cpu_cmd);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_dsp_buf_dereg: {
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
        (*(cmd)).ret = (0 as i32);
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s : sess id 0x%x, low 0x%x, high 0x%x, hdl 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_buf_deregister\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_id, (*(dsp2cpu_cmd)).session_cpu_low, (*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).pid) };
                    }
                }
            }
        }
        inst = ((get_inst_from_dsp((*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).session_cpu_low)) as *mut msm_cvp_inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect session ID\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_buf_deregister\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            return;
        }
        kmd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut eva_kmd_arg);
        if (!(!(kmd).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s kzalloc failure\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_buf_deregister\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            return;
        }
        (*(kmd)).r#type = (((268439556 as i32)) as u32);
        kmd_buf = (((&raw mut ((*(kmd)).data).regbuf)) as *mut eva_kmd_buffer);
        (*(kmd_buf)).r#type = (((268439556 as i32)) as u32);
        (*(kmd_buf)).r#type = (((1 as i32)) as u32);
        (*(kmd_buf)).index = ((*(dsp2cpu_cmd)).sbuf).index;
        (*(kmd_buf)).fd = ((*(dsp2cpu_cmd)).sbuf).fd;
        (*(kmd_buf)).size = ((*(dsp2cpu_cmd)).sbuf).size;
        (*(kmd_buf)).offset = ((*(dsp2cpu_cmd)).sbuf).offset;
        (*(kmd_buf)).pixelformat = (0 as u32);
        (*(kmd_buf)).flags = (0 as u32);
        rc = msm_cvp_unregister_buffer(inst, kmd_buf);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to deregister buffer\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_buf_deregister\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
            break '__lbl_fail_dsp_buf_dereg;
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s deregister buffer done\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_buf_deregister\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
    } // label: fail_dsp_buf_dereg
    kfree(((kmd) as *const core::ffi::c_void));
}

// source line 1792
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_mem_alloc(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut rc: i32 = 0 as i32;
    let mut buf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp2cpu_cmd);
    let mut v_dsp_addr: u64 = 0 as u64;
    let mut frpc_device: *mut fastrpc_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device);
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    '__lbl_fail_fastrpc_node: {
        '__lbl_fail_kzalloc_buf: {
            '__lbl_fail_allocate_dsp_buf: {
                '__lbl_fail_fastrpc_dev_map_dma: {
                    me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
                    buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
                    dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
                    v_dsp_addr = (0 as u64);
                    frpc_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device);
                    frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
                    (*(cmd)).ret = (0 as i32);
                    {
                        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s sess id 0x%x, low 0x%x, high 0x%x, hdl 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_mem_alloc\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_id, (*(dsp2cpu_cmd)).session_cpu_low, (*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).pid) };
                                }
                            }
                        }
                    }
                    inst = ((get_inst_from_dsp((*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).session_cpu_low)) as *mut msm_cvp_inst);
                    if (!(!(inst).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect session ID\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_mem_alloc\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                        }
                        (*(cmd)).ret = ((1 as i32)).wrapping_neg();
                        return;
                    }
                    frpc_node = cvp_get_fastrpc_node_with_handle((((*(dsp2cpu_cmd)).pid) as u32));
                    if (!(!(frpc_node).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to find fastrpc node 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_mem_alloc\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).pid) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_fastrpc_node;
                    }
                    frpc_device = (*(frpc_node)).cvp_fastrpc_device;
                    buf = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut cvp_internal_buf);
                    if (!(!(buf).is_null())) {
                        break '__lbl_fail_kzalloc_buf;
                    }
                    rc = cvp_allocate_dsp_bufs(inst, buf, ((*(dsp2cpu_cmd)).sbuf).size, ((*(dsp2cpu_cmd)).sbuf).r#type);
                    if (rc) != 0 {
                        break '__lbl_fail_allocate_dsp_buf;
                    }
                    rc = eva_fastrpc_dev_map_dma(frpc_device, buf, ((*(dsp2cpu_cmd)).sbuf).dsp_remote_map, (((&raw mut (v_dsp_addr))) as *mut u64));
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to map buffer 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_mem_alloc\0".as_ptr()) as *const u8), rc) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_fastrpc_dev_map_dma;
                    }
                    mutex_lock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
                    list_add_tail((((&raw mut (*(buf)).list)) as *mut list_head), (((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head));
                    mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
                    {
                        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s allocate buffer done, addr 0x%llx\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_mem_alloc\0".as_ptr()) as *const u8), v_dsp_addr) };
                                }
                            }
                        }
                    }
                    ((*(cmd)).sbuf).size = (*((*(buf)).smem)).size;
                    ((*(cmd)).sbuf).fd = (((*(buf)).fd) as u32);
                    ((*(cmd)).sbuf).offset = (0 as u32);
                    ((*(cmd)).sbuf).iova = (*((*(buf)).smem)).device_addr;
                    ((*(cmd)).sbuf).v_dsp_addr = v_dsp_addr;
                    {
                        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: size %d, iova 0x%x, v_dsp_addr 0x%llx id %#x, fd %#x, refcount %d\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_mem_alloc\0".as_ptr()) as *const u8), ((*(cmd)).sbuf).size, ((*(cmd)).sbuf).iova, ((*(cmd)).sbuf).v_dsp_addr, (*(dsp2cpu_cmd)).session_id, (*((*(buf)).smem)).fd, (*((*(buf)).smem)).refcount) };
                                }
                            }
                        }
                    }
                    cvp_put_fastrpc_node(frpc_node);
                    return;
                } // label: fail_fastrpc_dev_map_dma
                cvp_release_dsp_buffers(inst, buf);
            } // label: fail_allocate_dsp_buf
            cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((buf) as *mut core::ffi::c_void));
        } // label: fail_kzalloc_buf
    } // label: fail_fastrpc_node
    (*(cmd)).ret = ((1 as i32)).wrapping_neg();
    cvp_put_fastrpc_node(frpc_node);
    return;
}

// source line 1880
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_mem_free(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut rc: i32 = 0 as i32;
    let mut buf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut buf_list: *mut msm_cvp_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_list);
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp2cpu_cmd);
    let mut frpc_device: *mut fastrpc_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device);
    let mut frpc_node: *mut cvp_dsp_fastrpc_driver_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
    '__lbl_fail_fastrpc_dev_unmap_dma: {
        '__lbl_fail_release_buf: {
            me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
            buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
            ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            buf_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_list);
            dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
            frpc_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fastrpc_device);
            frpc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_fastrpc_driver_entry);
            (*(cmd)).ret = (0 as i32);
            {
                if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s sess id 0x%x, low 0x%x, high 0x%x, hnl 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_mem_free\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_id, (*(dsp2cpu_cmd)).session_cpu_low, (*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).pid) };
                        }
                    }
                }
            }
            inst = ((get_inst_from_dsp((*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).session_cpu_low)) as *mut msm_cvp_inst);
            if (!(!(inst).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to get inst\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_mem_free\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                (*(cmd)).ret = ((1 as i32)).wrapping_neg();
                return;
            }
            frpc_node = cvp_get_fastrpc_node_with_handle((((*(dsp2cpu_cmd)).pid) as u32));
            if (!(!(frpc_node).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to find fastrpc node 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_mem_free\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).pid) };
                            }
                        }
                    }
                }
                (*(cmd)).ret = ((1 as i32)).wrapping_neg();
                return;
            }
            frpc_device = (*(frpc_node)).cvp_fastrpc_device;
            buf_list = (((&raw mut (*(inst)).cvpdspbufs)) as *mut msm_cvp_list);
            mutex_lock((((&raw mut (*(buf_list)).lock)) as *mut mutex));
            {
                { { let __v: *mut list_head = (*((((&raw mut (*(buf_list)).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
                    if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut (*(buf_list)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (!(!(ptr).is_null())) {
                        break '__kf_loop_1;
                    }
                    buf = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
                    if (!(!((*(buf)).smem).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: Empyt smem\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32))) };
                                    }
                                }
                            }
                        }
                        continue '__kf_loop_1;
                    }
                    if (((((*((*(buf)).smem)).device_addr) == (((*(dsp2cpu_cmd)).sbuf).iova))) && ((((((*(buf)).fd) as u32)) == (((*(dsp2cpu_cmd)).sbuf).fd)))) {
                        {
                            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s find device addr 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_mem_free\0".as_ptr()) as *const u8), (*((*(buf)).smem)).device_addr) };
                                    }
                                }
                            }
                        }
                        {
                            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: fd in list 0x%x, fd from dsp 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), (*(buf)).fd, ((*(dsp2cpu_cmd)).sbuf).fd) };
                                    }
                                }
                            }
                        }
                        rc = eva_fastrpc_dev_unmap_dma(frpc_device, buf);
                        if (rc) != 0 {
                            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
                            break '__lbl_fail_fastrpc_dev_unmap_dma;
                        }
                        rc = cvp_release_dsp_buffers(inst, buf);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to free buffer 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_mem_free\0".as_ptr()) as *const u8), rc) };
                                        }
                                    }
                                }
                            }
                            (*(cmd)).ret = ((1 as i32)).wrapping_neg();
                            break '__lbl_fail_release_buf;
                        }
                        list_del((((&raw mut (*(buf)).list)) as *mut list_head));
                        cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((buf) as *mut core::ffi::c_void));
                        break '__kf_loop_1;
                    }
                }
            }
        } // label: fail_release_buf
    } // label: fail_fastrpc_dev_unmap_dma
    mutex_unlock((((&raw mut (*(buf_list)).lock)) as *mut mutex));
    cvp_put_fastrpc_node(frpc_node);
}

// source line 1969
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_sess_start(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut rc: i32 = 0 as i32;
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
    (*(cmd)).ret = (0 as i32);
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s sess id 0x%x, low 0x%x, high 0x%x, pid 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_start\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_id, (*(dsp2cpu_cmd)).session_cpu_low, (*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).pid) };
                }
            }
        }
    }
    inst = ((get_inst_from_dsp((*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).session_cpu_low)) as *mut msm_cvp_inst);
    if (((!(!(inst).is_null()))) || ((!(is_cvp_inst_valid(inst))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect session ID %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_sess_start\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        (*(cmd)).ret = ((1 as i32)).wrapping_neg();
        return;
    }
    sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
    spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    if (((*(sq)).state) == ((((2 as i32)) as u32))) {
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: DSP double started session %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), inst) };
                    }
                }
            }
        }
        return;
    }
    spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    rc = msm_cvp_session_start(inst, (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_arg));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to start session %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_sess_start\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        (*(cmd)).ret = ((1 as i32)).wrapping_neg();
        return;
    }
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s session started\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_start\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
}

// source line 2014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_sess_stop(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut rc: i32 = 0 as i32;
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
    (*(cmd)).ret = (0 as i32);
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s sess id 0x%x, low 0x%x, high 0x%x, pid 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_stop\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_id, (*(dsp2cpu_cmd)).session_cpu_low, (*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).pid) };
                }
            }
        }
    }
    inst = ((get_inst_from_dsp((*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).session_cpu_low)) as *mut msm_cvp_inst);
    if (((!(!(inst).is_null()))) || ((!(is_cvp_inst_valid(inst))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect session ID %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_sess_stop\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        (*(cmd)).ret = ((1 as i32)).wrapping_neg();
        return;
    }
    sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
    spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    if (((*(sq)).state) == ((((3 as i32)) as u32))) {
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: DSP double stopped session %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), inst) };
                    }
                }
            }
        }
        return;
    }
    spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    rc = msm_cvp_session_stop(inst, (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_arg));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to stop session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_sess_stop\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        (*(cmd)).ret = ((1 as i32)).wrapping_neg();
        return;
    }
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s session stoppd\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_sess_stop\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
}

// source line 2059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dsp_cvp_set_session_name(mut cmd: *mut cvp_dsp_cmd_msg) {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut dsp2cpu_cmd: *mut cvp_dsp2cpu_cmd = (((&raw mut (*(me)).pending_dsp2cpu_cmd)) as *mut cvp_dsp2cpu_cmd);
    let mut session_prop: *mut cvp_session_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_prop);
    (*(cmd)).ret = (0 as i32);
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s sess id 0x%x, low 0x%x, high 0x%x, pid 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_cvp_set_session_name\0".as_ptr()) as *const u8), (*(dsp2cpu_cmd)).session_id, (*(dsp2cpu_cmd)).session_cpu_low, (*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).pid) };
                }
            }
        }
    }
    inst = ((get_inst_from_dsp((*(dsp2cpu_cmd)).session_cpu_high, (*(dsp2cpu_cmd)).session_cpu_low)) as *mut msm_cvp_inst);
    if (((!(!(inst).is_null()))) || ((!(is_cvp_inst_valid(inst))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect session ID %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_cvp_set_session_name\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        (*(cmd)).ret = ((1 as i32)).wrapping_neg();
        return;
    }
    session_prop = (((&raw mut (*(inst)).prop)) as *mut cvp_session_prop);
    memcpy((((((&raw mut (*(session_prop)).session_name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(dsp2cpu_cmd)).session_name)) as *mut u8)) as *const core::ffi::c_void), (((256 as i32)) as u64));
}

// source line 2089
unsafe extern "C" fn cvp_dsp_thread(mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut old_state: i32 = 0 as i32;
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut cmd: cvp_dsp_cmd_msg = core::mem::zeroed::<cvp_dsp_cmd_msg>();
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
                core = (*(cvp_driver)).cvp_core;
                if (!(!(core).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to find core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_thread\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ops_tbl = (*(core)).dev_ops;
                if (!(!(ops_tbl).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid device handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_thread\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: wait_dsp
            1 => {
                rc = wait_for_completion_interruptible((((((((&raw mut (*(me)).completions)) as *mut completion)).wrapping_offset(((8 as i32)) as isize))) as *mut completion));
                if (((*(me)).state) == ((0 as u32))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((*(me)).state) == ((((1 as i32)) as u32))) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (((*(me)).state) == ((((2 as i32)) as u32))) {
                    cvp_dsp_send_hfi_queue();
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                memset((((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg)) as *mut core::ffi::c_void), (0 as i32), (112u64));
                (cmd).r#type = ((*(me)).pending_dsp2cpu_cmd).r#type;
                if ((rc) == (((512 as i32)).wrapping_neg())) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s received interrupt signal\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_dsp_thread\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                } else {
                    mutex_lock((((&raw mut (*(me)).rx_lock)) as *mut mutex));
                    if (((*(me)).state) == ((((1 as i32)) as u32))) {
                        mutex_unlock((((&raw mut (*(me)).rx_lock)) as *mut mutex));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    match ((((*(me)).pending_dsp2cpu_cmd).r#type) as i128) {
                        11 => '__kf_sw_1: {
                            {
                                mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
                                if (((*(me)).state) == ((((3 as i32)) as u32))) {
                                    (cmd).ret = (0 as i32);
                                    mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
                                    break '__kf_sw_1;
                                }
                                old_state = (((*(me)).state) as i32);
                                (*(me)).state = (((3 as i32)) as u32);
                                rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).resume).is_some())) { (((*(ops_tbl)).resume).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
                                if (rc) != 0 {
                                    {
                                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                {
                                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed to resume cvp\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_dsp_thread\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                        }
                                    }
                                    (*(me)).state = ((old_state) as u32);
                                    mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
                                    (cmd).ret = (1 as i32);
                                    break '__kf_sw_1;
                                }
                                mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
                                (cmd).ret = (0 as i32);
                                break '__kf_sw_1;
                            }
                        },
                        12 => '__kf_sw_1: {
                            {
                                (*(me)).state = (((4 as i32)) as u32);
                                (cmd).ret = (0 as i32);
                                break '__kf_sw_1;
                            }
                        },
                        13 => '__kf_sw_1: {
                            {
                                __dsp_cvp_sess_create((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        14 => '__kf_sw_1: {
                            {
                                __dsp_cvp_sess_delete((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        15 => '__kf_sw_1: {
                            {
                                __dsp_cvp_power_req((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        17 => '__kf_sw_1: {
                            {
                                __dsp_cvp_buf_register((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        18 => '__kf_sw_1: {
                            {
                                __dsp_cvp_buf_deregister((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        19 => '__kf_sw_1: {
                            {
                                __dsp_cvp_mem_alloc((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        20 => '__kf_sw_1: {
                            {
                                __dsp_cvp_mem_free((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        21 => '__kf_sw_1: {
                            {
                                __dsp_cvp_sess_start((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        22 => '__kf_sw_1: {
                            {
                                __dsp_cvp_sess_stop((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        23 => '__kf_sw_1: {
                            {
                                __dsp_cvp_set_session_name((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg));
                                break '__kf_sw_1;
                            }
                        },
                        _ => '__kf_sw_1: {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: unrecognaized dsp cmds: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((*(me)).pending_dsp2cpu_cmd).r#type) };
                                        }
                                    }
                                }
                            }
                            break '__kf_sw_1;
                        },
                    }
                    ((*(me)).pending_dsp2cpu_cmd).r#type = (3135109838 as u32);
                    mutex_unlock((((&raw mut (*(me)).rx_lock)) as *mut mutex));
                }
                rc = cvp_dsp_send_cmd((((&raw mut (cmd))) as *mut cvp_dsp_cmd_msg), (((112u64)) as u32));
                if (rc) != 0 {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvp_dsp_send_cmd failed rc = %d cmd type=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_thread\0".as_ptr()) as *const u8), rc, (cmd).r#type) };
                            }
                        }
                    }
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: exit
            2 => {
                {
                    if (((msm_cvp_debug) & ((61416 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: dsp thread exit\n\0".as_ptr()) as *const u8), get_debug_level_str((61416 as i32))) };
                            }
                        }
                    }
                }
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_device_init() -> i32 {
    let mut me: *mut cvp_dsp_apps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_apps);
    let mut tname: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut name: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut __k: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_register_bail: {
        me = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
        name = [113u8, 99u8, 111u8, 109u8, 44u8, 102u8, 97u8, 115u8, 116u8, 99u8, 118u8, 48u8, 0u8, 0u8, 0u8, 0u8];
        add_va_node_to_list((((1 as i32)) as u32), (((((&raw mut (gfa_cv))) as *mut cvp_dsp_apps)) as *mut core::ffi::c_void), (((1088u64)) as u32), ((b"cvp_dsp_apps-gfa_cv\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
        {
            __mutex_init((((&raw mut (*(me)).tx_lock)) as *mut mutex), ((b"&me->tx_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(me)).rx_lock)) as *mut mutex), ((b"&me->rx_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
        }
        (*(me)).state = (0 as u32);
        (*(me)).hyp_assigned = ((0 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= ((8 as i32)))) { break '__kf_loop_1; }
                init_completion((((((((&raw mut (*(me)).completions)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
            }
        }
        ((*(me)).pending_dsp2cpu_cmd).r#type = (3135109838 as u32);
        ((*(me)).pending_dsp2cpu_rsp).r#type = (3135109838 as u32);
        INIT_MSM_CVP_LIST((((&raw mut (*(me)).fastrpc_driver_list)) as *mut msm_cvp_list));
        {
            __mutex_init((((&raw mut (*(me)).driver_name_lock)) as *mut mutex), ((b"&me->driver_name_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                ((*((((&raw mut (*(me)).cvp_fastrpc_name)) as *mut driver_name)).wrapping_offset((i) as isize))).status = (((1 as i32)) as u32);
                snprintf((((&raw mut ((*((((&raw mut (*(me)).cvp_fastrpc_name)) as *mut driver_name)).wrapping_offset((i) as isize))).name)) as *mut u8), (16u64), (((((&raw mut (name))) as *mut u8)) as *const u8));
                { let __lp = ((((((&raw mut (name))) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        rc = cvp_register_rpmsg_driver((((&raw mut (cvp_dsp_rpmsg_client))) as *mut rpmsg_driver));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s : register_rpmsg_driver failed rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_device_init\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_register_bail;
        }
        snprintf((((&raw mut (tname))) as *mut u8), (16u64), ((b"cvp-dsp-thread\0".as_ptr()) as *const u8));
        mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
        if (((*(me)).state) == ((0 as u32))) {
            (*(me)).state = (((1 as i32)) as u32);
        }
        mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
        (*(me)).dsp_thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(cvp_dsp_thread), ((me) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (((&raw mut (tname))) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
        if (!(!((*(me)).dsp_thread).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s create %s fail\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_dsp_device_init\0".as_ptr()) as *const u8), (((&raw mut (tname))) as *mut u8)) };
                        }
                    }
                }
            }
            rc = ((10 as i32)).wrapping_neg();
            (*(me)).state = (0 as u32);
            break '__lbl_register_bail;
        }
        return (0 as i32);
    } // label: register_bail
    return rc;
    0 as i32
}

// source line 2309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_dsp_device_exit() {
    let mut me: *mut cvp_dsp_apps = (((&raw mut (gfa_cv))) as *mut cvp_dsp_apps);
    let mut i: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    (*(me)).state = (0 as u32);
    mutex_unlock((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    DEINIT_MSM_CVP_LIST((((&raw mut (*(me)).fastrpc_driver_list)) as *mut msm_cvp_list));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((8 as i32)))) { break '__kf_loop_1; }
            complete_all((((((((&raw mut (*(me)).completions)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
        }
    }
    mutex_destroy((((&raw mut (*(me)).tx_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(me)).rx_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(me)).driver_name_lock)) as *mut mutex));
    cvp_unregister_rpmsg_driver((((&raw mut (cvp_dsp_rpmsg_client))) as *mut rpmsg_driver));
}

