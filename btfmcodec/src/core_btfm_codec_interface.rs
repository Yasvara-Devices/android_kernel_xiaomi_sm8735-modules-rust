// ===========================================================================
// LAYER 1: Module Core Logic — btfm_codec_interface
// Source: qcom/opensource/bt-kernel/btfmcodec/btfm_codec_interface.c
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
    pub static mut btfmcodec_dai_info: *mut snd_soc_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
    #[unsafe(no_mangle)]
    pub static mut bits_per_second: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut num_channels: u8 = 0 as u8;
    pub static log_lvl: u8 = (((3 as i32)) as u8);
    pub static btfmcodec_codec_component: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.probe = Some(btfmcodec_codec_probe);
__init.remove = Some(btfmcodec_codec_remove);
__init.read = Some(btfmcodec_codec_read);
__init.write = Some(btfmcodec_codec_write);
__init } };
    pub static mut btfmcodec_dai_ops: snd_soc_dai_ops = unsafe { { let mut __init: snd_soc_dai_ops = core::mem::zeroed();
__init.startup = Some(btfmcodec_dai_startup);
__init.shutdown = Some(btfmcodec_dai_shutdown);
__init.hw_params = Some(btfmcodec_dai_hw_params);
__init.prepare = Some(btfmcodec_dai_prepare);
__init.set_channel_map = Some(btfmcodec_dai_set_channel_map);
__init.get_channel_map = Some(btfmcodec_dai_get_channel_map);
__init } };
}
use __globals::btfmcodec_dai_info;
pub use __globals::bits_per_second;
pub use __globals::num_channels;
use __globals::log_lvl;
use __globals::btfmcodec_codec_component;
use __globals::btfmcodec_dai_ops;

// source line 19
unsafe extern "C" fn btfm_codec_get_mixer_control(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata(codec)) as *mut btfmcodec_data);
    let mut hwepinfo: *mut hwep_data = (*(__loc_btfmcodec)).hwep_info;
    let mut mixer_ctrl: *mut snd_kcontrol_new = (*(hwepinfo)).mixer_ctrl;
    let mut id: snd_ctl_elem_id = (*(kcontrol)).id;
    let mut num_mixer_ctrl: i32 = (*(hwepinfo)).num_mixer_ctrl;
    let mut i: i32 = (0 as i32);
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: \n\0".as_ptr()) as *const u8), ((b"btfm_codec_get_mixer_control\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixer_ctrl))) { break '__kf_loop_1; }
            {
                if ((((log_lvl) as i32)) >= ((4 as i32))) {
                    { {
}
_printk(((b"\x013%s: checking mixer_ctrl:%s and current mixer:%s\n\0".as_ptr()) as *const u8), ((b"btfm_codec_get_mixer_control\0".as_ptr()) as *const u8), (((&raw mut (id).name)) as *mut u8), ((*(mixer_ctrl).wrapping_offset((i) as isize))).name) };
                } else {
                    (0 as i32);
                }
            }
            if (!((strncmp((((((&raw mut (id).name)) as *mut u8)) as *const u8), ((*(mixer_ctrl).wrapping_offset((i) as isize))).name, (((64 as i32)) as u64))) != 0)) {
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: Matched\n\0".as_ptr()) as *const u8), ((b"btfm_codec_get_mixer_control\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                ((((*(mixer_ctrl).wrapping_offset((i) as isize))).get).unwrap_unchecked())(kcontrol, ucontrol);
                break '__kf_loop_1;
            }
        }
    }
    if ((num_mixer_ctrl) == (i)) {
        return (0 as i32);
    }
    return (1 as i32);
}

// source line 46
unsafe extern "C" fn btfmcodec_put_mixer_control(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata(codec)) as *mut btfmcodec_data);
    let mut hwepinfo: *mut hwep_data = (*(__loc_btfmcodec)).hwep_info;
    let mut mixer_ctrl: *mut snd_kcontrol_new = (*(hwepinfo)).mixer_ctrl;
    let mut id: snd_ctl_elem_id = (*(kcontrol)).id;
    let mut num_mixer_ctrl: i32 = (*(hwepinfo)).num_mixer_ctrl;
    let mut i: i32 = (0 as i32);
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: \n\0".as_ptr()) as *const u8), ((b"btfmcodec_put_mixer_control\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixer_ctrl))) { break '__kf_loop_1; }
            {
                if ((((log_lvl) as i32)) >= ((4 as i32))) {
                    { {
}
_printk(((b"\x013%s: checking mixer_ctrl:%s and current mixer:%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_put_mixer_control\0".as_ptr()) as *const u8), (((&raw mut (id).name)) as *mut u8), ((*(mixer_ctrl).wrapping_offset((i) as isize))).name) };
                } else {
                    (0 as i32);
                }
            }
            if (!((strncmp((((((&raw mut (id).name)) as *mut u8)) as *const u8), ((*(mixer_ctrl).wrapping_offset((i) as isize))).name, (((64 as i32)) as u64))) != 0)) {
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: Matched\n\0".as_ptr()) as *const u8), ((b"btfmcodec_put_mixer_control\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                ((((*(mixer_ctrl).wrapping_offset((i) as isize))).put).unwrap_unchecked())(kcontrol, ucontrol);
                break '__kf_loop_1;
            }
        }
    }
    if ((num_mixer_ctrl) == (i)) {
        return (0 as i32);
    }
    return (1 as i32);
}

