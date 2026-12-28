// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_ipa_fd_ioctl
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/rmnet_ipa_fd_ioctl.c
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
    pub static dev_num: u32 = (((1 as i32)) as u32);
    pub static mut ipa3_wan_ioctl_cdev: cdev = unsafe { core::mem::zeroed() };
    pub static mut ipa3_process_ioctl: u32 = (((1 as i32)) as u32);
    pub static mut class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut device: u32 = 0 as u32;
    pub static rmnet_ipa3_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(ipa3_wan_ioctl_open);
__init.read = (Option::<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>::None);
__init.unlocked_ioctl = Some(ipa3_wan_ioctl);
__init } };
}
use __globals::dev_num;
use __globals::ipa3_wan_ioctl_cdev;
use __globals::ipa3_process_ioctl;
use __globals::class;
use __globals::device;
use __globals::rmnet_ipa3_fops;

// source line 70
unsafe extern "C" fn ipa3_wan_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut retval: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut rmv_offload_req__msg_size: i32 = (0 as i32);
    let mut pyld_sz: u32 = 0 as u32;
    let mut param: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d device %s got ioctl events :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (79 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got ioctl events :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (79 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
            }
        }
    }
    rmv_offload_req__msg_size = (((524u64)) as i32);
    if (!((ipa3_process_ioctl) != 0)) {
        if ((((((cmd) as u64)) == ((3221776655 as u64)))) || (((((cmd) as u64)) == ((3221776656 as u64))))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Modem is in SSR\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (87 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Modem is in SSR\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (87 as i32));
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Still allow IOCTL for exceptions (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (89 as i32), cmd);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Still allow IOCTL for exceptions (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (89 as i32), cmd);
                    }
                }
            }
        } else {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d Modem is in SSR, ignoring ioctl (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (92 as i32), cmd) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Modem is in SSR, ignoring ioctl (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (92 as i32), cmd);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Modem is in SSR, ignoring ioctl (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (92 as i32), cmd);
                    }
                }
            }
            return ((((11 as i32)).wrapping_neg()) as i64);
        }
    }
    match ((cmd) as i128) {
        3221776649 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d device %s got WAN_IOC_ADD_FLT_RULE_EX :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (100 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOC_ADD_FLT_RULE_EX :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (100 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = (((42296u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (ipa3_qmi_filter_request_ex_send(((param) as *mut ipa_install_fltr_rule_req_ex_msg_v01))) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM->Q6 add filter rule failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (110 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM->Q6 add filter rule failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (110 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776658 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d device %s got WAN_IOC_ADD_OFFLOAD_CONNECTION :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (122 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOC_ADD_OFFLOAD_CONNECTION :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (122 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = (((14124u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (ipa3_qmi_add_offload_request_send(((param) as *mut ipa_add_offload_connection_req_msg_v01))) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM->Q6 add offload connection failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (133 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM->Q6 add offload connection failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (133 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((arg) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776659 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d device %s got WAN_IOC_RMV_OFFLOAD_CONNECTION :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (145 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOC_RMV_OFFLOAD_CONNECTION :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (145 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = ((rmv_offload_req__msg_size) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (ipa3_qmi_rmv_offload_request_send(((param) as *mut ipa_remove_offload_connection_req_msg_v01))) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM->Q6 add offload connection failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (156 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM->Q6 add offload connection failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (156 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((arg) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776652 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d device %s got WAN_IOC_UL_ADD_FLT_RULE :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (168 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOC_UL_ADD_FLT_RULE :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (168 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = (((12044u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (ipa3_qmi_ul_filter_request_send(((param) as *mut ipa_configure_ul_firewall_rules_req_msg_v01))) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM->Q6 add ul filter rule failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (180 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM->Q6 add ul filter rule failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (180 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((arg) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776641 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d device %s got WAN_IOC_ADD_FLT_RULE_INDEX :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (192 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOC_ADD_FLT_RULE_INDEX :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (192 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = (((1908u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (ipa3_qmi_filter_notify_send(((param) as *mut ipa_fltr_installed_notif_req_msg_v01))) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPACM->Q6 rule index fail\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (202 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPACM->Q6 rule index fail\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (202 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776642 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d device %s got WAN_IOC_VOTE_FOR_BW_MBPS :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (214 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOC_VOTE_FOR_BW_MBPS :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (214 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = (((4u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (ipa3_vote_for_bus_bw(((param) as *mut u32))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d Failed to vote for bus BW\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (223 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d Failed to vote for bus BW\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (223 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d Failed to vote for bus BW\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (223 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776643 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOCTL_POLL_TETHERING_STATS :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (234 as i32));
                    }
                }
            }
            pyld_sz = (((16u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_poll_tethering_stats(((param) as *mut wan_ioctl_poll_tethering_stats))) != 0 {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOCTL_POLL_TETHERING_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (244 as i32)) };
}
 };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOCTL_POLL_TETHERING_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (244 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOCTL_POLL_TETHERING_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (244 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776644 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOCTL_SET_DATA_QUOTA :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (256 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = (((32u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            rc = rmnet_ipa3_set_data_quota(((param) as *mut wan_ioctl_set_data_quota));
            if ((rc) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_SET_DATA_QUOTA failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (267 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_SET_DATA_QUOTA failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (267 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_SET_DATA_QUOTA failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (267 as i32));
                        }
                    }
                }
                if ((rc) == (((19 as i32)).wrapping_neg())) {
                    retval = ((19 as i32)).wrapping_neg();
                } else {
                    retval = ((14 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            }
            if (copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3223873813 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOC_SET_DATA_QUOTA_WARNING :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (283 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = (((40u64)) as u32);
            if ((pyld_sz) > (((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32))))) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d SET_DATA_QUOTA_WARNING failed, invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (286 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d SET_DATA_QUOTA_WARNING failed, invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (286 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d SET_DATA_QUOTA_WARNING failed, invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (286 as i32));
                        }
                    }
                }
                retval = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            param = ((memdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            rc = rmnet_ipa3_set_data_quota_warning(((param) as *mut wan_ioctl_set_data_quota_warning));
            if ((rc) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d SET_DATA_QUOTA_WARNING failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (298 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d SET_DATA_QUOTA_WARNING failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (298 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d SET_DATA_QUOTA_WARNING failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (298 as i32));
                        }
                    }
                }
                if ((rc) == (((19 as i32)).wrapping_neg())) {
                    retval = ((19 as i32)).wrapping_neg();
                } else {
                    retval = ((14 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            }
            if (copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776645 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_SET_TETHER_CLIENT_PIPE :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (313 as i32));
                    }
                }
            }
            pyld_sz = (((176u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_set_tether_client_pipe(((param) as *mut wan_ioctl_set_tether_client_pipe))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_SET_TETHER_CLIENT_PIPE failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (323 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_SET_TETHER_CLIENT_PIPE failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (323 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_SET_TETHER_CLIENT_PIPE failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (323 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776646 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_QUERY_TETHER_STATS :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (330 as i32));
                    }
                }
            }
            pyld_sz = (((104u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_query_tethering_stats(((param) as *mut wan_ioctl_query_tether_stats), ((0 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (341 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (341 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (341 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776650 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_QUERY_TETHER_STATS_ALL :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (353 as i32));
                    }
                }
            }
            pyld_sz = (((40u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_query_tethering_stats_all(((param) as *mut wan_ioctl_query_tether_stats_all))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (364 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (364 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_QUERY_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (364 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((arg) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776647 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOC_RESET_TETHER_STATS :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (377 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = (((17u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_reset_tethering_stats(((param) as *mut wan_ioctl_reset_tether_stats))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_RESET_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (388 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_RESET_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (388 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_RESET_TETHER_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (388 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776651 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d device %s got WAN_IOC_NOTIFY_WAN_STATE :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (396 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8));
                    }
                }
            }
            pyld_sz = (((17u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (ipa3_wwan_set_modem_state(((param) as *mut wan_ioctl_notify_wan_state))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_NOTIFY_WAN_STATE failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (407 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_NOTIFY_WAN_STATE failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (407 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_NOTIFY_WAN_STATE failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (407 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (ipa_mpm_notify_wan_state(((param) as *mut wan_ioctl_notify_wan_state))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_NOTIFY_WAN_STATE failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (414 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_NOTIFY_WAN_STATE failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (414 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_NOTIFY_WAN_STATE failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (414 as i32));
                        }
                    }
                }
                retval = ((1 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        3221776653 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_ENABLE_PER_CLIENT_STATS :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (419 as i32));
                    }
                }
            }
            pyld_sz = (((1u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_enable_per_client_stats(((param) as *mut bool))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_ENABLE_PER_CLIENT_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (429 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_ENABLE_PER_CLIENT_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (429 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_ENABLE_PER_CLIENT_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (429 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776654 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_QUERY_PER_CLIENT_STATS :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (435 as i32));
                    }
                }
            }
            pyld_sz = (((648u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
                retval = rmnet_ipa3_query_per_client_stats_v2(((param) as *mut wan_ioctl_query_per_client_stats));
            } else {
                retval = rmnet_ipa3_query_per_client_stats(((param) as *mut wan_ioctl_query_per_client_stats));
            }
            if (retval) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_QUERY_PER_CLIENT_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (450 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_QUERY_PER_CLIENT_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (450 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_QUERY_PER_CLIENT_STATS failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (450 as i32));
                        }
                    }
                }
                break '__kf_sw_1;
            }
            if (copy_to_user(((arg) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776655 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_SET_LAN_CLIENT_INFO :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (461 as i32));
                    }
                }
            }
            pyld_sz = (((24u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_set_lan_client_info(((param) as *mut wan_ioctl_lan_client_info))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_SET_LAN_CLIENT_INFO failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (471 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_SET_LAN_CLIENT_INFO failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (471 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_SET_LAN_CLIENT_INFO failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (471 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776656 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_CLEAR_LAN_CLIENT_INFO :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (478 as i32));
                    }
                }
            }
            pyld_sz = (((24u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_clear_lan_client_info(((param) as *mut wan_ioctl_lan_client_info))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_CLEAR_LAN_CLIENT_INFO failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (488 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_CLEAR_LAN_CLIENT_INFO failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (488 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_CLEAR_LAN_CLIENT_INFO failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (488 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776657 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_SEND_LAN_CLIENT_MSG :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (496 as i32));
                    }
                }
            }
            pyld_sz = (((44u64)) as u32);
            param = ((vmemdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_send_lan_client_msg(((param) as *mut wan_ioctl_send_lan_client_msg))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d IOC_SEND_LAN_CLIENT_MSG failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (507 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IOC_SEND_LAN_CLIENT_MSG failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (507 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IOC_SEND_LAN_CLIENT_MSG failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (507 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221317910 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_NOTIFY_NAT_MOVE_RES :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (513 as i32));
                    }
                }
            }
            if (rmnet_ipa3_notify_nat_move_res((arg) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_NOTIFY_NAT_MOVE_RES failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (515 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_NOTIFY_NAT_MOVE_RES failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (515 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_NOTIFY_NAT_MOVE_RES failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (515 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        3221776660 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d got WAN_IOC_GET_WAN_MTU :>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (522 as i32));
                    }
                }
            }
            pyld_sz = (((40u64)) as u32);
            param = ((memdup_user(((arg) as *const core::ffi::c_void), ((pyld_sz) as u64))) as *mut u8);
            if __kforge_is_err(((param) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err(((param) as *const core::ffi::c_void))) as i32);
                break '__kf_sw_1;
            }
            if (rmnet_ipa3_get_wan_mtu(((param) as *mut ipa_mtu_info))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa-wan %s:%d WAN_IOC_GET_WAN_MTU failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (532 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d WAN_IOC_GET_WAN_MTU failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (532 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d WAN_IOC_GET_WAN_MTU failed\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl\0".as_ptr()) as *const u8), (532 as i32));
                        }
                    }
                }
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (copy_to_user(((arg) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), ((pyld_sz) as u64))) != 0 {
                retval = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            retval = ((25 as i32)).wrapping_neg();
        },
    }
    if (!(__kforge_is_err(((param) as *const core::ffi::c_void)))) {
        kvfree(((param) as *const core::ffi::c_void));
    }
    return ((retval) as i64);
}

// source line 589
unsafe extern "C" fn ipa3_wan_ioctl_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d \n IPA A7 ipa3_wan_ioctl open OK :>>>> \0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_open\0".as_ptr()) as *const u8), (591 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d \n IPA A7 ipa3_wan_ioctl open OK :>>>> \0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_open\0".as_ptr()) as *const u8), (591 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wan_ioctl_init() -> i32 {
    let mut wan_ioctl_major: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    '__lbl_dev_alloc_err: {
        '__lbl_class_err: {
            '__lbl_device_err: {
                '__lbl_cdev_add_err: {
                    wan_ioctl_major = (0 as u32);
                    device = ((wan_ioctl_major) << (((20 as i32)) as u32));
                    ret = alloc_chrdev_region((((&raw mut (device))) as *mut u32), (0 as u32), dev_num, ((b"wwan_ioctl\0".as_ptr()) as *const u8));
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa-wan %s:%d :device_alloc err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (615 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d :device_alloc err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (615 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d :device_alloc err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (615 as i32));
                                }
                            }
                        }
                        break '__lbl_dev_alloc_err;
                    }
                    wan_ioctl_major = ((device) >> (((20 as i32)) as u32));
                    class = class_create(((b"wwan_ioctl\0".as_ptr()) as *const u8));
                    if __kforge_is_err(((class) as *const core::ffi::c_void)) {
                        {
                            { {
}
_printk(((b"\x013ipa-wan %s:%d :class_create err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (623 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d :class_create err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (623 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d :class_create err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (623 as i32));
                                }
                            }
                        }
                        break '__lbl_class_err;
                    }
                    dev = device_create(((class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"wwan_ioctl\0".as_ptr()) as *const u8));
                    if __kforge_is_err(((dev) as *const core::ffi::c_void)) {
                        {
                            { {
}
_printk(((b"\x013ipa-wan %s:%d :device_create err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (630 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d :device_create err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (630 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d :device_create err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (630 as i32));
                                }
                            }
                        }
                        break '__lbl_device_err;
                    }
                    cdev_init((((&raw mut (ipa3_wan_ioctl_cdev))) as *mut cdev), (((&raw const (rmnet_ipa3_fops))) as *const file_operations));
                    ret = cdev_add((((&raw mut (ipa3_wan_ioctl_cdev))) as *mut cdev), device, dev_num);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa-wan %s:%d :cdev_add err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (637 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d :cdev_add err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (637 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d :cdev_add err.\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (637 as i32));
                                }
                            }
                        }
                        break '__lbl_cdev_add_err;
                    }
                    ipa3_process_ioctl = (((1 as i32)) as u32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d IPA %s major(%d) initial ok :>>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (644 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8), wan_ioctl_major);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d IPA %s major(%d) initial ok :>>>>\n\0".as_ptr()) as *const u8), ((b"ipa3_wan_ioctl_init\0".as_ptr()) as *const u8), (644 as i32), ((b"wwan_ioctl\0".as_ptr()) as *mut u8), wan_ioctl_major);
                            }
                        }
                    }
                    return (0 as i32);
                } // label: cdev_add_err
                device_destroy(((class) as *const class), device);
            } // label: device_err
            class_destroy(((class) as *const class));
        } // label: class_err
        unregister_chrdev_region(device, dev_num);
    } // label: dev_alloc_err
    return ((19 as i32)).wrapping_neg();
    0 as i32
}

// source line 657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wan_ioctl_stop_qmi_messages() {
    ipa3_process_ioctl = (0 as u32);
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wan_ioctl_enable_qmi_messages() {
    ipa3_process_ioctl = (((1 as i32)) as u32);
}

// source line 667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wan_ioctl_deinit() {
    cdev_del((((&raw mut (ipa3_wan_ioctl_cdev))) as *mut cdev));
    device_destroy(((class) as *const class), device);
    class_destroy(((class) as *const class));
    unregister_chrdev_region(device, dev_num);
}

