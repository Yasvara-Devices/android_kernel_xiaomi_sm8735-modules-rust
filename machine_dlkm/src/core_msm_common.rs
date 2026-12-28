// ===========================================================================
// LAYER 1: Module Core Logic — msm_common
// Source: qcom/opensource/audio-kernel/asoc/msm_common.c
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
    #[unsafe(no_mangle)]
    pub static mut snd_card_pdata: *mut snd_card_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_card_pdata);
    #[unsafe(no_mangle)]
    pub static mut vote_against_sleep_lock: mutex = unsafe { core::mem::zeroed() };
    pub static mut device_state_attr: attribute = unsafe { { let mut __init: attribute = core::mem::zeroed();
__init.name = ((b"state\0".as_ptr()) as *const u8);
__init.mode = (((432 as i32)) as u16);
__init } };
    pub static mut card_state_attr: attribute = unsafe { { let mut __init: attribute = core::mem::zeroed();
__init.name = ((b"card_state\0".as_ptr()) as *const u8);
__init.mode = (((432 as i32)) as u16);
__init } };
    pub static dummy_dma_hardware: snd_pcm_hardware = unsafe { { let mut __init: snd_pcm_hardware = core::mem::zeroed();
__init.info = (((65792 as i32)) as u32);
__init.buffer_bytes_max = (((131072 as i32)) as u64);
__init.period_bytes_min = (4096 as u64);
__init.period_bytes_max = (8192 as u64);
__init.periods_min = (((2 as i32)) as u32);
__init.periods_max = (((128 as i32)) as u32);
__init } };
    pub static mut qos_vote_status: i32 = 0 as i32;
    pub static mut lpi_pcm_logging_enable: bool = false;
    pub static mut vote_against_sleep_enable: bool = false;
    pub static mut vote_against_sleep_cnt: u32 = 0 as u32;
    pub static mut latency_pm_qos_req: dev_pm_qos_request = unsafe { core::mem::zeroed() };
    pub static mut qos_client_active_cnt: u32 = 0 as u32;
    pub static mut cluster_first_cpu: [i32; 4] = unsafe { { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = ((1 as i32)).wrapping_neg();
__init } };
    pub static mut msm_audio_req: *mut dev_pm_qos_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_pm_qos_request);
    pub static mut kregister_pm_qos_latency_controls: bool = ((0 as i32)) != 0;
    pub static aud_dev_sysfs_ops: sysfs_ops = unsafe { { let mut __init: sysfs_ops = core::mem::zeroed();
__init.store = Some(aud_dev_sysfs_store);
__init } };
    pub static mut aud_dev_ktype: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (aud_dev_sysfs_ops))) as *const sysfs_ops);
__init } };
    pub static snd_card_sysfs_ops: sysfs_ops = unsafe { { let mut __init: sysfs_ops = core::mem::zeroed();
__init.show = Some(snd_card_sysfs_show);
__init.store = Some(snd_card_sysfs_store);
__init } };
    pub static mut snd_card_ktype: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (snd_card_sysfs_ops))) as *const sysfs_ops);
__init } };
    pub static mut qos_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"Disable\0".as_ptr()) as *const u8);
__init[1] = ((b"Enable\0".as_ptr()) as *const u8);
__init } };
    pub static mut against_sleep_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"Disable\0".as_ptr()) as *const u8);
__init[1] = ((b"Enable\0".as_ptr()) as *const u8);
__init } };
    pub static qos_vote: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (qos_text))) as *const *const u8);
__init } };
    pub static sleep_against: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (against_sleep_text))) as *const *const u8);
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static card_mixer_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 3]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 3]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"PM_QOS Vote\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(msm_qos_ctl_get);
(*__p)[0].put = Some(msm_qos_ctl_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (qos_vote))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"LPI PCM Logging Enable\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(msm_lpi_logging_enable_get);
(*__p)[1].put = Some(msm_lpi_logging_enable_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"VOTE Against Sleep\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_enum_double);
(*__p)[2].get = Some(msm_vote_against_sleep_ctl_get);
(*__p)[2].put = Some(msm_vote_against_sleep_ctl_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (sleep_against))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
}
pub use __globals::snd_card_pdata;
pub use __globals::vote_against_sleep_lock;
use __globals::device_state_attr;
use __globals::card_state_attr;
use __globals::dummy_dma_hardware;
use __globals::qos_vote_status;
use __globals::lpi_pcm_logging_enable;
use __globals::vote_against_sleep_enable;
use __globals::vote_against_sleep_cnt;
use __globals::latency_pm_qos_req;
use __globals::qos_client_active_cnt;
use __globals::cluster_first_cpu;
use __globals::msm_audio_req;
use __globals::kregister_pm_qos_latency_controls;
use __globals::aud_dev_sysfs_ops;
use __globals::aud_dev_ktype;
use __globals::snd_card_sysfs_ops;
use __globals::snd_card_ktype;
use __globals::qos_text;
use __globals::against_sleep_text;
use __globals::qos_vote;
use __globals::sleep_against;
use __globals::__kforge_cl_0;
use __globals::card_mixer_controls;

// source line 110
unsafe extern "C" fn aud_dev_sysfs_store(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i64 = 0 as i64;
    let mut pdata: *mut msm_common_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_common_pdata);
    let mut pcm_id: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    '__lbl_done: {
        ret = ((((22 as i32)).wrapping_neg()) as i64);
        pdata = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_common_pdata) };
        state = (0 as u32);
        if ((count) > ((((10 as i32)) as u64))) {
            { {
}
_printk(((b"\x013%s: invalid string written\0".as_ptr()) as *const u8), ((b"aud_dev_sysfs_store\0".as_ptr()) as *const u8)) };
            break '__lbl_done;
        }
        sscanf(buf, ((b"%d %d\0".as_ptr()) as *const u8), (((&raw mut (pcm_id))) as *mut u32), (((&raw mut (state))) as *mut u32));
        if ((((pcm_id) >= ((*(pdata)).num_aud_devs))) || (((pcm_id) < ((0 as u32))))) {
            { {
}
_printk(((b"\x013%s: invalid pcm id %d \n\0".as_ptr()) as *const u8), ((b"aud_dev_sysfs_store\0".as_ptr()) as *const u8), pcm_id) };
            break '__lbl_done;
        }
        if ((((state) > ((((1 as i32)) as u32)))) || (((state) < ((0 as u32))))) {
            { {
}
_printk(((b"\x013%s: invalid state %d \n\0".as_ptr()) as *const u8), ((b"aud_dev_sysfs_store\0".as_ptr()) as *const u8), state) };
            break '__lbl_done;
        }
        (0 as i32);
        (*((*(pdata)).aud_dev_state).wrapping_offset((pcm_id) as isize)) = ((state) as u8);
        ret = ((count) as i64);
    } // label: done
    return ret;
    0 as i64
}