// source line 72
unsafe extern "C" fn btfmcodec_codec_probe(mut codec: *mut snd_soc_component) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_state_machine);
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    let mut num_mixer_ctrl: i32 = 0 as i32;
    let mut mixer_ctrl: *mut snd_kcontrol_new = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_kcontrol_new);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        __loc_btfmcodec = ((snd_soc_component_get_drvdata(codec)) as *mut btfmcodec_data);
        state = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
        hwep_info = (*(__loc_btfmcodec)).hwep_info;
        num_mixer_ctrl = (*(hwep_info)).num_mixer_ctrl;
        {
            if ((((log_lvl) as i32)) >= ((4 as i32))) {
                { {
}
_printk(((b"\x013%s: \n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_probe\0".as_ptr()) as *const u8)) };
            } else {
                (0 as i32);
            }
        }
        if ((btfmcodec_get_current_transport(state)) != ((0 as u32))) {
            { {
}
_printk(((b"\x014%s: Received probe when state is :%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_probe\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state))) };
        } else {
            if ((!((*(hwep_info)).drv).is_null()) && (((*((*(hwep_info)).drv)).hwep_probe).is_some())) {
                (((*((*(hwep_info)).drv)).hwep_probe).unwrap_unchecked())(codec);
                if ((!((*(hwep_info)).mixer_ctrl).is_null()) && (((num_mixer_ctrl) >= ((1 as i32))))) {
                    i = (0 as i32);
                    mixer_ctrl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((num_mixer_ctrl) as u64)).wrapping_mul((80u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((num_mixer_ctrl) as u64)).wrapping_mul((80u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut snd_kcontrol_new);
                    if (!(!(mixer_ctrl).is_null())) {
                        { {
}
_printk(((b"\x013%s: failed to register mixer controls\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_probe\0".as_ptr()) as *const u8)) };
                        break '__lbl_end;
                    }
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: Registering %d mixer controls\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_probe\0".as_ptr()) as *const u8), num_mixer_ctrl) };
                        } else {
                            { {
}
_printk(((b"\x016%s: Registering %d mixer controls\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_probe\0".as_ptr()) as *const u8), num_mixer_ctrl) };
                        }
                    }
                    memcpy(((mixer_ctrl) as *mut core::ffi::c_void), (((*(hwep_info)).mixer_ctrl) as *const core::ffi::c_void), ((((num_mixer_ctrl) as u64)).wrapping_mul((80u64))));
                    {
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num_mixer_ctrl))) { break '__kf_loop_1; }
                            {
                                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                    { {
}
_printk(((b"\x013%s: name of control:%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_probe\0".as_ptr()) as *const u8), ((*(mixer_ctrl).wrapping_offset((i) as isize))).name) };
                                } else {
                                    { {
}
_printk(((b"\x016%s: name of control:%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_probe\0".as_ptr()) as *const u8), ((*(mixer_ctrl).wrapping_offset((i) as isize))).name) };
                                }
                            }
                            ((*(mixer_ctrl).wrapping_offset((i) as isize))).get = Some(btfm_codec_get_mixer_control);
                            ((*(mixer_ctrl).wrapping_offset((i) as isize))).put = Some(btfmcodec_put_mixer_control);
                        }
                    }
                    snd_soc_component_add_controls(codec, ((mixer_ctrl) as *const snd_kcontrol_new), ((num_mixer_ctrl) as u32));
                    kfree(((mixer_ctrl) as *const core::ffi::c_void));
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: CODEC address while registering mixer ctrl:%p\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_probe\0".as_ptr()) as *const u8), codec) };
                        } else {
                            { {
}
_printk(((b"\x016%s: CODEC address while registering mixer ctrl:%p\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_probe\0".as_ptr()) as *const u8), codec) };
                        }
                    }
                }
            }
        }
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 116
unsafe extern "C" fn btfmcodec_codec_remove(mut codec: *mut snd_soc_component) {
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata(codec)) as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    let mut hwep_info: *mut hwep_data = (*(__loc_btfmcodec)).hwep_info;
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: \n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_remove\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    if ((btfmcodec_get_current_transport(state)) != ((0 as u32))) {
        { {
}
_printk(((b"\x014%s: Received probe when state is :%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_remove\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state))) };
    } else {
        if ((!((*(hwep_info)).drv).is_null()) && (((*((*(hwep_info)).drv)).hwep_remove).is_some())) {
            (((*((*(hwep_info)).drv)).hwep_remove).unwrap_unchecked())(codec);
        }
    }
}

// source line 132
unsafe extern "C" fn btfmcodec_codec_write(mut codec: *mut snd_soc_component, mut reg: u32, mut value: u32) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata(codec)) as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    let mut hwep_info: *mut hwep_data = (*(__loc_btfmcodec)).hwep_info;
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: \n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_write\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    if ((btfmcodec_get_current_transport(state)) != ((0 as u32))) {
        { {
}
_printk(((b"\x014%s: Received probe when state is :%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_write\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state))) };
    } else {
        if ((!((*(hwep_info)).drv).is_null()) && (((*((*(hwep_info)).drv)).hwep_remove).is_some())) {
            return (((*((*(hwep_info)).drv)).hwep_write).unwrap_unchecked())(codec, reg, value);
        }
    }
    return (0 as i32);
}

// source line 151
unsafe extern "C" fn btfmcodec_codec_read(mut codec: *mut snd_soc_component, mut reg: u32) -> u32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata(codec)) as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    let mut hwep_info: *mut hwep_data = (*(__loc_btfmcodec)).hwep_info;
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: \n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_read\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    if ((btfmcodec_get_current_transport(state)) != ((0 as u32))) {
        { {
}
_printk(((b"\x014%s: Received probe when state is :%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_codec_read\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state))) };
    } else {
        if ((!((*(hwep_info)).drv).is_null()) && (((*((*(hwep_info)).drv)).hwep_read).is_some())) {
            return (((*((*(hwep_info)).drv)).hwep_read).unwrap_unchecked())(codec, reg);
        }
    }
    return (0 as u32);
}

// source line 178
#[inline(always)]
unsafe extern "C" fn btfmcodec_get_dai_drvdata(mut hwep_info: *mut hwep_data) -> *mut core::ffi::c_void {
    if (((!(!(hwep_info).is_null()))) || ((!(!((*(hwep_info)).dai_drv).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (((*(hwep_info)).dai_drv) as *mut core::ffi::c_void);
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_hwep_startup(mut __loc_btfmcodec: *mut btfmcodec_data) -> i32 {
    let mut hwep_info: *mut hwep_data = (*(__loc_btfmcodec)).hwep_info;
    let mut dai_drv: *mut hwep_dai_driver = ((btfmcodec_get_dai_drvdata(hwep_info)) as *mut hwep_dai_driver);
    if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_startup).is_some())) {
        return (((*((*(dai_drv)).dai_ops)).hwep_startup).unwrap_unchecked())((((*(__loc_btfmcodec)).hwep_info) as *mut core::ffi::c_void));
    } else {
        return ((1 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 197
unsafe extern "C" fn btfmcodec_dai_startup(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata((*(dai)).component)) as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: substream = %s  stream = %d dai->name = %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_startup\0".as_ptr()) as *const u8), (((&raw mut (*(substream)).name)) as *mut u8), (*(substream)).stream, (*(dai)).name) };
        } else {
            (0 as i32);
        }
    }
    if ((((btfmcodec_get_current_transport(state)) != ((0 as u32)))) && (((btfmcodec_get_current_transport(state)) != ((((2 as i32)) as u32))))) {
        {
            if ((((log_lvl) as i32)) >= ((4 as i32))) {
                { {
}
_printk(((b"\x013%s: Not allowing as state is:%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_startup\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state))) };
            } else {
                (0 as i32);
            }
        }
    } else {
        return btfmcodec_hwep_startup(__loc_btfmcodec);
    }
    return (0 as i32);
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_hwep_shutdown(mut __loc_btfmcodec: *mut btfmcodec_data, mut id: i32, mut disable_master: bool) -> i32 {
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut dai_drv: *mut hwep_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_dai_driver);
    let mut state: *mut btfmcodec_state_machine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_state_machine);
    let mut shutdown_req: btm_master_shutdown_req = core::mem::zeroed::<btm_master_shutdown_req>();
    let mut rsp_wait_q: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut status: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hwep_info = (*(__loc_btfmcodec)).hwep_info;
                __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
                dai_drv = ((btfmcodec_get_dai_drvdata(hwep_info)) as *mut hwep_dai_driver);
                state = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
                rsp_wait_q = (((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset(((2 as i32)) as isize))) as *mut wait_queue_head);
                status = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8);
                ret = (0 as i32);
                if ((((btfmcodec_get_current_transport(state)) == ((((2 as i32)) as u32)))) && ((((disable_master) as i32)) != 0)) {
                    {
                        if ((((log_lvl) as i32)) >= ((4 as i32))) {
                            { {
}
_printk(((b"\x013%s: sending master shutdown request..\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_shutdown\0".as_ptr()) as *const u8)) };
                        } else {
                            (0 as i32);
                        }
                    }
                    core::ptr::write_unaligned(((&raw mut (shutdown_req).opcode)) as *mut u32, (((1342177284 as i32)) as u32));
                    core::ptr::write_unaligned(((&raw mut (shutdown_req).len)) as *mut u32, (((1 as i32)) as u32));
                    core::ptr::write_unaligned(((&raw mut (shutdown_req).stream_id)) as *mut u8, ((id) as u8));
                    (*(status)) = (0 as u8);
                    btfmcodec_dev_enqueue_pkt(__loc_btfmcodec_dev, (((((&raw mut (shutdown_req))) as *mut btm_master_shutdown_req)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (shutdown_req).len)) as *const u32)).wrapping_add((((8 as i32)) as u32)))) as i32));
                    ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                    if ((ret) == ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: failed to recevie response from BTADV audio Manager\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_shutdown\0".as_ptr()) as *const u8)) };
                    } else {
                        if (((((*(status))) as i32)) == ((1 as i32))) {
                            ret = (0 as i32);
                        } else {
                            if (((((((*(status))) as i32)) == ((2 as i32)))) || ((((((*(status))) as i32)) == ((3 as i32))))) {
                                ret = ((1 as i32)).wrapping_neg();
                            }
                        }
                    }
                } else {
                    if (!(disable_master)) {
                        { {
}
_printk(((b"\x014%s: Not sending master shutdown request as graph might have closed\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_shutdown\0".as_ptr()) as *const u8)) };
                    } else {
                        { {
}
_printk(((b"\x014%s: Not sending master shutdown request as state is:%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_shutdown\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state))) };
                    }
                }
                if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_shutdown).is_some())) {
                    (((*((*(dai_drv)).dai_ops)).hwep_shutdown).unwrap_unchecked())((((*(__loc_btfmcodec)).hwep_info) as *mut core::ffi::c_void), id);
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_wq_hwep_shutdown(mut work: *mut work_struct) {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((320 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut btfmcodec_char_device) };
    let mut __loc_btfmcodec: *mut btfmcodec_data = (((*(__loc_btfmcodec_dev)).btfmcodec) as *mut btfmcodec_data);
    let mut head: *mut list_head = (((&raw mut (*(__loc_btfmcodec)).config_head)) as *mut list_head);
    let mut hwep_configs: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    let mut tmp: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut idx: i32 = (4 as i32);
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s:  starting shutdown\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_shutdown\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x016%s:  starting shutdown\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_shutdown\0".as_ptr()) as *const u8)) };
        }
    }
    {
        { { let __v: *mut hwep_configurations = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(hwep_configs)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut hwep_configurations = tmp; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(tmp)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(hwep_configs)).dai_list)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                    { {
}
_printk(((b"\x013%s: shuting down dai id:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_shutdown\0".as_ptr()) as *const u8), (((*(hwep_configs)).stream_id) as i32)) };
                } else {
                    { {
}
_printk(((b"\x016%s: shuting down dai id:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_shutdown\0".as_ptr()) as *const u8), (((*(hwep_configs)).stream_id) as i32)) };
                }
            }
            ret = btfmcodec_hwep_shutdown(__loc_btfmcodec, (((*(hwep_configs)).stream_id) as i32), ((1 as i32)) != 0);
            (*(hwep_configs)).is_port_opened = (0 as u8);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: failed to shutdown master with id %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_shutdown\0".as_ptr()) as *const u8), (((*(hwep_configs)).stream_id) as i32)) };
                break '__kf_loop_1;
            }
        }
    }
    if ((ret) < ((0 as i32))) {
        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
    } else {
        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((1 as i32)) as u8);
    }
    __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 304
unsafe extern "C" fn btfmcodec_delete_configs(mut __loc_btfmcodec: *mut btfmcodec_data, mut id: u8) -> i32 {
    let mut head: *mut list_head = (((&raw mut (*(__loc_btfmcodec)).config_head)) as *mut list_head);
    let mut hwep_configs: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    let mut tmp: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    {
        { { let __v: *mut hwep_configurations = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(hwep_configs)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut hwep_configurations = tmp; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(tmp)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(hwep_configs)).dai_list)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(hwep_configs)).stream_id) as i32)) == (((id) as i32))) {
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: deleting configs with id %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_delete_configs\0".as_ptr()) as *const u8), ((id) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: deleting configs with id %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_delete_configs\0".as_ptr()) as *const u8), ((id) as i32)) };
                    }
                }
                list_del((((&raw mut (*(hwep_configs)).dai_list)) as *mut list_head));
                ret = (1 as i32);
                break '__kf_loop_1;
            }
        }
    }
    return ret;
}