// source line 151
unsafe extern "C" fn aud_dev_sysfs_init(mut pdata: *mut msm_common_pdata) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dir: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    '__lbl_done: {
        '__lbl_fail_create_file: {
            ret = (0 as i32);
            dir = [97u8, 117u8, 100u8, 95u8, 100u8, 101u8, 118u8, 0u8, 0u8, 0u8];
            ret = kobject_init_and_add((((&raw mut (*(pdata)).aud_dev_kobj)) as *mut kobject), (((((&raw mut (aud_dev_ktype))) as *mut kobj_type)) as *const kobj_type), kernel_kobj, (((((&raw mut (dir))) as *mut u8)) as *const u8));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: Failed to add kobject %s, err = %d\n\0".as_ptr()) as *const u8), ((b"aud_dev_sysfs_init\0".as_ptr()) as *const u8), (((&raw mut (dir))) as *mut u8), ret) };
                break '__lbl_done;
            }
            ret = sysfs_create_file((((&raw mut (*(pdata)).aud_dev_kobj)) as *mut kobject), (((((&raw mut (device_state_attr))) as *mut attribute)) as *const attribute));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: Failed to add wdsp_boot sysfs entry to %s\n\0".as_ptr()) as *const u8), ((b"aud_dev_sysfs_init\0".as_ptr()) as *const u8), (((&raw mut (dir))) as *mut u8)) };
                break '__lbl_fail_create_file;
            }
            return ret;
        } // label: fail_create_file
        kobject_put((((&raw mut (*(pdata)).aud_dev_kobj)) as *mut kobject));
    } // label: done
    return ret;
    0 as i32
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snd_card_notify_user(mut card_status: u32) -> i32 {
    (*(snd_card_pdata)).card_status = ((card_status) as i32);
    sysfs_notify((((&raw mut (*(snd_card_pdata)).snd_card_kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"card_state\0".as_ptr()) as *const u8));
    if ((card_status) == ((0 as u32))) {
        mutex_lock((((&raw mut (vote_against_sleep_lock))) as *mut mutex));
        vote_against_sleep_cnt = (0 as u32);
        (0 as i32);
        mutex_unlock((((&raw mut (vote_against_sleep_lock))) as *mut mutex));
    }
    return (0 as i32);
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snd_card_set_card_status(mut card_status: u32) -> i32 {
    (*(snd_card_pdata)).card_status = ((card_status) as i32);
    return (0 as i32);
}

// source line 199
unsafe extern "C" fn snd_card_sysfs_show(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (((32 as i32)) as u64), ((b"%d\0".as_ptr()) as *const u8), (*(snd_card_pdata)).card_status)) as i64);
}

// source line 205
unsafe extern "C" fn snd_card_sysfs_store(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *const u8, mut count: u64) -> i64 {
    sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (*(snd_card_pdata)).card_status)) as *mut i32));
    sysfs_notify((((&raw mut (*(snd_card_pdata)).snd_card_kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"card_state\0".as_ptr()) as *const u8));
    return (0 as i64);
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snd_card_sysfs_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dir: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_done: {
        '__lbl_fail_create_file: {
            ret = (0 as i32);
            dir = [115u8, 110u8, 100u8, 95u8, 99u8, 97u8, 114u8, 100u8, 0u8, 0u8];
            snd_card_pdata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (72u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (72u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut snd_card_pdata);
            ret = kobject_init_and_add((((&raw mut (*(snd_card_pdata)).snd_card_kobj)) as *mut kobject), (((((&raw mut (snd_card_ktype))) as *mut kobj_type)) as *const kobj_type), kernel_kobj, (((((&raw mut (dir))) as *mut u8)) as *const u8));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: Failed to add kobject %s, err = %d\n\0".as_ptr()) as *const u8), ((b"snd_card_sysfs_init\0".as_ptr()) as *const u8), (((&raw mut (dir))) as *mut u8), ret) };
                break '__lbl_done;
            }
            ret = sysfs_create_file((((&raw mut (*(snd_card_pdata)).snd_card_kobj)) as *mut kobject), (((((&raw mut (card_state_attr))) as *mut attribute)) as *const attribute));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: Failed to add snd_card sysfs entry to %s\n\0".as_ptr()) as *const u8), ((b"snd_card_sysfs_init\0".as_ptr()) as *const u8), (((&raw mut (dir))) as *mut u8)) };
                break '__lbl_fail_create_file;
            }
            return ret;
        } // label: fail_create_file
        kobject_put((((&raw mut (*(snd_card_pdata)).snd_card_kobj)) as *mut kobject));
    } // label: done
    return ret;
    0 as i32
}