// source line 322
unsafe extern "C" fn btfmcodec_dai_shutdown(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) {
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata((*(dai)).component)) as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: dai->name: %s, dai->id: %d, dai->rate: %u\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8), (*(dai)).name, (*(dai)).id, snd_soc_dai_get_symmetric_rate(dai)) };
        } else {
            (0 as i32);
        }
    }
    if ((btfmcodec_get_current_transport(state)) == ((0 as u32))) {
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: %s not allowing shutdown as state is IDLE\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x016%s: %s not allowing shutdown as state is IDLE\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    if ((((((btfmcodec_get_current_transport(state)) == ((((3 as i32)) as u32)))) && (((btfmcodec_get_prev_transport(state)) == ((((2 as i32)) as u32)))))) || (((((btfmcodec_get_current_transport(state)) == ((((1 as i32)) as u32)))) && (((btfmcodec_get_prev_transport(state)) == ((((4 as i32)) as u32))))))) {
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: %s: Informing port closure to upper layers\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x016%s: %s: Informing port closure to upper layers\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8)) };
            }
        }
        btfmcodec_port_state_notify((0 as u8));
    }
    if ((((btfmcodec_get_current_transport(state)) == ((((3 as i32)) as u32)))) && (((btfmcodec_get_prev_transport(state)) == ((((2 as i32)) as u32))))) {
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: %s: closing these ports as graph stopped when CIS is active\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x016%s: %s: closing these ports as graph stopped when CIS is active\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8)) };
            }
        }
        btfmcodec_hwep_shutdown(__loc_btfmcodec, (*(dai)).id, ((0 as i32)) != 0);
        btfmcodec_delete_configs(__loc_btfmcodec, (((*(dai)).id) as u8));
        if (!(btfmcodec_is_valid_cache_avb(__loc_btfmcodec))) {
            btfmcodec_set_current_state(state, (0 as u32));
        }
        return;
    }
    if ((((((btfmcodec_get_current_transport(state)) != ((0 as u32)))) && (((btfmcodec_get_current_transport(state)) != ((((2 as i32)) as u32)))))) || (((((btfmcodec_get_current_transport(state)) == ((((3 as i32)) as u32)))) && (((btfmcodec_get_prev_transport(state)) != ((((2 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x014%s: Allowing cache retention in current state:%s, prev state: %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state)), coverttostring(btfmcodec_get_prev_transport(state))) };
        return;
    } else {
        btfmcodec_hwep_shutdown(__loc_btfmcodec, (*(dai)).id, ((0 as i32)) != 0);
        btfmcodec_delete_configs(__loc_btfmcodec, (((*(dai)).id) as u8));
        if (!(btfmcodec_is_valid_cache_avb(__loc_btfmcodec))) {
            btfmcodec_set_current_state(state, (0 as u32));
        } else {
            { {
}
_printk(((b"\x014%s: valid stream id is available not updating state\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_shutdown\0".as_ptr()) as *const u8)) };
            btfmcodec_set_current_state(state, (((2 as i32)) as u32));
        }
    }
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_hwep_hw_params(mut __loc_btfmcodec: *mut btfmcodec_data, mut bps: u32, mut direction: u32, mut __loc_num_channels: u8) -> i32 {
    let mut hwep_info: *mut hwep_data = (*(__loc_btfmcodec)).hwep_info;
    let mut dai_drv: *mut hwep_dai_driver = ((btfmcodec_get_dai_drvdata(hwep_info)) as *mut hwep_dai_driver);
    if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_hw_params).is_some())) {
        return (((*((*(dai_drv)).dai_ops)).hwep_hw_params).unwrap_unchecked())((((*(__loc_btfmcodec)).hwep_info) as *mut core::ffi::c_void), bps, direction, __loc_num_channels);
    } else {
        return ((1 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 392
unsafe extern "C" fn btfmcodec_dai_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params, mut dai: *mut snd_soc_dai) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata((*(dai)).component)) as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    let mut direction: u32 = (((*(substream)).stream) as u32);
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: dai->name = %s DAI-ID %x rate %d bps %d num_ch %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_hw_params\0".as_ptr()) as *const u8), (*(dai)).name, (*(dai)).id, params_rate(((params) as *const snd_pcm_hw_params)), params_width(((params) as *const snd_pcm_hw_params)), params_channels(((params) as *const snd_pcm_hw_params))) };
        } else {
            (0 as i32);
        }
    }
    bits_per_second = ((params_width(((params) as *const snd_pcm_hw_params))) as u32);
    num_channels = ((params_channels(((params) as *const snd_pcm_hw_params))) as u8);
    if ((((btfmcodec_get_current_transport(state)) != ((0 as u32)))) && (((btfmcodec_get_current_transport(state)) != ((((2 as i32)) as u32))))) {
        { {
}
_printk(((b"\x014%s: caching bps and num_channels as state is :%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_hw_params\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state))) };
    } else {
        return btfmcodec_hwep_hw_params(__loc_btfmcodec, bits_per_second, direction, num_channels);
    }
    return (0 as i32);
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_is_valid_cache_avb(mut __loc_btfmcodec: *mut btfmcodec_data) -> bool {
    let mut head: *mut list_head = (((&raw mut (*(__loc_btfmcodec)).config_head)) as *mut list_head);
    let mut hwep_configs: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    let mut tmp: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    let mut cache_avb: bool = ((0 as i32)) != 0;
    {
        { { let __v: *mut hwep_configurations = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(hwep_configs)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut hwep_configurations = tmp; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(tmp)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(hwep_configs)).dai_list)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_1; }
            cache_avb = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    return cache_avb;
}

// source line 432
unsafe extern "C" fn btfmcodec_check_and_cache_configs(mut __loc_btfmcodec: *mut btfmcodec_data, mut sampling_rate: u32, mut direction: u32, mut id: i32, mut codectype: u8) -> i32 {
    let mut head: *mut list_head = (((&raw mut (*(__loc_btfmcodec)).config_head)) as *mut list_head);
    let mut hwep_configs: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    let mut tmp: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    {
        { { let __v: *mut hwep_configurations = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(hwep_configs)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut hwep_configurations = tmp; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(tmp)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(hwep_configs)).dai_list)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(hwep_configs)).stream_id) as i32)) == (id)) {
                { {
}
_printk(((b"\x014%s: previous entry for %d is already available\n\0".as_ptr()) as *const u8), ((b"btfmcodec_check_and_cache_configs\0".as_ptr()) as *const u8), id) };
                list_del((((&raw mut (*(hwep_configs)).dai_list)) as *mut list_head));
            }
        }
    }
    hwep_configs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hwep_configurations);
    if (!(!(hwep_configs).is_null())) {
        { {
}
_printk(((b"\x013%s: failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"btfmcodec_check_and_cache_configs\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    (*(hwep_configs)).stream_id = ((id) as u8);
    (*(hwep_configs)).sample_rate = sampling_rate;
    (*(hwep_configs)).bit_width = ((bits_per_second) as u8);
    (*(hwep_configs)).codectype = codectype;
    (*(hwep_configs)).direction = direction;
    (*(hwep_configs)).num_channels = num_channels;
    list_add((((&raw mut (*(hwep_configs)).dai_list)) as *mut list_head), head);
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: added dai id:%d to list with sampling_rate :%u, direction:%u\n\0".as_ptr()) as *const u8), ((b"btfmcodec_check_and_cache_configs\0".as_ptr()) as *const u8), id, sampling_rate, direction) };
        } else {
            { {
}
_printk(((b"\x016%s: added dai id:%d to list with sampling_rate :%u, direction:%u\n\0".as_ptr()) as *const u8), ((b"btfmcodec_check_and_cache_configs\0".as_ptr()) as *const u8), id, sampling_rate, direction) };
        }
    }
    return (1 as i32);
}

// source line 466
unsafe extern "C" fn btfmcodec_configure_master(mut __loc_btfmcodec: *mut btfmcodec_data, mut id: u8) -> i32 {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    let mut hwep_configs: master_hwep_configurations = core::mem::zeroed::<master_hwep_configurations>();
    let mut config_req: btm_master_config_req = core::mem::zeroed::<btm_master_config_req>();
    let mut dai_drv: *mut hwep_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_dai_driver);
    let mut rsp_wait_q: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut status: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
                hwep_info = (*(__loc_btfmcodec)).hwep_info;
                dai_drv = ((btfmcodec_get_dai_drvdata(hwep_info)) as *mut hwep_dai_driver);
                rsp_wait_q = (((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset(((1 as i32)) as isize))) as *mut wait_queue_head);
                status = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8);
                ret = (0 as i32);
                if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_get_configs).is_some())) {
                    (((*((*(dai_drv)).dai_ops)).hwep_get_configs).unwrap_unchecked())((((*(__loc_btfmcodec)).hwep_info) as *mut core::ffi::c_void), (((((&raw mut (hwep_configs))) as *mut master_hwep_configurations)) as *mut core::ffi::c_void), id);
                } else {
                    { {
}
_printk(((b"\x013%s: No hwep_get_configs is set by hw ep driver\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8)) };
                    return ((1 as i32)).wrapping_neg();
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: framing packet for %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), ((id) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: framing packet for %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), ((id) as i32)) };
                    }
                }
                core::ptr::write_unaligned(((&raw mut (config_req).opcode)) as *mut u32, (((1342177282 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (config_req).len)) as *mut u32, (((13 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (config_req).stream_id)) as *mut u8, (hwep_configs).stream_id);
                core::ptr::write_unaligned(((&raw mut (config_req).device_id)) as *mut u32, (hwep_configs).device_id);
                core::ptr::write_unaligned(((&raw mut (config_req).sample_rate)) as *mut u32, (hwep_configs).sample_rate);
                core::ptr::write_unaligned(((&raw mut (config_req).bit_width)) as *mut u8, (hwep_configs).bit_width);
                core::ptr::write_unaligned(((&raw mut (config_req).num_channels)) as *mut u8, (hwep_configs).num_channels);
                core::ptr::write_unaligned(((&raw mut (config_req).channel_num)) as *mut u8, (hwep_configs).chan_num);
                core::ptr::write_unaligned(((&raw mut (config_req).codec_id)) as *mut u8, (hwep_configs).codectype);
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: ================================================\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.len :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (config_req).len)) as *const u32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.stream_id :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (config_req).stream_id)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.device_id :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (config_req).device_id)) as *const u32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.sample_rate :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (config_req).sample_rate)) as *const u32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.bit_width :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (config_req).bit_width)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.num_channels :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (config_req).num_channels)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.channel_num :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (config_req).channel_num)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.codec_id :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (config_req).codec_id)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: ================================================\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                (*(status)) = (0 as u8);
                btfmcodec_dev_enqueue_pkt(__loc_btfmcodec_dev, (((((&raw mut (config_req))) as *mut btm_master_config_req)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (config_req).len)) as *const u32)).wrapping_add((((8 as i32)) as u32)))) as i32));
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                if ((ret) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed to recevie response from BTADV audio Manager\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_master\0".as_ptr()) as *const u8)) };
                    ret = ((110 as i32)).wrapping_neg();
                } else {
                    if (((((*(status))) as i32)) == ((1 as i32))) {
                        return (0 as i32);
                    } else {
                        if (((((((*(status))) as i32)) == ((2 as i32)))) || ((((((*(status))) as i32)) == ((3 as i32))))) {
                            return ((1 as i32)).wrapping_neg();
                        }
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 528
unsafe extern "C" fn btfmcodec_configure_dma(mut __loc_btfmcodec: *mut btfmcodec_data, mut id: u8) -> i32 {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    let mut dma_config: hwep_dma_configurations = core::mem::zeroed::<hwep_dma_configurations>();
    let mut dma_config_req: btm_dma_config_req = core::mem::zeroed::<btm_dma_config_req>();
    let mut dai_drv: *mut hwep_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_dai_driver);
    let mut rsp_wait_q: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut status: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
                hwep_info = (*(__loc_btfmcodec)).hwep_info;
                dai_drv = ((btfmcodec_get_dai_drvdata(hwep_info)) as *mut hwep_dai_driver);
                rsp_wait_q = (((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset(((6 as i32)) as isize))) as *mut wait_queue_head);
                status = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as *mut u8);
                ret = (0 as i32);
                if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_get_configs).is_some())) {
                    (((*((*(dai_drv)).dai_ops)).hwep_get_configs).unwrap_unchecked())((((*(__loc_btfmcodec)).hwep_info) as *mut core::ffi::c_void), (((((&raw mut (dma_config))) as *mut hwep_dma_configurations)) as *mut core::ffi::c_void), id);
                } else {
                    { {
}
_printk(((b"\x013%s: No hwep_get_configs is set by hw ep driver\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8)) };
                    return ((1 as i32)).wrapping_neg();
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: framing packet for %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), ((id) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: framing packet for %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), ((id) as i32)) };
                    }
                }
                core::ptr::write_unaligned(((&raw mut (dma_config_req).opcode)) as *mut u32, (((1476395014 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (dma_config_req).len)) as *mut u32, (((11 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (dma_config_req).stream_id)) as *mut u8, (dma_config).stream_id);
                core::ptr::write_unaligned(((&raw mut (dma_config_req).sample_rate)) as *mut u32, (dma_config).sample_rate);
                core::ptr::write_unaligned(((&raw mut (dma_config_req).bit_width)) as *mut u8, (dma_config).bit_width);
                core::ptr::write_unaligned(((&raw mut (dma_config_req).num_channels)) as *mut u8, (dma_config).num_channels);
                core::ptr::write_unaligned(((&raw mut (dma_config_req).codec_id)) as *mut u8, (dma_config).codectype);
                core::ptr::write_unaligned(((&raw mut (dma_config_req).lpaif)) as *mut u8, (dma_config).lpaif);
                core::ptr::write_unaligned(((&raw mut (dma_config_req).inf_index)) as *mut u8, (dma_config).inf_index);
                core::ptr::write_unaligned(((&raw mut (dma_config_req).active_channel_mask)) as *mut u8, (dma_config).active_channel_mask);
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: ================================================\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.len :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (dma_config_req).len)) as *const u32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.stream_id :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (dma_config_req).stream_id)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.sample_rate :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (dma_config_req).sample_rate)) as *const u32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.bit_width :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (dma_config_req).bit_width)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.num_channels :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (dma_config_req).num_channels)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.codec_id :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (dma_config_req).codec_id)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.lpaif :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (dma_config_req).lpaif)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.inf_index :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (dma_config_req).inf_index)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: dma_config_req.active_channel_mask :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (dma_config_req).active_channel_mask)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: ================================================\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                (*(status)) = (0 as u8);
                btfmcodec_dev_enqueue_pkt(__loc_btfmcodec_dev, (((((&raw mut (dma_config_req))) as *mut btm_dma_config_req)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (dma_config_req).len)) as *const u32)).wrapping_add((((8 as i32)) as u32)))) as i32));
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                if ((ret) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed to recevie response from BTADV audio Manager\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_dma\0".as_ptr()) as *const u8)) };
                    ret = ((110 as i32)).wrapping_neg();
                } else {
                    if (((((*(status))) as i32)) == ((1 as i32))) {
                        return (0 as i32);
                    } else {
                        if (((((((*(status))) as i32)) == ((2 as i32)))) || ((((((*(status))) as i32)) == ((3 as i32))))) {
                            return ((1 as i32)).wrapping_neg();
                        }
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 595
unsafe extern "C" fn btfmcodec_configure_i2s(mut __loc_btfmcodec: *mut btfmcodec_data, mut id: u8) -> i32 {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    let mut i2s_config: hwep_i2s_configurations = core::mem::zeroed::<hwep_i2s_configurations>();
    let mut i2s_config_req: btm_i2s_config_req = core::mem::zeroed::<btm_i2s_config_req>();
    let mut dai_drv: *mut hwep_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_dai_driver);
    let mut rsp_wait_q: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut status: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
                hwep_info = (*(__loc_btfmcodec)).hwep_info;
                dai_drv = ((btfmcodec_get_dai_drvdata(hwep_info)) as *mut hwep_dai_driver);
                rsp_wait_q = (((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset(((8 as i32)) as isize))) as *mut wait_queue_head);
                status = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8);
                ret = (0 as i32);
                if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_get_configs).is_some())) {
                    (((*((*(dai_drv)).dai_ops)).hwep_get_configs).unwrap_unchecked())((((*(__loc_btfmcodec)).hwep_info) as *mut core::ffi::c_void), (((((&raw mut (i2s_config))) as *mut hwep_i2s_configurations)) as *mut core::ffi::c_void), id);
                } else {
                    {
                        if ((((log_lvl) as i32)) >= ((4 as i32))) {
                            { {
}
_printk(((b"\x013%s: No hwep_get_configs is set by hw ep driver\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8)) };
                        } else {
                            (0 as i32);
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: framing packet for %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), ((id) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).opcode)) as *mut u32, (((1476395018 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).len)) as *mut u32, (((12 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).stream_id)) as *mut u8, (i2s_config).stream_id);
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).sample_rate)) as *mut u32, (i2s_config).sample_rate);
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).bit_width)) as *mut u8, (i2s_config).bit_width);
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).num_channels)) as *mut u8, (i2s_config).num_channels);
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).channel_mode)) as *mut u8, (i2s_config).channel_mode);
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).channel_mask)) as *mut u8, (i2s_config).channel_mask);
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).codec_id)) as *mut u8, (i2s_config).codec_id);
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).lpaif_type)) as *mut u8, (i2s_config).lpaif_type);
                core::ptr::write_unaligned(((&raw mut (i2s_config_req).intf_idx)) as *mut u8, (i2s_config).intf_idx);
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: ================================================\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.len          :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (i2s_config_req).len)) as *const u32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.stream_id    :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (i2s_config_req).stream_id)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.sample_rate  :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (i2s_config_req).sample_rate)) as *const u32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.bit_width    :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (i2s_config_req).bit_width)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.num_channels :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (i2s_config_req).num_channels)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.channel_mode :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (i2s_config_req).channel_mode)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.channel_mask :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (i2s_config_req).channel_mask)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.codec_id     :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (i2s_config_req).codec_id)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.lpaif_type   :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (i2s_config_req).lpaif_type)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: i2s_config_req.intf_idx     :%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (i2s_config_req).intf_idx)) as *const u8)) as i32)) };
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: ================================================\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                (*(status)) = (0 as u8);
                btfmcodec_dev_enqueue_pkt(__loc_btfmcodec_dev, (((((&raw mut (i2s_config_req))) as *mut btm_i2s_config_req)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (i2s_config_req).len)) as *const u32)).wrapping_add((((8 as i32)) as u32)))) as i32));
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                if ((ret) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed to recevie response from BTADV audio Manager\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_i2s\0".as_ptr()) as *const u8)) };
                    ret = ((110 as i32)).wrapping_neg();
                } else {
                    if (((((*(status))) as i32)) == ((1 as i32))) {
                        return (0 as i32);
                    } else {
                        if (((((((*(status))) as i32)) == ((2 as i32)))) || ((((((*(status))) as i32)) == ((3 as i32))))) {
                            return ((1 as i32)).wrapping_neg();
                        }
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_hwep_prepare(mut __loc_btfmcodec: *mut btfmcodec_data, mut sampling_rate: u32, mut direction: u32, mut id: i32, mut seamless: bool) -> i32 {
    let mut hwep_info: *mut hwep_data = (*(__loc_btfmcodec)).hwep_info;
    let mut dai_drv: *mut hwep_dai_driver = ((btfmcodec_get_dai_drvdata(hwep_info)) as *mut hwep_dai_driver);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    let mut ret: i32 = 0 as i32;
    if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_prepare).is_some())) {
        ret = (((*((*(dai_drv)).dai_ops)).hwep_prepare).unwrap_unchecked())(((hwep_info) as *mut core::ffi::c_void), sampling_rate, direction, id);
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: %s: hwep info %ld\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), (*(hwep_info)).flags) };
            } else {
                { {
}
_printk(((b"\x016%s: %s: hwep info %ld\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), (*(hwep_info)).flags) };
            }
        }
        if ((((ret) == ((0 as i32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            ret = btfmcodec_configure_master(__loc_btfmcodec, ((id) as u8));
            if ((ret) < ((0 as i32))) {
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: failed to configure master error %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ret) };
                    } else {
                        { {
}
_printk(((b"\x016%s: failed to configure master error %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ret) };
                    }
                }
            } else {
                if ((((seamless) as i32)) == ((0 as i32))) {
                    btfmcodec_set_current_state(state, (((2 as i32)) as u32));
                }
            }
        } else {
            if ((((ret) == ((0 as i32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                if ((id) == ((0 as i32))) {
                    return ret;
                }
                ret = btfmcodec_configure_dma(__loc_btfmcodec, ((id) as u8));
                if ((ret) < ((0 as i32))) {
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: failed to configure Codec DMA %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ret) };
                        } else {
                            { {
}
_printk(((b"\x016%s: failed to configure Codec DMA %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ret) };
                        }
                    }
                    if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_shutdown).is_some())) {
                        (((*((*(dai_drv)).dai_ops)).hwep_shutdown).unwrap_unchecked())(((hwep_info) as *mut core::ffi::c_void), id);
                    }
                } else {
                    if ((((seamless) as i32)) == ((0 as i32))) {
                        btfmcodec_set_current_state(state, (((2 as i32)) as u32));
                    }
                }
            } else {
                if ((((ret) == ((0 as i32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: %s: configuring I2S\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: %s: configuring I2S\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8)) };
                        }
                    }
                    ret = btfmcodec_configure_i2s(__loc_btfmcodec, ((id) as u8));
                    if ((ret) < ((0 as i32))) {
                        {
                            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                { {
}
_printk(((b"\x013%s: failed to configure Codec I2S %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ret) };
                            } else {
                                { {
}
_printk(((b"\x016%s: failed to configure Codec I2S %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8), ret) };
                            }
                        }
                        if (!(seamless)) {
                            btfmcodec_set_current_state(state, (0 as u32));
                        }
                    } else {
                        {
                            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                { {
}
_printk(((b"\x013%s: I2S configured successfully\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8)) };
                            } else {
                                { {
}
_printk(((b"\x016%s: I2S configured successfully\n\0".as_ptr()) as *const u8), ((b"btfmcodec_hwep_prepare\0".as_ptr()) as *const u8)) };
                            }
                        }
                        if (!(seamless)) {
                            btfmcodec_set_current_state(state, (((2 as i32)) as u32));
                        }
                    }
                }
            }
        }
    } else {
        return ((1 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 720
unsafe extern "C" fn btfmcodec_notify_usecase_start(mut __loc_btfmcodec: *mut btfmcodec_data, mut transport: u8, mut stream_id: u8) -> i32 {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut ind: btm_usecase_start_ind = core::mem::zeroed::<btm_usecase_start_ind>();
    let mut rsp_wait_q: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut status: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
                rsp_wait_q = (((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset(((7 as i32)) as isize))) as *mut wait_queue_head);
                status = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8);
                (*(status)) = (0 as u8);
                core::ptr::write_unaligned(((&raw mut (ind).opcode)) as *mut u32, (((1476395016 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (ind).len)) as *mut u32, (((2 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (ind).transport)) as *mut u8, transport);
                core::ptr::write_unaligned(((&raw mut (ind).stream_id)) as *mut u8, stream_id);
                ret = btfmcodec_dev_enqueue_pkt(__loc_btfmcodec_dev, (((((&raw mut (ind))) as *mut btm_usecase_start_ind)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (ind).len)) as *const u32)).wrapping_add((((8 as i32)) as u32)))) as i32));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: waiting for BTM_BTFMCODEC_USECASE_START_RSP\n\0".as_ptr()) as *const u8), ((b"btfmcodec_notify_usecase_start\0".as_ptr()) as *const u8)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: waiting for BTM_BTFMCODEC_USECASE_START_RSP\n\0".as_ptr()) as *const u8), ((b"btfmcodec_notify_usecase_start\0".as_ptr()) as *const u8)) };
                    }
                }
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                if ((ret) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed to recevie BTM_USECASE_START_IND_RSP\n\0".as_ptr()) as *const u8), ((b"btfmcodec_notify_usecase_start\0".as_ptr()) as *const u8)) };
                    ret = ((3 as i32)).wrapping_neg();
                } else {
                    if (((((*(status))) as i32)) == ((1 as i32))) {
                        ret = (0 as i32);
                    } else {
                        if (((((*(status))) as i32)) == ((2 as i32))) {
                            { {
}
_printk(((b"\x013%s: Rx BTM_USECASE_START_IND_RSP with failure status\n\0".as_ptr()) as *const u8), ((b"btfmcodec_notify_usecase_start\0".as_ptr()) as *const u8)) };
                            ret = ((1 as i32)).wrapping_neg();
                        } else {
                            if (((((*(status))) as i32)) == ((3 as i32))) {
                                { {
}
_printk(((b"\x013%s: client killed so moving further\n\0".as_ptr()) as *const u8), ((b"btfmcodec_notify_usecase_start\0".as_ptr()) as *const u8)) };
                                ret = ((1 as i32)).wrapping_neg();
                            }
                        }
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 762
unsafe extern "C" fn btfmcodec_dai_prepare(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata((*(dai)).component)) as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    let mut hwep_info: *mut hwep_data = (*(__loc_btfmcodec)).hwep_info;
    let mut dai_drv: *mut hwep_dai_driver = ((btfmcodec_get_dai_drvdata(hwep_info)) as *mut hwep_dai_driver);
    let mut codectype: *mut u8 = (*((*(dai_drv)).dai_ops)).hwep_codectype;
    let mut sampling_rate: u32 = snd_soc_dai_get_symmetric_rate(dai);
    let mut direction: u32 = (((*(substream)).stream) as u32);
    let mut id: i32 = (*(dai)).id;
    let mut ret: i32 = 0 as i32;
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: dai->name: %s, dai->id: %d, dai->rate: %d direction: %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_prepare\0".as_ptr()) as *const u8), (*(dai)).name, id, sampling_rate, direction) };
        } else {
            { {
}
_printk(((b"\x016%s: dai->name: %s, dai->id: %d, dai->rate: %d direction: %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_prepare\0".as_ptr()) as *const u8), (*(dai)).name, id, sampling_rate, direction) };
        }
    }
    ret = btfmcodec_check_and_cache_configs(__loc_btfmcodec, sampling_rate, direction, id, (*(codectype)));
    if ((((btfmcodec_get_current_transport(state)) != ((0 as u32)))) && (((btfmcodec_get_current_transport(state)) != ((((2 as i32)) as u32))))) {
        { {
}
_printk(((b"\x014%s: cached required info as state is:%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_prepare\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state))) };
        ret = btfmcodec_notify_usecase_start(__loc_btfmcodec, (((2 as i32)) as u8), ((id) as u8));
    } else {
        ret = btfmcodec_hwep_prepare(__loc_btfmcodec, sampling_rate, direction, id, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_hwep_set_channel_map(mut hwep_info: *mut core::ffi::c_void, mut tx_num: u32, mut tx_slot: *mut u32, mut rx_num: u32, mut rx_slot: *mut u32) -> i32 {
    let mut dai_drv: *mut hwep_dai_driver = ((btfmcodec_get_dai_drvdata(((hwep_info) as *mut hwep_data))) as *mut hwep_dai_driver);
    if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_set_channel_map).is_some())) {
        return (((*((*(dai_drv)).dai_ops)).hwep_set_channel_map).unwrap_unchecked())(hwep_info, tx_num, tx_slot, rx_num, rx_slot);
    } else {
        return ((1 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 814
unsafe extern "C" fn btfmcodec_dai_set_channel_map(mut dai: *mut snd_soc_dai, mut tx_num: u32, mut tx_slot: *const u32, mut rx_num: u32, mut rx_slot: *const u32) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata((*(dai)).component)) as *mut btfmcodec_data);
    let mut states: btfmcodec_state_machine = (*(__loc_btfmcodec)).states;
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: \n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_set_channel_map\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    if (((states).current_state) != ((0 as u32))) {
        { {
}
_printk(((b"\x014%s: Received probe when state is :%s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_set_channel_map\0".as_ptr()) as *const u8), coverttostring((states).current_state)) };
    } else {
        return btfmcodec_hwep_set_channel_map((((*(__loc_btfmcodec)).hwep_info) as *mut core::ffi::c_void), tx_num, ((tx_slot) as *mut u32), rx_num, ((rx_slot) as *mut u32));
    }
    return (0 as i32);
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_hwep_get_channel_map(mut hwep_info: *mut core::ffi::c_void, mut tx_num: *mut u32, mut tx_slot: *mut u32, mut rx_num: *mut u32, mut rx_slot: *mut u32, mut id: i32) -> i32 {
    let mut dai_drv: *mut hwep_dai_driver = ((btfmcodec_get_dai_drvdata(((hwep_info) as *mut hwep_data))) as *mut hwep_dai_driver);
    if ((((!(dai_drv).is_null()) && (!((*(dai_drv)).dai_ops).is_null()))) && (((*((*(dai_drv)).dai_ops)).hwep_get_channel_map).is_some())) {
        return (((*((*(dai_drv)).dai_ops)).hwep_get_channel_map).unwrap_unchecked())(hwep_info, tx_num, tx_slot, rx_num, rx_slot, id);
    } else {
        return ((1 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 851
unsafe extern "C" fn btfmcodec_dai_get_channel_map(mut dai: *const snd_soc_dai, mut tx_num: *mut u32, mut tx_slot: *mut u32, mut rx_num: *mut u32, mut rx_slot: *mut u32) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = ((snd_soc_component_get_drvdata((*(dai)).component)) as *mut btfmcodec_data);
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: \n\0".as_ptr()) as *const u8), ((b"btfmcodec_dai_get_channel_map\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    return btfmcodec_hwep_get_channel_map((((*(__loc_btfmcodec)).hwep_info) as *mut core::ffi::c_void), tx_num, tx_slot, rx_num, rx_slot, (*(dai)).id);
    return (0 as i32);
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_wq_hwep_configure(mut work: *mut work_struct) {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((384 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut btfmcodec_char_device) };
    let mut __loc_btfmcodec: *mut btfmcodec_data = (((*(__loc_btfmcodec_dev)).btfmcodec) as *mut btfmcodec_data);
    let mut head: *mut list_head = (((&raw mut (*(__loc_btfmcodec)).config_head)) as *mut list_head);
    let mut hwep_configs: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    let mut tmp: *mut hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_configurations);
    let mut ret: i32 = 0 as i32;
    let mut idx: i32 = (5 as i32);
    let mut sample_rate: u32 = 0 as u32;
    let mut direction: u32 = 0 as u32;
    let mut id: u8 = 0 as u8;
    let mut bit_width: u8 = 0 as u8;
    let mut codectype: u8 = 0 as u8;
    let mut __loc_num_channels: u8 = 0 as u8;
    {
        { { let __v: *mut hwep_configurations = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(hwep_configs)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut hwep_configurations = tmp; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(tmp)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(hwep_configs)).dai_list)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_1; }
            id = (*(hwep_configs)).stream_id;
            sample_rate = (*(hwep_configs)).sample_rate;
            bit_width = (*(hwep_configs)).bit_width;
            codectype = (*(hwep_configs)).codectype;
            direction = (*(hwep_configs)).direction;
            __loc_num_channels = (*(hwep_configs)).num_channels;
            {
                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                    { {
}
_printk(((b"\x013%s: configuring dai id:%d with sampling rate:%d bit_width:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_configure\0".as_ptr()) as *const u8), ((id) as i32), sample_rate, ((bit_width) as i32)) };
                } else {
                    { {
}
_printk(((b"\x016%s: configuring dai id:%d with sampling rate:%d bit_width:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_configure\0".as_ptr()) as *const u8), ((id) as i32), sample_rate, ((bit_width) as i32)) };
                }
            }
            ret = btfmcodec_hwep_startup(__loc_btfmcodec);
            if ((ret) >= ((0 as i32))) {
                ret = btfmcodec_hwep_hw_params(__loc_btfmcodec, ((bit_width) as u32), direction, __loc_num_channels);
            }
            if ((ret) >= ((0 as i32))) {
                ret = btfmcodec_hwep_prepare(__loc_btfmcodec, sample_rate, direction, ((id) as i32), ((1 as i32)) != 0);
            }
            if ((ret) < ((0 as i32))) {
                (*(hwep_configs)).is_port_opened = (((1 as i32)) as u8);
                { {
}
_printk(((b"\x013%s: failed to configure hwep %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_configure\0".as_ptr()) as *const u8), (((*(hwep_configs)).stream_id) as i32)) };
                break '__kf_loop_1;
            } else {
                (*(hwep_configs)).is_port_opened = (((1 as i32)) as u8);
            }
        }
    }
    if ((ret) < ((0 as i32))) {
        {
            { { let __v: *mut hwep_configurations = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(hwep_configs)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut hwep_configurations = tmp; hwep_configs = __v; __v }; { let __v: *mut hwep_configurations = { {
}
(((((((((*(tmp)).dai_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hwep_configurations) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(hwep_configs)).dai_list)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if ((*(hwep_configs)).is_port_opened) != 0 {
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: shuting down dai id:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_configure\0".as_ptr()) as *const u8), (((*(hwep_configs)).stream_id) as i32)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: shuting down dai id:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_configure\0".as_ptr()) as *const u8), (((*(hwep_configs)).stream_id) as i32)) };
                        }
                    }
                    ret = btfmcodec_hwep_shutdown(__loc_btfmcodec, (((*(hwep_configs)).stream_id) as i32), ((1 as i32)) != 0);
                    (*(hwep_configs)).is_port_opened = (0 as u8);
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: failed to shutdown master with id %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_hwep_configure\0".as_ptr()) as *const u8), (((*(hwep_configs)).stream_id) as i32)) };
                    }
                }
            }
        }
        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
    } else {
        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((1 as i32)) as u8);
    }
    __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 935
unsafe extern "C" fn btfmcodec_adsp_ssr_notify(mut nb: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((904 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut btfmcodec_data) };
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (*(__loc_btfmcodec)).btfmcodec_dev;
    let mut state_ind: btm_adsp_state_ind = core::mem::zeroed::<btm_adsp_state_ind>();
    match ((action) as i128) {
        2 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x014%s: LPASS SSR triggered\n\0".as_ptr()) as *const u8), ((b"btfmcodec_adsp_ssr_notify\0".as_ptr()) as *const u8)) };
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x014%s: LPASS SSR Completed\n\0".as_ptr()) as *const u8), ((b"btfmcodec_adsp_ssr_notify\0".as_ptr()) as *const u8)) };
                break '__kf_sw_1;
            }
        },
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x014%s: LPASS booted up after SSR\n\0".as_ptr()) as *const u8), ((b"btfmcodec_adsp_ssr_notify\0".as_ptr()) as *const u8)) };
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x014%s: LPASS booted up completely\n\0".as_ptr()) as *const u8), ((b"btfmcodec_adsp_ssr_notify\0".as_ptr()) as *const u8)) };
                core::ptr::write_unaligned(((&raw mut (state_ind).opcode)) as *mut u32, (((1476395011 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (state_ind).len)) as *mut u32, (((4 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (state_ind).action)) as *mut u32, ((action) as u32));
                btfmcodec_dev_enqueue_pkt(__loc_btfmcodec_dev, (((((&raw mut (state_ind))) as *mut btm_adsp_state_ind)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (state_ind).len)) as *const u32)).wrapping_add((((8 as i32)) as u32)))) as i32));
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x014%s: unhandled action id %lu\n\0".as_ptr()) as *const u8), ((b"btfmcodec_adsp_ssr_notify\0".as_ptr()) as *const u8), action) };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 969
unsafe extern "C" fn btfmcodec_port_state_notify(mut port_state: u8) -> i32 {
    let mut state_ind: btm_port_state_ind = core::mem::zeroed::<btm_port_state_ind>();
    let mut __loc_btfmcodec: *mut btfmcodec_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_data);
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    { {
}
_printk(((b"\x014%s: %s: port state = %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_port_state_notify\0".as_ptr()) as *const u8), ((b"btfmcodec_port_state_notify\0".as_ptr()) as *const u8), ((port_state) as i32)) };
    __loc_btfmcodec = btfm_get_btfmcodec();
    __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
    core::ptr::write_unaligned(((&raw mut (state_ind).opcode)) as *mut u32, (((1476395013 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (state_ind).len)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (state_ind).port_state)) as *mut u8, port_state);
    btfmcodec_dev_enqueue_pkt(__loc_btfmcodec_dev, (((((&raw mut (state_ind))) as *mut btm_port_state_ind)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (state_ind).len)) as *const u32)).wrapping_add((((8 as i32)) as u32)))) as i32));
    return (0 as i32);
}

// source line 986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_register_codec(mut hwep_info: *mut hwep_data) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_data);
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut dai_drv: *mut hwep_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_dai_driver);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    __loc_btfmcodec = btfm_get_btfmcodec();
    __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
    dev = (((&raw mut (*(__loc_btfmcodec)).dev)) as *mut device);
    (((*(__loc_btfmcodec)).notifier).nb).notifier_call = Some(btfmcodec_adsp_ssr_notify);
    ((*(__loc_btfmcodec)).notifier).notifier = qcom_register_ssr_notifier(((b"lpass\0".as_ptr()) as *const u8), (((&raw mut ((*(__loc_btfmcodec)).notifier).nb)) as *mut notifier_block));
    if __kforge_is_err(((((*(__loc_btfmcodec)).notifier).notifier) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((((*(__loc_btfmcodec)).notifier).notifier) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013%s: Failed to register SSR notification: %d\n\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    btfmcodec_dai_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((208u64)).wrapping_mul((((*(hwep_info)).num_dai) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((208u64)).wrapping_mul((((*(hwep_info)).num_dai) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut snd_soc_dai_driver);
    if (!(!(btfmcodec_dai_info).is_null())) {
        { {
}
_printk(((b"\x013%s: failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(hwep_info)).num_dai))) { break '__kf_loop_1; }
            dai_drv = (((((*(hwep_info)).dai_drv).wrapping_offset((i) as isize))) as *mut hwep_dai_driver);
            ((*(btfmcodec_dai_info).wrapping_offset((i) as isize))).name = (*(dai_drv)).dai_name;
            ((*(btfmcodec_dai_info).wrapping_offset((i) as isize))).id = (*(dai_drv)).id;
            ((*(btfmcodec_dai_info).wrapping_offset((i) as isize))).capture = (*(dai_drv)).capture;
            ((*(btfmcodec_dai_info).wrapping_offset((i) as isize))).playback = (*(dai_drv)).playback;
            ((*(btfmcodec_dai_info).wrapping_offset((i) as isize))).ops = (((((&raw mut (btfmcodec_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
        }
    }
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: Adding %d dai support to codec\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), (*(hwep_info)).num_dai) };
        } else {
            { {
}
_printk(((b"\x016%s: Adding %d dai support to codec\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), (*(hwep_info)).num_dai) };
        }
    }
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: slim bus driver name:%s\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), (*((*(dev)).driver)).name) };
        } else {
            { {
}
_printk(((b"\x016%s: slim bus driver name:%s\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), (*((*(dev)).driver)).name) };
        }
    }
    ret = snd_soc_register_component(dev, (((&raw const (btfmcodec_codec_component))) as *const snd_soc_component_driver), btfmcodec_dai_info, (*(hwep_info)).num_dai);
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: Dev node address: %p\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), dev) };
        } else {
            { {
}
_printk(((b"\x016%s: Dev node address: %p\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), dev) };
        }
    }
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: btfmcodec address :%p\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), __loc_btfmcodec) };
        } else {
            { {
}
_printk(((b"\x016%s: btfmcodec address :%p\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), __loc_btfmcodec) };
        }
    }
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: HWEPINFO address:%p\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), hwep_info) };
        } else {
            { {
}
_printk(((b"\x016%s: HWEPINFO address:%p\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), hwep_info) };
        }
    }
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: btfmcodec_dev INFO address:%p\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), (*(__loc_btfmcodec)).btfmcodec_dev) };
        } else {
            { {
}
_printk(((b"\x016%s: btfmcodec_dev INFO address:%p\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), (*(__loc_btfmcodec)).btfmcodec_dev) };
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_shutdown)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_shutdown)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_shutdown)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_shutdown)) as *mut work_struct))).func = Some(btfmcodec_wq_hwep_shutdown);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(__loc_btfmcodec_dev)).wq_prepare_bearer)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(__loc_btfmcodec_dev)).wq_prepare_bearer)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(__loc_btfmcodec_dev)).wq_prepare_bearer)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(__loc_btfmcodec_dev)).wq_prepare_bearer)) as *mut work_struct))).func = Some(btfmcodec_wq_prepare_bearer);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_configure)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_configure)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_configure)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_configure)) as *mut work_struct))).func = Some(btfmcodec_wq_hwep_configure);
        }
    }
    if isCpSupported() {
        if (!((strcmp((((((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) as *const u8), ((b"btfmslim\0".as_ptr()) as *const u8))) != 0)) {
            set_bit((0 as i64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *mut u64));
        } else {
            if (!((strcmp((((((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) as *const u8), ((b"btfmswr_slave\0".as_ptr()) as *const u8))) != 0)) {
                set_bit((((1 as i32)) as i64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *mut u64));
            } else {
                if (!((strcmp((((((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) as *const u8), ((b"btfmi2s_slave\0".as_ptr()) as *const u8))) != 0)) {
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *mut u64));
                }
            }
        }
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: %s: master %d dma codec %d i2s codec %d\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) }), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) }), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) })) };
            } else {
                { {
}
_printk(((b"\x016%s: %s: master %d dma codec %d i2s codec %d\n\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), ((b"btfm_register_codec\0".as_ptr()) as *const u8), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) }), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) }), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) })) };
            }
        }
    }
    return ret;
}

// source line 1051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_unregister_codec() {
    let mut __loc_btfmcodec: *mut btfmcodec_data = btfm_get_btfmcodec();
    snd_soc_unregister_component_by_driver((((&raw mut (*(__loc_btfmcodec)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
}