// source line 251
unsafe extern "C" fn get_mi2s_tdm_auxpcm_intf_index(mut stream_name: *const u8) -> i32 {
    if (((((!(!(strnstr(stream_name, ((b"TDM\0".as_ptr()) as *const u8), strlen(stream_name))).is_null()))) && ((!(!(strnstr(stream_name, ((b"MI2S\0".as_ptr()) as *const u8), strlen(stream_name))).is_null()))))) && ((!(!(strnstr(stream_name, ((b"AUXPCM\0".as_ptr()) as *const u8), strlen(stream_name))).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if !(strnstr(stream_name, ((b"LPAIF_RXTX\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
        return (3 as i32);
    } else {
        if !(strnstr(stream_name, ((b"LPAIF_WSA\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
            return (5 as i32);
        } else {
            if !(strnstr(stream_name, ((b"LPAIF_VA\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                return (4 as i32);
            } else {
                if !(strnstr(stream_name, ((b"LPAIF_AUD\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                    if !(strnstr(stream_name, ((b"PRIMARY\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                        return (6 as i32);
                    } else {
                        if !(strnstr(stream_name, ((b"SECONDARY\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                            return (2 as i32);
                        }
                    }
                } else {
                    if !(strnstr(stream_name, ((b"LPAIF\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                        if !(strnstr(stream_name, ((b"PRIMARY\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                            return (0 as i32);
                        } else {
                            if !(strnstr(stream_name, ((b"SECONDARY\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                                return (1 as i32);
                            }
                        }
                    }
                }
            }
        }
    }
    (0 as i32);
    return ((22 as i32)).wrapping_neg();
}

// source line 281
unsafe extern "C" fn is_fractional_sample_rate(mut sample_rate: u32) -> bool {
    match ((sample_rate) as i128) {
        44100 | 88200 | 176400 | 352800 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 295
unsafe extern "C" fn get_mi2s_clk_id(mut index: i32) -> i32 {
    let mut clk_id: i32 = ((22 as i32)).wrapping_neg();
    match ((index) as i128) {
        0 => '__kf_sw_1: {
            clk_id = (256 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            clk_id = (258 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            clk_id = (260 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            clk_id = (262 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            clk_id = (264 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            clk_id = (267 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            clk_id = (269 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: Invalid interface index: %d\n\0".as_ptr()) as *const u8), ((b"get_mi2s_clk_id\0".as_ptr()) as *const u8), index) };
        },
    }
    (0 as i32);
    return clk_id;
}

// source line 328
unsafe extern "C" fn get_tdm_clk_id(mut index: i32) -> i32 {
    let mut clk_id: i32 = ((22 as i32)).wrapping_neg();
    match ((index) as i128) {
        0 => '__kf_sw_1: {
            clk_id = (512 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            clk_id = (514 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            clk_id = (516 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            clk_id = (518 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            clk_id = (520 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            clk_id = (523 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            clk_id = (525 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: Invalid interface index: %d\n\0".as_ptr()) as *const u8), ((b"get_tdm_clk_id\0".as_ptr()) as *const u8), index) };
        },
    }
    (0 as i32);
    return clk_id;
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi2s_tdm_hw_vote_req(mut pdata: *mut msm_common_pdata, mut enable: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!(!(pdata).is_null()))) || ((((*(pdata)).lpass_audio_hw_vote) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
        { {
}
_printk(((b"\x013%s: pdata or lpass audio hw vote node NULL\0".as_ptr()) as *const u8), ((b"mi2s_tdm_hw_vote_req\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (enable) != 0 {
        if ((atomic_read((((((&raw mut (*(pdata)).lpass_audio_hw_vote_ref_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
            ret = digital_cdc_rsc_mgr_hw_vote_enable((*(pdata)).lpass_audio_hw_vote, (core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s lpass audio hw vote enable failed %d\n\0".as_ptr()) as *const u8), ((b"mi2s_tdm_hw_vote_req\0".as_ptr()) as *const u8), ret) };
                return ret;
            }
        }
        atomic_inc((((&raw mut (*(pdata)).lpass_audio_hw_vote_ref_cnt)) as *mut atomic_t));
    } else {
        atomic_dec((((&raw mut (*(pdata)).lpass_audio_hw_vote_ref_cnt)) as *mut atomic_t));
        if ((atomic_read((((((&raw mut (*(pdata)).lpass_audio_hw_vote_ref_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
            digital_cdc_rsc_mgr_hw_vote_disable((*(pdata)).lpass_audio_hw_vote, (core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
        } else {
            if ((atomic_read((((((&raw mut (*(pdata)).lpass_audio_hw_vote_ref_cnt)) as *mut atomic_t)) as *const atomic_t))) < ((0 as i32))) {
                atomic_set((((&raw mut (*(pdata)).lpass_audio_hw_vote_ref_cnt)) as *mut atomic_t), (0 as i32));
            }
        }
    }
    return ret;
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_common_snd_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut slot_width: i32 = 0 as i32;
    let mut slots: i32 = 0 as i32;
    let mut sample_width: i32 = 0 as i32;
    let mut rate: u32 = 0 as u32;
    let mut rtd: *mut snd_soc_pcm_runtime = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_pcm_runtime);
    let mut stream_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    let mut pdata: *mut msm_common_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_common_pdata);
    let mut index: i32 = 0 as i32;
    let mut intf_clk_cfg: clk_cfg = core::mem::zeroed::<clk_cfg>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                slot_width = (32 as i32);
                rtd = (((*(substream)).private_data) as *mut snd_soc_pcm_runtime);
                stream_name = (*((*(rtd)).dai_link)).stream_name;
                card = (*(rtd)).card;
                pdata = msm_common_get_pdata(card);
                index = get_mi2s_tdm_auxpcm_intf_index(stream_name);
                {  };
                if (!(!(pdata).is_null())) {
                    { {
}
_dev_err((((*((*(rtd)).card)).dev) as *const device), ((b"%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_hw_params\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(((index) >= ((0 as i32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                mutex_lock((((((((&raw mut (*(pdata)).lock)) as *mut mutex)).wrapping_offset((index) as isize))) as *mut mutex));
                if ((atomic_read((((((((((&raw mut (*(pdata)).lpass_intf_clk_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
                    if !(strnstr(stream_name, ((b"TDM\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                        slots = (((*(pdata)).tdm_max_slots) as i32);
                        rate = params_rate(((params) as *const snd_pcm_hw_params));
                        ret = get_tdm_clk_id(index);
                        if ((ret) < ((0 as i32))) {
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        (intf_clk_cfg).clk_id = ((ret) as u32);
                        (intf_clk_cfg).clk_freq_in_hz = ((((rate).wrapping_mul(((slot_width) as u32)))).wrapping_mul(((slots) as u32)));
                        (intf_clk_cfg).clk_attri = (*((((&raw mut (*(pdata)).tdm_clk_attribute)) as *mut u32)).wrapping_offset((index) as isize));
                        (intf_clk_cfg).clk_root = (0 as u32);
                        if ((((*((((&raw mut (*(pdata)).is_audio_hw_vote_required)) as *mut u32)).wrapping_offset((index) as isize))) != 0) && ((((((is_fractional_sample_rate(rate)) as i32)) != 0) || (((index) == ((4 as i32))))))) {
                            ret = mi2s_tdm_hw_vote_req(pdata, (1 as i32));
                            if ((ret) < ((0 as i32))) {
                                { {
}
_printk(((b"\x013%s lpass audio hw vote enable failed %d\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_hw_params\0".as_ptr()) as *const u8), ret) };
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                        }
                        (0 as i32);
                        ret = audio_prm_set_lpass_clk_cfg((((&raw mut (intf_clk_cfg))) as *mut clk_cfg), (((1 as i32)) as u8));
                        if ((ret) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s: prm lpass tdm clk cfg set failed ret %d\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_hw_params\0".as_ptr()) as *const u8), ret) };
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    } else {
                        if !(strnstr(stream_name, ((b"MI2S\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                            ret = get_mi2s_clk_id(index);
                            if ((ret) < ((0 as i32))) {
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            (intf_clk_cfg).clk_id = ((ret) as u32);
                            rate = params_rate(((params) as *const snd_pcm_hw_params));
                            match ((params_format(((params) as *const snd_pcm_hw_params))) as i128) {
                                6 | 32 | 10 => '__kf_sw_1: {
                                    sample_width = (32 as i32);
                                    break '__kf_sw_1;
                                },
                                _ => '__kf_sw_1: {
                                    sample_width = (16 as i32);
                                    (0 as i32);
                                },
                            }
                            (intf_clk_cfg).clk_freq_in_hz = ((((rate).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul(((sample_width) as u32)));
                            (intf_clk_cfg).clk_attri = (*((((&raw mut (*(pdata)).mi2s_clk_attribute)) as *mut u32)).wrapping_offset((index) as isize));
                            (intf_clk_cfg).clk_root = (0 as u32);
                            if ((((*((((&raw mut (*(pdata)).is_audio_hw_vote_required)) as *mut u32)).wrapping_offset((index) as isize))) != 0) && ((((((is_fractional_sample_rate(rate)) as i32)) != 0) || (((index) == ((4 as i32))))))) {
                                ret = mi2s_tdm_hw_vote_req(pdata, (1 as i32));
                                if ((ret) < ((0 as i32))) {
                                    { {
}
_printk(((b"\x013%s lpass audio hw vote enable failed %d\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_hw_params\0".as_ptr()) as *const u8), ret) };
                                    __kforge_lbl = 1; continue '__kforge_sm;
                                }
                            }
                            (0 as i32);
                            ret = audio_prm_set_lpass_clk_cfg((((&raw mut (intf_clk_cfg))) as *mut clk_cfg), (((1 as i32)) as u8));
                            if ((ret) < ((0 as i32))) {
                                { {
}
_printk(((b"\x013%s: prm lpass mi2s clk cfg set failed ret %d\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_hw_params\0".as_ptr()) as *const u8), ret) };
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                        } else {
                            { {
}
_printk(((b"\x013%s: unsupported stream name: %s\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_hw_params\0".as_ptr()) as *const u8), stream_name) };
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                }
                atomic_inc((((((((&raw mut (*(pdata)).lpass_intf_clk_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: done
            1 => {
                mutex_unlock((((((((&raw mut (*(pdata)).lock)) as *mut mutex)).wrapping_offset((index) as isize))) as *mut mutex));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_common_snd_startup(mut substream: *mut snd_pcm_substream) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rtd: *mut snd_soc_pcm_runtime = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_pcm_runtime);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    let mut pdata: *mut msm_common_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_common_pdata);
    let mut stream_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut index: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                rtd = (((*(substream)).private_data) as *mut snd_soc_pcm_runtime);
                card = (*(rtd)).card;
                pdata = msm_common_get_pdata(card);
                stream_name = (*((*(rtd)).dai_link)).stream_name;
                index = get_mi2s_tdm_auxpcm_intf_index(stream_name);
                {  };
                if (!(!(pdata).is_null())) {
                    { {
}
_dev_err((((*((*(rtd)).card)).dev) as *const device), ((b"%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_startup\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!((snd_soc_dai_link::__bf_get_no_pcm((((*(rtd)).dai_link) as *const snd_soc_dai_link))) != 0)) {
                    snd_soc_set_runtime_hwparams(substream, (((&raw const (dummy_dma_hardware))) as *const snd_pcm_hardware));
                }
                if (!(((index) >= ((0 as i32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                mutex_lock((((((((&raw mut (*(pdata)).lock)) as *mut mutex)).wrapping_offset((index) as isize))) as *mut mutex));
                if !((*((((&raw mut (*(pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset((index) as isize))).is_null() {
                    if ((atomic_read((((((((((&raw mut (*(pdata)).mi2s_gpio_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
                        ret = msm_cdc_pinctrl_select_active_state((*((((&raw mut (*(pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset((index) as isize)));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013%s:pinctrl set actve fail with %d\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_startup\0".as_ptr()) as *const u8), ret) };
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                    atomic_inc((((((((&raw mut (*(pdata)).mi2s_gpio_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t));
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: done
            1 => {
                mutex_unlock((((((((&raw mut (*(pdata)).lock)) as *mut mutex)).wrapping_offset((index) as isize))) as *mut mutex));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_common_snd_shutdown(mut substream: *mut snd_pcm_substream) {
    let mut ret: i32 = 0 as i32;
    let mut rtd: *mut snd_soc_pcm_runtime = (((*(substream)).private_data) as *mut snd_soc_pcm_runtime);
    let mut card: *mut snd_soc_card = (*(rtd)).card;
    let mut pdata: *mut msm_common_pdata = msm_common_get_pdata(card);
    let mut runtime: *mut snd_pcm_runtime = (*(substream)).runtime;
    let mut stream_name: *const u8 = (*((*(rtd)).dai_link)).stream_name;
    let mut index: i32 = get_mi2s_tdm_auxpcm_intf_index(stream_name);
    let mut intf_clk_cfg: clk_cfg = core::mem::zeroed::<clk_cfg>();
    let mut rate: u32 = (*(runtime)).rate;
    memset((((((&raw mut (intf_clk_cfg))) as *mut clk_cfg)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (0 as i32);
    if (!(!(pdata).is_null())) {
        { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_shutdown\0".as_ptr()) as *const u8));
 };
        return;
    }
    if ((index) >= ((0 as i32))) {
        mutex_lock((((((((&raw mut (*(pdata)).lock)) as *mut mutex)).wrapping_offset((index) as isize))) as *mut mutex));
        atomic_dec((((((((&raw mut (*(pdata)).lpass_intf_clk_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t));
        if ((atomic_read((((((((((&raw mut (*(pdata)).lpass_intf_clk_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
            if !(strnstr(stream_name, ((b"TDM\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                ret = get_tdm_clk_id(index);
                if ((ret) > ((0 as i32))) {
                    (intf_clk_cfg).clk_id = ((ret) as u32);
                    ret = audio_prm_set_lpass_clk_cfg((((&raw mut (intf_clk_cfg))) as *mut clk_cfg), (0 as u8));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: prm tdm clk cfg set failed ret %d\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_shutdown\0".as_ptr()) as *const u8), ret) };
                    }
                }
            } else {
                if !(strnstr(stream_name, ((b"MI2S\0".as_ptr()) as *const u8), strlen(stream_name))).is_null() {
                    ret = get_mi2s_clk_id(index);
                    if ((ret) > ((0 as i32))) {
                        (intf_clk_cfg).clk_id = ((ret) as u32);
                        ret = audio_prm_set_lpass_clk_cfg((((&raw mut (intf_clk_cfg))) as *mut clk_cfg), (0 as u8));
                        if ((ret) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s: prm mi2s clk cfg disable failed ret %d\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_shutdown\0".as_ptr()) as *const u8), ret) };
                        }
                    }
                } else {
                    { {
}
_printk(((b"\x013%s: unsupported stream name: %s\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_shutdown\0".as_ptr()) as *const u8), stream_name) };
                }
            }
            if ((((*((((&raw mut (*(pdata)).is_audio_hw_vote_required)) as *mut u32)).wrapping_offset((index) as isize))) != 0) && ((((((is_fractional_sample_rate(rate)) as i32)) != 0) || (((index) == ((4 as i32))))))) {
                ret = mi2s_tdm_hw_vote_req(pdata, (0 as i32));
            }
        } else {
            if ((atomic_read((((((((((&raw mut (*(pdata)).lpass_intf_clk_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t)) as *const atomic_t))) < ((0 as i32))) {
                atomic_set((((((((&raw mut (*(pdata)).lpass_intf_clk_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t), (0 as i32));
            }
        }
        if !((*((((&raw mut (*(pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset((index) as isize))).is_null() {
            atomic_dec((((((((&raw mut (*(pdata)).mi2s_gpio_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t));
            if ((atomic_read((((((((((&raw mut (*(pdata)).mi2s_gpio_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
                ret = msm_cdc_pinctrl_select_sleep_state((*((((&raw mut (*(pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset((index) as isize)));
                if (ret) != 0 {
                    { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s: pinctrl set actv fail %d\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_shutdown\0".as_ptr()) as *const u8), ret);
 };
                }
            } else {
                if ((atomic_read((((((((((&raw mut (*(pdata)).mi2s_gpio_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t)) as *const atomic_t))) < ((0 as i32))) {
                    atomic_set((((((((&raw mut (*(pdata)).mi2s_gpio_ref_cnt)) as *mut atomic_t)).wrapping_offset((index) as isize))) as *mut atomic_t), (0 as i32));
                }
            }
        }
        mutex_unlock((((((((&raw mut (*(pdata)).lock)) as *mut mutex)).wrapping_offset((index) as isize))) as *mut mutex));
    }
}

// source line 623
unsafe extern "C" fn msm_audio_add_qos_request() {
    let mut num_req: i32 = (0 as i32);
    let mut cpu: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut cid: i32 = 0 as i32;
    let mut prev_cid: i32 = ((1 as i32)).wrapping_neg();
    let mut cluster_num: i32 = (0 as i32);
    let mut cluster_cpu_mask: *mut cpumask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpumask);
    msm_audio_req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_possible_cpus()) as u64), (72u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_possible_cpus()) as u64), (72u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dev_pm_qos_request);
    if (!(!(msm_audio_req).is_null())) {
        return;
    }
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            cid = ((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset((cpu) as isize))).cluster_id;
            if ((cid) != (prev_cid)) {
                (*((((&raw mut (cluster_first_cpu))) as *mut i32)).wrapping_offset(({ let __old = cluster_num; let __nv = (__old).wrapping_add(1); cluster_num = __nv; __old }) as isize)) = cpu;
                prev_cid = cid;
            }
        }
    }
    cluster_cpu_mask = (((&raw mut ((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset(((*((((&raw mut (cluster_first_cpu))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as isize))).core_sibling)) as *mut cpumask);
    {
        cpu = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (*(cluster_cpu_mask)).bits)) as *mut u64)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_2; }
            ret = dev_pm_qos_add_request(get_cpu_device(((cpu) as u32)), ((((msm_audio_req).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request), (((1 as i32)) as u32), (((2000000000 as i64)) as i32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s error (%d) adding resume latency to cpu %d.\n\0".as_ptr()) as *const u8), ((b"msm_audio_add_qos_request\0".as_ptr()) as *const u8), ret, cpu) };
            }
            (0 as i32);
            if (({ let __old = num_req; let __nv = (__old).wrapping_add(1); num_req = __nv; __nv }) == ((2 as i32))) {
                break '__kf_loop_2;
            }
        }
    }
}

// source line 664
unsafe extern "C" fn msm_audio_remove_qos_request() {
    let mut cpu: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut cluster_cpu_mask: *mut cpumask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpumask);
    cluster_cpu_mask = (((&raw mut ((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset(((*((((&raw mut (cluster_first_cpu))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as isize))).core_sibling)) as *mut cpumask);
    if !(msm_audio_req).is_null() {
        {
            cpu = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
                if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (*(cluster_cpu_mask)).bits)) as *mut u64)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
                ret = dev_pm_qos_remove_request(((((msm_audio_req).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s error (%d) removing request from cpu %d.\n\0".as_ptr()) as *const u8), ((b"msm_audio_remove_qos_request\0".as_ptr()) as *const u8), ret, cpu) };
                }
                (0 as i32);
            }
        }
        kfree(((msm_audio_req) as *const core::ffi::c_void));
    }
}

// source line 685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_common_snd_init(mut pdev: *mut platform_device, mut card: *mut snd_soc_card) -> i32 {
    let mut common_pdata: *mut msm_common_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_common_pdata);
    let mut count: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut val_array: [u32; 7] = { let mut __init: [u32; 7] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut lpass_audio_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    common_pdata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (488u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (488u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_common_pdata);
    if (!(!(common_pdata).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        count = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((7 as i32)))) { break '__kf_loop_1; }
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __mutex_init((((((((&raw mut (*(common_pdata)).lock)) as *mut mutex)).wrapping_offset((count) as isize))) as *mut mutex), ((b"&common_pdata->lock[count]\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            atomic_set((((((((&raw mut (*(common_pdata)).mi2s_gpio_ref_cnt)) as *mut atomic_t)).wrapping_offset((count) as isize))) as *mut atomic_t), (0 as i32));
        }
    }
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,tdm-max-slots\0".as_ptr()) as *const u8), (((&raw mut (*(common_pdata)).tdm_max_slots)) as *mut u32));
    if (ret) != 0 {
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: No DT match for tdm max slots\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_init\0".as_ptr()) as *const u8));
 };
    }
    if (((((*(common_pdata)).tdm_max_slots) <= ((0 as u32)))) || ((((*(common_pdata)).tdm_max_slots) > ((((8 as i32)) as u32))))) {
        (*(common_pdata)).tdm_max_slots = (((8 as i32)) as u32);
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Using default tdm max slot: %d\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_init\0".as_ptr()) as *const u8), (*(common_pdata)).tdm_max_slots);
 };
    }
    lpass_audio_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_audio_hw_vote\0".as_ptr()) as *const u8));
    if __kforge_is_err(((lpass_audio_hw_vote) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((lpass_audio_hw_vote) as *const core::ffi::c_void))) as i32);
        {  };
        lpass_audio_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        ret = (0 as i32);
    }
    (*(common_pdata)).lpass_audio_hw_vote = lpass_audio_hw_vote;
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,mi2s-tdm-is-hw-vote-needed\0".as_ptr()) as *const u8), (((&raw mut (val_array))) as *mut u32), (((7 as i32)) as u64));
    if (ret) != 0 {
        {  };
    } else {
        {
            count = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((7 as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut (*(common_pdata)).is_audio_hw_vote_required)) as *mut u32)).wrapping_offset((count) as isize)) = (*((((&raw mut (val_array))) as *mut u32)).wrapping_offset((count) as isize));
            }
        }
    }
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,tdm-clk-attribute\0".as_ptr()) as *const u8), (((&raw mut (val_array))) as *mut u32), (((7 as i32)) as u64));
    if (ret) != 0 {
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: No DT match for tdm clk attribute, set to default\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_init\0".as_ptr()) as *const u8));
 };
        {
            count = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((7 as i32)))) { break '__kf_loop_3; }
                (*((((&raw mut (*(common_pdata)).tdm_clk_attribute)) as *mut u32)).wrapping_offset((count) as isize)) = (((1 as i32)) as u32);
            }
        }
    } else {
        {
            count = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((7 as i32)))) { break '__kf_loop_4; }
                (*((((&raw mut (*(common_pdata)).tdm_clk_attribute)) as *mut u32)).wrapping_offset((count) as isize)) = (*((((&raw mut (val_array))) as *mut u32)).wrapping_offset((count) as isize));
            }
        }
    }
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,mi2s-clk-attribute\0".as_ptr()) as *const u8), (((&raw mut (val_array))) as *mut u32), (((7 as i32)) as u64));
    if (ret) != 0 {
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: No DT match for mi2s clk attribute, set to default\n\0".as_ptr()) as *const u8), ((b"msm_common_snd_init\0".as_ptr()) as *const u8));
 };
        {
            count = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((7 as i32)))) { break '__kf_loop_5; }
                (*((((&raw mut (*(common_pdata)).mi2s_clk_attribute)) as *mut u32)).wrapping_offset((count) as isize)) = (((1 as i32)) as u32);
            }
        }
    } else {
        {
            count = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((7 as i32)))) { break '__kf_loop_6; }
                (*((((&raw mut (*(common_pdata)).mi2s_clk_attribute)) as *mut u32)).wrapping_offset((count) as isize)) = (*((((&raw mut (val_array))) as *mut u32)).wrapping_offset((count) as isize));
            }
        }
    }
    (*((((&raw mut (*(common_pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset(((0 as i32)) as isize)) = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,pri-mi2s-gpios\0".as_ptr()) as *const u8), (0 as i32));
    (*((((&raw mut (*(common_pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset(((1 as i32)) as isize)) = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,sec-mi2s-gpios\0".as_ptr()) as *const u8), (0 as i32));
    (*((((&raw mut (*(common_pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset(((2 as i32)) as isize)) = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,tert-mi2s-gpios\0".as_ptr()) as *const u8), (0 as i32));
    (*((((&raw mut (*(common_pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset(((3 as i32)) as isize)) = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,quat-mi2s-gpios\0".as_ptr()) as *const u8), (0 as i32));
    (*((((&raw mut (*(common_pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset(((4 as i32)) as isize)) = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,quin-mi2s-gpios\0".as_ptr()) as *const u8), (0 as i32));
    (*((((&raw mut (*(common_pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset(((5 as i32)) as isize)) = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,sen-mi2s-gpios\0".as_ptr()) as *const u8), (0 as i32));
    (*((((&raw mut (*(common_pdata)).mi2s_gpio_p)) as *mut *mut device_node)).wrapping_offset(((6 as i32)) as isize)) = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,sep-mi2s-gpios\0".as_ptr()) as *const u8), (0 as i32));
    (*(common_pdata)).aud_dev_state = ((devm_kcalloc((((&raw mut (*(pdev)).dev)) as *mut device), (((*(card)).num_links) as u64), (1u64), (3264 as u32))) as *mut u8);
    { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"num_links %d \n\0".as_ptr()) as *const u8), (*(card)).num_links);
 };
    (*(common_pdata)).num_aud_devs = (((*(card)).num_links) as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(common_pdata)).aud_dev_lock)) as *mut mutex), ((b"&common_pdata->aud_dev_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    aud_dev_sysfs_init(common_pdata);
    msm_common_set_pdata(card, common_pdata);
    msm_audio_add_qos_request();
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (vote_against_sleep_lock))) as *mut mutex), ((b"&vote_against_sleep_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_common_snd_deinit(mut common_pdata: *mut msm_common_pdata) {
    let mut count: i32 = 0 as i32;
    if (!(!(common_pdata).is_null())) {
        return;
    }
    mutex_destroy((((&raw mut (vote_against_sleep_lock))) as *mut mutex));
    msm_audio_remove_qos_request();
    mutex_destroy((((&raw mut (*(common_pdata)).aud_dev_lock)) as *mut mutex));
    {
        count = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((7 as i32)))) { break '__kf_loop_1; }
            mutex_destroy((((((((&raw mut (*(common_pdata)).lock)) as *mut mutex)).wrapping_offset((count) as isize))) as *mut mutex));
        }
    }
}

// source line 817
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_channel_map_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    (*(uinfo)).r#type = (4 as i32);
    (*(uinfo)).count = (((80 as u64)) as u32);
    return (0 as i32);
}

// source line 826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_channel_map_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut kctl_pdata: *mut chmap_pdata = (((*(kcontrol)).private_data) as *mut chmap_pdata);
    let mut codec_dai: *mut snd_soc_dai = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai);
    let mut backend_id: i32 = (0 as i32);
    let mut rx_ch: [u32; 20] = { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut tx_ch: [u32; 20] = { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut rx_ch_cnt: u32 = (0 as u32);
    let mut tx_ch_cnt: u32 = (0 as u32);
    let mut chmap_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if ((kctl_pdata) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut chmap_pdata))) {
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    codec_dai = (*((((&raw mut (*(kctl_pdata)).dai)) as *mut *mut snd_soc_dai)).wrapping_offset(((0 as i32)) as isize));
    backend_id = (*(kctl_pdata)).id;
    match ((backend_id) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut chmap: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                let mut ch_cnt: u32 = 0 as u32;
                ret = snd_soc_dai_get_channel_map(((codec_dai) as *const snd_soc_dai), (((&raw mut (tx_ch_cnt))) as *mut u32), (((&raw mut (tx_ch))) as *mut u32), (((&raw mut (rx_ch_cnt))) as *mut u32), (((&raw mut (rx_ch))) as *mut u32));
                if (((ret) != 0) || (((((tx_ch_cnt) == ((0 as u32)))) && (((rx_ch_cnt) == ((0 as u32))))))) {
                    (0 as i32);
                    return ret;
                }
                if (rx_ch_cnt) != 0 {
                    chmap = (((&raw mut (rx_ch))) as *mut u32);
                    ch_cnt = rx_ch_cnt;
                } else {
                    chmap = (((&raw mut (tx_ch))) as *mut u32);
                    ch_cnt = tx_ch_cnt;
                }
                if ((ch_cnt) > ((((2 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013%s: Incorrect channel count: %d\n\0".as_ptr()) as *const u8), ((b"msm_channel_map_get\0".as_ptr()) as *const u8), ch_cnt) };
                    return ((22 as i32)).wrapping_neg();
                }
                len = (((((4u64)).wrapping_mul(((((ch_cnt).wrapping_add((((1 as i32)) as u32)))) as u64)))) as i32);
                chmap_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(chmap_data).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                (*(chmap_data).wrapping_offset(((0 as i32)) as isize)) = ch_cnt;
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (ch_cnt))) { break '__kf_loop_2; }
                        (*(chmap_data).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)) = (*(chmap).wrapping_offset((i) as isize));
                    }
                }
                memcpy((((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)) as *mut core::ffi::c_void), ((chmap_data) as *const core::ffi::c_void), ((len) as u64));
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                let mut cur_rx_ch: u32 = (0 as u32);
                let mut cur_tx_ch: u32 = (0 as u32);
                let mut cur_rx_ch_cnt: u32 = (0 as u32);
                let mut cur_tx_ch_cnt: u32 = (0 as u32);
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                        if !(((((i) as u32)) < ((*(kctl_pdata)).num_codec_dai))) { break '__kf_loop_3; }
                        codec_dai = (*((((&raw mut (*(kctl_pdata)).dai)) as *mut *mut snd_soc_dai)).wrapping_offset((i) as isize));
                        if (!(!(codec_dai).is_null())) {
                            continue '__kf_loop_3;
                        }
                        cur_rx_ch_cnt = (0 as u32);
                        cur_tx_ch_cnt = (0 as u32);
                        cur_tx_ch = (0 as u32);
                        cur_rx_ch = (0 as u32);
                        ret = snd_soc_dai_get_channel_map(((codec_dai) as *const snd_soc_dai), (((&raw mut (cur_tx_ch_cnt))) as *mut u32), (((&raw mut (cur_tx_ch))) as *mut u32), (((&raw mut (cur_rx_ch_cnt))) as *mut u32), (((&raw mut (cur_rx_ch))) as *mut u32));
                        if (((ret) != 0) && (((ret) != (((524 as i32)).wrapping_neg())))) {
                            { {
}
_printk(((b"\x013%s: get channel map failed for backend_id:%d, ret:%d\n\0".as_ptr()) as *const u8), ((b"msm_channel_map_get\0".as_ptr()) as *const u8), backend_id, ret) };
                            return ret;
                        }
                        { let __old = rx_ch_cnt; let __nv = __old.wrapping_add(cur_rx_ch_cnt); rx_ch_cnt = __nv; __nv };
                        { let __old = tx_ch_cnt; let __nv = __old.wrapping_add(cur_tx_ch_cnt); tx_ch_cnt = __nv; __nv };
                        { let __lp = ((((((&raw mut (rx_ch))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (cur_rx_ch)); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut (tx_ch))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (cur_tx_ch)); *__lp = __nv; __nv };
                    }
                }
                ret = (0 as i32);
                if ((((rx_ch_cnt) == ((0 as u32)))) && (((tx_ch_cnt) == ((0 as u32))))) {
                    (0 as i32);
                    return ret;
                }
                chmap_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(chmap_data).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                if (rx_ch_cnt) != 0 {
                    (*(chmap_data).wrapping_offset(((0 as i32)) as isize)) = rx_ch_cnt;
                    (*(chmap_data).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (rx_ch))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                } else {
                    (*(chmap_data).wrapping_offset(((0 as i32)) as isize)) = tx_ch_cnt;
                    (*(chmap_data).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (tx_ch))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                }
                memcpy((((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)) as *mut core::ffi::c_void), ((chmap_data) as *const core::ffi::c_void), (8 as u64));
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s, Invalid backend %d\n\0".as_ptr()) as *const u8), ((b"msm_channel_map_get\0".as_ptr()) as *const u8), backend_id) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    kfree(((chmap_data) as *const core::ffi::c_void));
    return ret;
}

// source line 946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_common_get_backend_name(mut stream_name: *const u8, mut backend_name: *mut *mut u8) {
    let mut arg: [u8; 21] = { let mut __init: [u8; 21] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut value: [u8; 61] = { let mut __init: [u8; 61] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    sscanf(stream_name, ((b"%20[^-]-%60s\0".as_ptr()) as *const u8), (((&raw mut (arg))) as *mut u8), (((&raw mut (value))) as *mut u8));
    (*(backend_name)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((21 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((21 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!((*(backend_name))).is_null())) {
        return;
    }
    sized_strscpy((*(backend_name)), (((((&raw mut (arg))) as *mut u8)) as *const u8), (((21 as i32)) as u64));
}

// source line 959
unsafe extern "C" fn msm_audio_update_qos_request(mut latency: u32) {
    let mut cpu: i32 = (0 as i32);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut num_req: i32 = (0 as i32);
    let mut cluster_cpu_mask: *mut cpumask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpumask);
    cluster_cpu_mask = (((&raw mut ((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset(((*((((&raw mut (cluster_first_cpu))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as isize))).core_sibling)) as *mut cpumask);
    if !(msm_audio_req).is_null() {
        {
            cpu = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
                if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (*(cluster_cpu_mask)).bits)) as *mut u64)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
                ret = dev_pm_qos_update_request(((((msm_audio_req).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request), ((latency) as i32));
                if (((1 as i32)) == (ret)) {
                    (0 as i32);
                } else {
                    if (((0 as i32)) == (ret)) {
                        (0 as i32);
                    } else {
                        { {
}
_printk(((b"\x013%s: failed to update latency of core %d, error %d \n\0".as_ptr()) as *const u8), ((b"msm_audio_update_qos_request\0".as_ptr()) as *const u8), cpu, ret) };
                    }
                }
                if (({ let __old = num_req; let __nv = (__old).wrapping_add(1); num_req = __nv; __nv }) == ((2 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
    }
}

// source line 989
unsafe extern "C" fn msm_get_and_print_cpu_map_taken(mut expected_cpu_map: *mut cpumask) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cpu: i32 = (0 as i32);
    let mut current_cpu_map: cpumask = { let mut __init: cpumask = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 0 {
__init.bits[__ri_1] = (0 as u64);
__ri_1 += 1; } }
__init };
    let mut __kforge_lcl_0: cpumask = core::mem::zeroed::<cpumask>();
    if ((memcmp((((((&raw mut (current_cpu_map))) as *mut cpumask)) as *const core::ffi::c_void), (({ __kforge_lcl_0 = { let mut __init: cpumask = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 0 {
__init.bits[__ri_1] = (0 as u64);
__ri_1 += 1; } }
__init };
(((&raw mut (__kforge_lcl_0))) as *mut cpumask) }) as *const core::ffi::c_void), (8u64))) == ((0 as i32))) {
        (0 as i32);
    } else {
        {
            cpu = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
                if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (*((((&raw mut (current_cpu_map))) as *mut cpumask))).bits)) as *mut u64)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
                (0 as i32);
            }
        }
    }
    if ((memcmp((((((&raw mut (current_cpu_map))) as *mut cpumask)) as *const core::ffi::c_void), ((expected_cpu_map) as *const core::ffi::c_void), (8u64))) == ((0 as i32))) {
        ret = (1 as i32);
    }
    return ret;
}

// source line 1012
unsafe extern "C" fn msm_qos_ctl_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut expected_cpu_map: cpumask = { let mut __init: cpumask = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 0 {
__init.bits[__ri_1] = (0 as u64);
__ri_1 += 1; } }
__init };
    let mut cluster_cpu_mask: *mut cpumask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpumask);
    qos_vote_status = (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    cluster_cpu_mask = (((&raw mut ((*((((&raw mut (cpu_topology))) as *mut cpu_topology)).wrapping_offset(((*((((&raw mut (cluster_first_cpu))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as isize))).core_sibling)) as *mut cpumask);
    (0 as i32);
    if (qos_vote_status) != 0 {
        if (dev_pm_qos_request_active((((&raw mut (latency_pm_qos_req))) as *mut dev_pm_qos_request))) != 0 {
            dev_pm_qos_remove_request((((&raw mut (latency_pm_qos_req))) as *mut dev_pm_qos_request));
        }
        { let __old = qos_client_active_cnt; let __nv = (__old).wrapping_add(1); qos_client_active_cnt = __nv; __old };
        if ((qos_client_active_cnt) == ((((1 as i32)) as u32))) {
            msm_audio_update_qos_request((((300 as i32)) as u32));
            expected_cpu_map = (*(cluster_cpu_mask));
            if (msm_get_and_print_cpu_map_taken((((&raw mut (expected_cpu_map))) as *mut cpumask))) != 0 {
                (0 as i32);
                return (0 as i32);
            }
            (0 as i32);
            if (msm_get_and_print_cpu_map_taken((((&raw mut (expected_cpu_map))) as *mut cpumask))) != 0 {
                (0 as i32);
            }
        }
    } else {
        if ((qos_client_active_cnt) > ((0 as u32))) {
            { let __old = qos_client_active_cnt; let __nv = (__old).wrapping_sub(1); qos_client_active_cnt = __nv; __old };
        }
        if ((qos_client_active_cnt) == ((0 as u32))) {
            msm_audio_update_qos_request((((2000000000 as i64)) as u32));
            if (msm_get_and_print_cpu_map_taken((((&raw mut (expected_cpu_map))) as *mut cpumask))) != 0 {
                (0 as i32);
                return (0 as i32);
            }
            (0 as i32);
            if (msm_get_and_print_cpu_map_taken((((&raw mut (expected_cpu_map))) as *mut cpumask))) != 0 {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 1075
unsafe extern "C" fn msm_qos_ctl_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((qos_vote_status) as u32);
    return (0 as i32);
}

// source line 1082
unsafe extern "C" fn msm_lpi_logging_enable_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    lpi_pcm_logging_enable = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    (0 as i32);
    audio_prm_set_lpi_logging_status(((lpi_pcm_logging_enable) as i32));
    return (0 as i32);
}

// source line 1094
unsafe extern "C" fn msm_lpi_logging_enable_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((lpi_pcm_logging_enable) as i64);
    return (0 as i32);
}

// source line 1101
unsafe extern "C" fn msm_vote_against_sleep_ctl_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (vote_against_sleep_lock))) as *mut mutex));
    vote_against_sleep_enable = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    (0 as i32);
    if vote_against_sleep_enable {
        { let __old = vote_against_sleep_cnt; let __nv = (__old).wrapping_add(1); vote_against_sleep_cnt = __nv; __old };
        if ((vote_against_sleep_cnt) == ((((1 as i32)) as u32))) {
            ret = audio_prm_set_vote_against_sleep((((1 as i32)) as u8));
            if ((ret) < ((0 as i32))) {
                if ((vote_against_sleep_cnt) > ((0 as u32))) {
                    { let __old = vote_against_sleep_cnt; let __nv = (__old).wrapping_sub(1); vote_against_sleep_cnt = __nv; __nv };
                }
                { {
}
_printk(((b"\x013%s: failed to vote against sleep ret: %d\n\0".as_ptr()) as *const u8), ((b"msm_vote_against_sleep_ctl_put\0".as_ptr()) as *const u8), ret) };
            }
        }
    } else {
        if ((vote_against_sleep_cnt) == ((((1 as i32)) as u32))) {
            ret = audio_prm_set_vote_against_sleep((0 as u8));
        }
        if ((vote_against_sleep_cnt) > ((0 as u32))) {
            { let __old = vote_against_sleep_cnt; let __nv = (__old).wrapping_sub(1); vote_against_sleep_cnt = __nv; __old };
        }
    }
    (0 as i32);
    mutex_unlock((((&raw mut (vote_against_sleep_lock))) as *mut mutex));
    return ret;
}

// source line 1133
unsafe extern "C" fn msm_vote_against_sleep_ctl_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((vote_against_sleep_enable) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1157
unsafe extern "C" fn msm_register_pm_qos_latency_controls(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    let mut lpass_cdc_component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut ret: i32 = (0 as i32);
    lpass_cdc_component = snd_soc_rtdcom_lookup(rtd, ((b"lpass-cdc\0".as_ptr()) as *const u8));
    if (!(!(lpass_cdc_component).is_null())) {
        { {
}
_printk(((b"\x013%s: could not find component for lpass-cdc\n\0".as_ptr()) as *const u8), ((b"msm_register_pm_qos_latency_controls\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = snd_soc_component_add_controls(lpass_cdc_component, (((((&raw const (card_mixer_controls))) as *const [snd_kcontrol_new; 3])) as *const snd_kcontrol_new), (((3 as u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: add common snd controls failed: %d\n\0".as_ptr()) as *const u8), ((b"msm_register_pm_qos_latency_controls\0".as_ptr()) as *const u8), ret) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_common_dai_link_init(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    let mut codec_dai: *mut snd_soc_dai = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut dai_link: *mut snd_soc_dai_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_link);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut mixer_ctl_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut mixer_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut backend_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ctl_len: u32 = 0 as u32;
    let mut pdata: *mut chmap_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chmap_pdata);
    let mut kctl: *mut snd_kcontrol = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_kcontrol);
    let mut msm_common_channel_map: [snd_kcontrol_new; 1] = core::mem::zeroed::<[snd_kcontrol_new; 1]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_backend: {
        '__lbl_free_mixer_str: {
            codec_dai = (*((*(rtd)).dais).wrapping_offset(((((0 as u32)).wrapping_add((*((*(rtd)).dai_link)).num_cpus))) as isize));
            component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
            dai_link = (*(rtd)).dai_link;
            dev = (*((*(rtd)).card)).dev;
            ret = (0 as i32);
            index = (0 as i32);
            mixer_ctl_name = ((b"Channel Map\0".as_ptr()) as *const u8);
            mixer_str = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            backend_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            ctl_len = (0 as u32);
            msm_common_channel_map = { let mut __init: [snd_kcontrol_new; 1] = core::mem::zeroed();
__init[0].iface = (2 as i32);
__init[0].name = ((b"?\0".as_ptr()) as *const u8);
__init[0].access = (((3 as i32)) as u32);
__init[0].info = Some(msm_channel_map_info);
__init[0].get = Some(msm_channel_map_get);
__init[0].private_value = (0 as u64);
__init };
            if (!(!(codec_dai).is_null())) {
                { {
}
_printk(((b"\x013%s: failed to get codec dai\0".as_ptr()) as *const u8), ((b"msm_common_dai_link_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            component = (*(codec_dai)).component;
            msm_common_get_backend_name((*(dai_link)).stream_name, (((&raw mut (backend_name))) as *mut *mut u8));
            if (!(!(backend_name).is_null())) {
                { {
}
_printk(((b"\x013%s: failed to get backend name\0".as_ptr()) as *const u8), ((b"msm_common_dai_link_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            pdata = ((devm_kzalloc(dev, (72u64), (3264 as u32))) as *mut chmap_pdata);
            if (!(!(pdata).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_free_backend;
            }
            if (((!((strncmp(((backend_name) as *const u8), ((b"SLIM\0".as_ptr()) as *const u8), strlen(((b"SLIM\0".as_ptr()) as *const u8)))) != 0))) || ((!((strncmp(((backend_name) as *const u8), ((b"CODEC_DMA\0".as_ptr()) as *const u8), strlen(((b"CODEC_DMA\0".as_ptr()) as *const u8)))) != 0)))) {
                ctl_len = ((((((((strlen((*(dai_link)).stream_name)).wrapping_add((((1 as i32)) as u64)))).wrapping_add(strlen(mixer_ctl_name)))).wrapping_add((((1 as i32)) as u64)))) as u32);
                mixer_str = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((ctl_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((ctl_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if (!(!(mixer_str).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_backend;
                }
                snprintf(mixer_str, ((ctl_len) as u64), ((b"%s %s\0".as_ptr()) as *const u8), (*(dai_link)).stream_name, mixer_ctl_name);
                ((*((((&raw mut (msm_common_channel_map))) as *mut snd_kcontrol_new)).wrapping_offset(((0 as i32)) as isize))).name = ((mixer_str) as *const u8);
                ((*((((&raw mut (msm_common_channel_map))) as *mut snd_kcontrol_new)).wrapping_offset(((0 as i32)) as isize))).private_value = (0 as u64);
                (0 as i32);
                ret = snd_soc_component_add_controls(component, (((((&raw mut (msm_common_channel_map))) as *mut snd_kcontrol_new)) as *const snd_kcontrol_new), (((1 as u64)) as u32));
                kctl = snd_soc_card_get_kcontrol((*(rtd)).card, ((mixer_str) as *const u8));
                if (!(!(kctl).is_null())) {
                    { {
}
_printk(((b"\x013failed to get kctl %s\n\0".as_ptr()) as *const u8), mixer_str) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_mixer_str;
                }
                (*((((&raw mut (*(pdata)).dai)) as *mut *mut snd_soc_dai)).wrapping_offset(((0 as i32)) as isize)) = codec_dai;
                (*(pdata)).num_codec_dai = (((1 as i32)) as u32);
                if (!((strncmp(((backend_name) as *const u8), ((b"SLIM\0".as_ptr()) as *const u8), strlen(((b"SLIM\0".as_ptr()) as *const u8)))) != 0)) {
                    (*(pdata)).id = (1 as i32);
                } else {
                    (*(pdata)).id = (2 as i32);
                    if (((*((*(rtd)).dai_link)).num_codecs) <= ((((8 as i32)) as u32))) {
                        (*(pdata)).num_codec_dai = (*((*(rtd)).dai_link)).num_codecs;
                        {
                            index = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                                if !(((((((index) as u32)) < ((*((*(rtd)).dai_link)).num_codecs))) && (!({ let __v: *mut snd_soc_dai = (*((*(rtd)).dais).wrapping_offset((((((index) as u32)).wrapping_add((*((*(rtd)).dai_link)).num_cpus))) as isize)); codec_dai = __v; __v }).is_null()))) { break '__kf_loop_1; }
                                (*((((&raw mut (*(pdata)).dai)) as *mut *mut snd_soc_dai)).wrapping_offset((index) as isize)) = codec_dai;
                            }
                        }
                    }
                }
                (*(kctl)).private_data = ((pdata) as *mut core::ffi::c_void);
            }
            if (!(kregister_pm_qos_latency_controls)) {
                if (!((msm_register_pm_qos_latency_controls(rtd)) != 0)) {
                    kregister_pm_qos_latency_controls = ((1 as i32)) != 0;
                }
            }
        } // label: free_mixer_str
        if !(mixer_str).is_null() {
            kfree(((mixer_str) as *const core::ffi::c_void));
            mixer_str = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    } // label: free_backend
    if !(backend_name).is_null() {
        kfree(((backend_name) as *const core::ffi::c_void));
        backend_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return ret;
    0 as i32
}

