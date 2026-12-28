// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_platform
// Source: qcom/opensource/video-driver/driver/platform/common/src/msm_vidc_platform.c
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
    pub static mut vpe_csc_custom_matrix_coeff: [u32; 9] = unsafe { { let mut __init: [u32; 9] = core::mem::zeroed();
__init[0] = (((440 as i32)) as u32);
__init[1] = (((8140 as i32)) as u32);
__init[2] = (((8098 as i32)) as u32);
__init[3] = (0 as u32);
__init[4] = (((460 as i32)) as u32);
__init[5] = (((52 as i32)) as u32);
__init[6] = (0 as u32);
__init[7] = (((34 as i32)) as u32);
__init[8] = (((463 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut vpe_csc_custom_bias_coeff: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((53 as i32)) as u32);
__init[1] = (0 as u32);
__init[2] = (((4 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut vpe_csc_custom_limit_coeff: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((16 as i32)) as u32);
__init[1] = (((235 as i32)) as u32);
__init[2] = (((16 as i32)) as u32);
__init[3] = (((240 as i32)) as u32);
__init[4] = (((16 as i32)) as u32);
__init[5] = (((240 as i32)) as u32);
__init } };
    pub static mut msm_v4l2_file_operations: v4l2_file_operations = unsafe { { let mut __init: v4l2_file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(msm_v4l2_open);
__init.release = Some(msm_v4l2_close);
__init.unlocked_ioctl = Some(video_ioctl2);
__init.poll = Some(msm_v4l2_poll);
__init } };
    pub static mut msm_v4l2_ioctl_ops_enc: v4l2_ioctl_ops = unsafe { { let mut __init: v4l2_ioctl_ops = core::mem::zeroed();
__init.vidioc_querycap = Some(msm_v4l2_querycap);
__init.vidioc_enum_fmt_vid_cap = Some(msm_v4l2_enum_fmt);
__init.vidioc_enum_fmt_vid_out = Some(msm_v4l2_enum_fmt);
__init.vidioc_enum_fmt_meta_cap = Some(msm_v4l2_enum_fmt);
__init.vidioc_enum_fmt_meta_out = Some(msm_v4l2_enum_fmt);
__init.vidioc_enum_framesizes = Some(msm_v4l2_enum_framesizes);
__init.vidioc_enum_frameintervals = Some(msm_v4l2_enum_frameintervals);
__init.vidioc_try_fmt_vid_cap_mplane = Some(msm_v4l2_try_fmt);
__init.vidioc_try_fmt_vid_out_mplane = Some(msm_v4l2_try_fmt);
__init.vidioc_try_fmt_meta_cap = Some(msm_v4l2_try_fmt);
__init.vidioc_try_fmt_meta_out = Some(msm_v4l2_try_fmt);
__init.vidioc_s_fmt_vid_cap = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_vid_out = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_vid_cap_mplane = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_vid_out_mplane = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_meta_out = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_meta_cap = Some(msm_v4l2_s_fmt);
__init.vidioc_g_fmt_vid_cap = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_vid_out = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_vid_cap_mplane = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_vid_out_mplane = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_meta_out = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_meta_cap = Some(msm_v4l2_g_fmt);
__init.vidioc_g_selection = Some(msm_v4l2_g_selection);
__init.vidioc_s_selection = Some(msm_v4l2_s_selection);
__init.vidioc_s_parm = Some(msm_v4l2_s_parm);
__init.vidioc_g_parm = Some(msm_v4l2_g_parm);
__init.vidioc_reqbufs = Some(msm_v4l2_reqbufs);
__init.vidioc_querybuf = Some(msm_v4l2_querybuf);
__init.vidioc_create_bufs = Some(msm_v4l2_create_bufs);
__init.vidioc_prepare_buf = Some(msm_v4l2_prepare_buf);
__init.vidioc_qbuf = Some(msm_v4l2_qbuf);
__init.vidioc_dqbuf = Some(msm_v4l2_dqbuf);
__init.vidioc_streamon = Some(msm_v4l2_streamon);
__init.vidioc_streamoff = Some(msm_v4l2_streamoff);
__init.vidioc_querymenu = Some(msm_v4l2_querymenu);
__init.vidioc_subscribe_event = Some(msm_v4l2_subscribe_event);
__init.vidioc_unsubscribe_event = Some(msm_v4l2_unsubscribe_event);
__init.vidioc_try_encoder_cmd = Some(msm_v4l2_try_encoder_cmd);
__init.vidioc_encoder_cmd = Some(msm_v4l2_encoder_cmd);
__init } };
    pub static mut msm_v4l2_ioctl_ops_dec: v4l2_ioctl_ops = unsafe { { let mut __init: v4l2_ioctl_ops = core::mem::zeroed();
__init.vidioc_querycap = Some(msm_v4l2_querycap);
__init.vidioc_enum_fmt_vid_cap = Some(msm_v4l2_enum_fmt);
__init.vidioc_enum_fmt_vid_out = Some(msm_v4l2_enum_fmt);
__init.vidioc_enum_fmt_meta_cap = Some(msm_v4l2_enum_fmt);
__init.vidioc_enum_fmt_meta_out = Some(msm_v4l2_enum_fmt);
__init.vidioc_enum_framesizes = Some(msm_v4l2_enum_framesizes);
__init.vidioc_enum_frameintervals = Some(msm_v4l2_enum_frameintervals);
__init.vidioc_try_fmt_vid_cap_mplane = Some(msm_v4l2_try_fmt);
__init.vidioc_try_fmt_vid_out_mplane = Some(msm_v4l2_try_fmt);
__init.vidioc_try_fmt_meta_cap = Some(msm_v4l2_try_fmt);
__init.vidioc_try_fmt_meta_out = Some(msm_v4l2_try_fmt);
__init.vidioc_s_fmt_vid_cap = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_vid_out = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_vid_cap_mplane = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_vid_out_mplane = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_meta_out = Some(msm_v4l2_s_fmt);
__init.vidioc_s_fmt_meta_cap = Some(msm_v4l2_s_fmt);
__init.vidioc_g_fmt_vid_cap = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_vid_out = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_vid_cap_mplane = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_vid_out_mplane = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_meta_out = Some(msm_v4l2_g_fmt);
__init.vidioc_g_fmt_meta_cap = Some(msm_v4l2_g_fmt);
__init.vidioc_g_selection = Some(msm_v4l2_g_selection);
__init.vidioc_s_selection = Some(msm_v4l2_s_selection);
__init.vidioc_reqbufs = Some(msm_v4l2_reqbufs);
__init.vidioc_querybuf = Some(msm_v4l2_querybuf);
__init.vidioc_create_bufs = Some(msm_v4l2_create_bufs);
__init.vidioc_prepare_buf = Some(msm_v4l2_prepare_buf);
__init.vidioc_qbuf = Some(msm_v4l2_qbuf);
__init.vidioc_dqbuf = Some(msm_v4l2_dqbuf);
__init.vidioc_streamon = Some(msm_v4l2_streamon);
__init.vidioc_streamoff = Some(msm_v4l2_streamoff);
__init.vidioc_querymenu = Some(msm_v4l2_querymenu);
__init.vidioc_subscribe_event = Some(msm_v4l2_subscribe_event);
__init.vidioc_unsubscribe_event = Some(msm_v4l2_unsubscribe_event);
__init.vidioc_try_decoder_cmd = Some(msm_v4l2_try_decoder_cmd);
__init.vidioc_decoder_cmd = Some(msm_v4l2_decoder_cmd);
__init } };
    pub static mut msm_v4l2_ctrl_ops: v4l2_ctrl_ops = unsafe { { let mut __init: v4l2_ctrl_ops = core::mem::zeroed();
__init.s_ctrl = Some(msm_v4l2_op_s_ctrl);
__init.g_volatile_ctrl = Some(msm_v4l2_op_g_volatile_ctrl);
__init } };
    pub static mut msm_vb2_ops: vb2_ops = unsafe { { let mut __init: vb2_ops = core::mem::zeroed();
__init.queue_setup = Some(msm_vb2_queue_setup);
__init.start_streaming = Some(msm_vb2_start_streaming);
__init.buf_queue = Some(msm_vb2_buf_queue);
__init.stop_streaming = Some(msm_vb2_stop_streaming);
__init.buf_out_validate = Some(msm_vb2_buf_out_validate);
__init.buf_request_complete = Some(msm_vb2_request_complete);
__init } };
    pub static mut msm_vb2_mem_ops: vb2_mem_ops = unsafe { { let mut __init: vb2_mem_ops = core::mem::zeroed();
__init.alloc = Some(msm_vb2_alloc);
__init.put = Some(msm_vb2_put);
__init.mmap = Some(msm_vb2_mmap);
__init.attach_dmabuf = Some(msm_vb2_attach_dmabuf);
__init.detach_dmabuf = Some(msm_vb2_detach_dmabuf);
__init.map_dmabuf = Some(msm_vb2_map_dmabuf);
__init.unmap_dmabuf = Some(msm_vb2_unmap_dmabuf);
__init } };
    pub static mut msm_v4l2_media_ops: media_device_ops = unsafe { { let mut __init: media_device_ops = core::mem::zeroed();
__init.req_validate = Some(msm_v4l2_request_validate);
__init.req_queue = Some(msm_v4l2_request_queue);
__init } };
    pub static mut msm_v4l2_m2m_ops: v4l2_m2m_ops = unsafe { { let mut __init: v4l2_m2m_ops = core::mem::zeroed();
__init.device_run = Some(msm_v4l2_m2m_device_run);
__init.job_abort = Some(msm_v4l2_m2m_job_abort);
__init } };
    pub static compat_handle: [msm_vidc_compat_handle; 6] = unsafe { { let mut __init: [msm_vidc_compat_handle; 6] = core::mem::zeroed();
__init[0].compat = ((b"qcom,sm8750-vidc\0".as_ptr()) as *const u8);
__init[0].init_platform = Some(msm_vidc_init_platform_sun);
__init[0].init_iris = Some(msm_vidc_init_iris35);
__init[1].compat = ((b"qcom,sm8750-vidc-v2\0".as_ptr()) as *const u8);
__init[1].init_platform = Some(msm_vidc_init_platform_sun);
__init[1].init_iris = Some(msm_vidc_init_iris35);
__init[2].compat = ((b"qcom,sm8750-vidc-v3\0".as_ptr()) as *const u8);
__init[2].init_platform = Some(msm_vidc_init_platform_sun);
__init[2].init_iris = Some(msm_vidc_init_iris35);
__init[3].compat = ((b"qcom,tuna-vidc\0".as_ptr()) as *const u8);
__init[3].init_platform = Some(msm_vidc_init_platform_tuna);
__init[3].init_iris = Some(msm_vidc_init_iris33);
__init[4].compat = ((b"qcom,kera-vidc\0".as_ptr()) as *const u8);
__init[4].init_platform = Some(msm_vidc_init_platform_kera);
__init[4].init_iris = Some(msm_vidc_init_iris33);
__init[5].compat = ((b"qcom,kera-vidc-v2\0".as_ptr()) as *const u8);
__init[5].init_platform = Some(msm_vidc_init_platform_kera);
__init[5].init_iris = Some(msm_vidc_init_iris33);
__init } };
}
pub use __globals::vpe_csc_custom_matrix_coeff;
pub use __globals::vpe_csc_custom_bias_coeff;
pub use __globals::vpe_csc_custom_limit_coeff;
use __globals::msm_v4l2_file_operations;
use __globals::msm_v4l2_ioctl_ops_enc;
use __globals::msm_v4l2_ioctl_ops_dec;
use __globals::msm_v4l2_ctrl_ops;
use __globals::msm_vb2_ops;
use __globals::msm_vb2_mem_ops;
use __globals::msm_v4l2_media_ops;
use __globals::msm_v4l2_m2m_ops;
use __globals::compat_handle;

// source line 252
unsafe extern "C" fn msm_vidc_init_ops(mut core: *mut msm_vidc_core) -> i32 {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: initialize ops\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_ops\0".as_ptr()) as *const u8)) };
        }
    }
    (*(core)).v4l2_file_ops = (((&raw mut (msm_v4l2_file_operations))) as *mut v4l2_file_operations);
    (*(core)).v4l2_ioctl_ops_enc = (((&raw mut (msm_v4l2_ioctl_ops_enc))) as *mut v4l2_ioctl_ops);
    (*(core)).v4l2_ioctl_ops_dec = (((&raw mut (msm_v4l2_ioctl_ops_dec))) as *mut v4l2_ioctl_ops);
    (*(core)).v4l2_ctrl_ops = (((&raw mut (msm_v4l2_ctrl_ops))) as *mut v4l2_ctrl_ops);
    (*(core)).vb2_ops = (((&raw mut (msm_vb2_ops))) as *mut vb2_ops);
    (*(core)).vb2_mem_ops = (((&raw mut (msm_vb2_mem_ops))) as *mut vb2_mem_ops);
    (*(core)).media_device_ops = (((&raw mut (msm_v4l2_media_ops))) as *mut media_device_ops);
    (*(core)).v4l2_m2m_ops = (((&raw mut (msm_v4l2_m2m_ops))) as *mut v4l2_m2m_ops);
    (*(core)).mem_ops = get_mem_ops();
    if (!(!((*(core)).mem_ops).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid memory ops\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_ops\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).res_ops = get_resources_ops();
    if (!(!((*(core)).res_ops).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid resource ops\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_ops\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).fence_ops = get_dma_fence_ops();
    if (!(!((*(core)).fence_ops).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid dma fence ops\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_ops\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 282
unsafe extern "C" fn msm_vidc_init_platform_variant(mut core: *mut msm_vidc_core) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    dev = (((&raw mut (*((*(core)).pdev)).dev)) as *mut device);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_platform_variant\0".as_ptr()) as *const u8)) };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
            if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((*((((&raw const (compat_handle))) as *const msm_vidc_compat_handle)).wrapping_offset((i) as isize))).compat)) != 0 {
                rc = ((((*((((&raw const (compat_handle))) as *const msm_vidc_compat_handle)).wrapping_offset((i) as isize))).init_platform).unwrap_unchecked())(core);
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: (%s) init failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_platform_variant\0".as_ptr()) as *const u8), ((*((((&raw const (compat_handle))) as *const msm_vidc_compat_handle)).wrapping_offset((i) as isize))).compat, rc) };
                        }
                    }
                    return rc;
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u64)) == ((6 as u64))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Unsupported device: (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_platform_variant\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 313
unsafe extern "C" fn msm_vidc_init_vpu(mut core: *mut msm_vidc_core) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    dev = (((&raw mut (*((*(core)).pdev)).dev)) as *mut device);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
            if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((*((((&raw const (compat_handle))) as *const msm_vidc_compat_handle)).wrapping_offset((i) as isize))).compat)) != 0 {
                rc = ((((*((((&raw const (compat_handle))) as *const msm_vidc_compat_handle)).wrapping_offset((i) as isize))).init_iris).unwrap_unchecked())(core);
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: (%s) init failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_vpu\0".as_ptr()) as *const u8), ((*((((&raw const (compat_handle))) as *const msm_vidc_compat_handle)).wrapping_offset((i) as isize))).compat, rc) };
                        }
                    }
                    return rc;
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u64)) == ((6 as u64))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Unsupported device: (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_vpu\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_init_platform(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut platform: *mut msm_vidc_platform = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_platform);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_platform\0".as_ptr()) as *const u8)) };
        }
    }
    platform = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (512u64), (3264 as u32))) as *mut msm_vidc_platform);
    if (!(!(platform).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for platform\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_platform\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(core)).platform = platform;
    rc = msm_vidc_init_ops(core);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vidc_init_platform_variant(core);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vidc_init_vpu(core);
    return rc;
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_read_efuse(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: u32 = (0 as u32);
    let mut efuse: u32 = (0 as u32);
    let mut efuse_data_count: u32 = (0 as u32);
    let mut efuse_data: *mut msm_vidc_efuse_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_efuse_data);
    let mut platform_data: *mut msm_vidc_platform_data = (((&raw mut (*((*(core)).platform)).data)) as *mut msm_vidc_platform_data);
    efuse_data = (*(platform_data)).efuse_data;
    efuse_data_count = (*(platform_data)).efuse_data_size;
    if (!(!(efuse_data).is_null())) {
        return (0 as i32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (efuse_data_count))) { break '__kf_loop_1; }
            match ((((*(efuse_data).wrapping_offset((i) as isize))).purpose) as i128) {
                0 => '__kf_sw_2: {
                    base = devm_ioremap((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), ((((*(efuse_data).wrapping_offset((i) as isize))).start_address) as u64), ((((*(efuse_data).wrapping_offset((i) as isize))).size) as u64));
                    if (!(!(base).is_null())) {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: failed efuse: start %#x, size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((*(efuse_data).wrapping_offset((i) as isize))).start_address, ((*(efuse_data).wrapping_offset((i) as isize))).size) };
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    efuse = readl_relaxed(((base) as *const core::ffi::c_void));
                    (*(platform_data)).sku_version = ((((efuse) & (((*(efuse_data).wrapping_offset((i) as isize))).mask))) >> ((((*(efuse_data).wrapping_offset((i) as isize))).shift) as u32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            if ((*(platform_data)).sku_version) != 0 {
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: efuse 0x%x, platform version 0x%x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), efuse, (*(platform_data)).sku_version) };
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_cap_id(mut inst: *mut msm_vidc_inst, mut id: u32) -> u32 {
    let mut i: u32 = (((1 as i32)) as u32);
    let mut cap_id: u32 = (0 as u32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((i) as isize))).v4l2_id) == (id)) {
                cap_id = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((i) as isize))).cap_id;
                break '__kf_loop_1;
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        if !(((i) < ((((182 as i32)) as u32)))) { break '__kf_loop_1; }
    }
    return cap_id;
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_cap_value(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut adjusted_val: i64, mut func: *const u8) -> i32 {
    let mut prev_value: i64 = (0 as i64);
    prev_value = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value;
    if is_meta_cap(inst, cap_id) {
        if (((((adjusted_val) & ((((1 as i32)) as i64)))) != 0) && ((((adjusted_val) & ((((32 as i32)) as i64)))) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s cannot be enabled both statically and dynamically\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_update_cap_value\0".as_ptr()) as *const u8), cap_name(cap_id)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((((adjusted_val) & ((((1 as i32)) as i64)))) != 0) || ((((adjusted_val) & ((((32 as i32)) as i64)))) != 0)) {
            { let __lp = ((&raw mut ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value)) as *mut i64; let __old = *__lp; let __nv = (__old | (adjusted_val)); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value)) as *mut i64; let __old = *__lp; let __nv = (__old & ((!(adjusted_val)))); *__lp = __nv; __nv };
        }
    } else {
        ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value = adjusted_val;
    }
    if ((prev_value) != (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: updated database: name: %s, value: %#llx -> %#llx\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, cap_name(cap_id), prev_value, ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) };
            }
        }
    }
    return (0 as i32);
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_parent_available(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut check_parent: u32, mut func: *const u8) -> bool {
    let mut i: i32 = (0 as i32);
    let mut cap_child: u32 = 0 as u32;
    if (((!(is_valid_cap_id(cap_id)))) || ((!(is_valid_cap_id(check_parent))))) {
        return ((0 as i32)) != 0;
    }
    '__kf_loop_1: while ((((i) < ((25 as i32)))) && (((*((((&raw mut ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((check_parent) as isize))).children)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
        cap_child = (*((((&raw mut ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((check_parent) as isize))).children)) as *mut u32)).wrapping_offset((i) as isize));
        if ((cap_child) == (cap_id)) {
            return ((1 as i32)) != 0;
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: missing parent %s for %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, cap_name(check_parent), cap_name(cap_id)) };
        }
    }
    return ((0 as i32)) != 0;
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_parent_value(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut parent: u32, mut value: *mut i64, mut func: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_parent_available(inst, cap_id, parent, func) {
        match ((parent) as i128) {
            110 => '__kf_sw_1: {
                (*(value)) = (((*(inst)).hfi_rc_type) as i64);
                break '__kf_sw_1;
            },
            130 => '__kf_sw_1: {
                (*(value)) = (((*(inst)).hfi_layer_type) as i64);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                (*(value)) = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((parent) as isize))).value;
                break '__kf_sw_1;
            },
        }
    } else {
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_port_info(mut inst: *mut msm_vidc_inst, mut cap_id: u32) -> u32 {
    if (((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((4 as i32)) as u32)))) != 0) && ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((8 as i32)) as u32)))) != 0)) {
        if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
            return get_hfi_port(inst, (0 as u32));
        } else {
            return get_hfi_port(inst, (((1 as i32)) as u32));
        }
    }
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((4 as i32)) as u32)))) != 0 {
        return get_hfi_port(inst, (0 as u32));
    } else {
        if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((8 as i32)) as u32)))) != 0 {
            return get_hfi_port(inst, (((1 as i32)) as u32));
        } else {
            return (0 as u32);
        }
    }
    0 as u32
}

// source line 541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_v4l2_menu_to_hfi(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut value: *mut u32) -> i32 {
    '__lbl_set_default: {
        match ((cap_id) as i128) {
            41 => '__kf_sw_1: {
                match ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as i128) {
                    1 => '__kf_sw_2: {
                        (*(value)) = (((1 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    0 => '__kf_sw_2: {
                        (*(value)) = (0 as u32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        (*(value)) = (((1 as i32)) as u32);
                        break '__lbl_set_default;
                    },
                }
                return (0 as i32);
            },
            _ => '__kf_sw_1: {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: mapping not specified for ctrl_id: %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_v4l2_menu_to_hfi\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).v4l2_id) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            },
        }
    } // label: set_default
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid value %lld for ctrl id: %#x. Set default: %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_v4l2_menu_to_hfi\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value, ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).v4l2_id, (*(value))) };
        }
    }
    return (0 as i32);
    0 as i32
}

// source line 573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_v4l2_to_hfi_enum(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut value: *mut u32) -> i32 {
    '__lbl_set_default: {
        match ((cap_id) as i128) {
            110 => '__kf_sw_1: {
                (*(value)) = (*(inst)).hfi_rc_type;
                return (0 as i32);
            },
            58 | 138 | 139 | 140 | 67 => '__kf_sw_1: {
                (*(value)) = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
                return (0 as i32);
            },
            130 => '__kf_sw_1: {
                if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
                    match ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as i128) {
                        0 => '__kf_sw_2: {
                            (*(value)) = (((3 as i32)) as u32);
                            break '__kf_sw_2;
                        },
                        1 => '__kf_sw_2: {
                            (*(value)) = (((1 as i32)) as u32);
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            (*(value)) = (((1 as i32)) as u32);
                            break '__lbl_set_default;
                        },
                    }
                }
                return (0 as i32);
            },
            103 => '__kf_sw_1: {
                match ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as i128) {
                    0 => '__kf_sw_3: {
                        (*(value)) = (0 as u32);
                        break '__kf_sw_3;
                    },
                    90 => '__kf_sw_3: {
                        (*(value)) = (((1 as i32)) as u32);
                        break '__kf_sw_3;
                    },
                    180 => '__kf_sw_3: {
                        (*(value)) = (((2 as i32)) as u32);
                        break '__kf_sw_3;
                    },
                    270 => '__kf_sw_3: {
                        (*(value)) = (((3 as i32)) as u32);
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        (*(value)) = (0 as u32);
                        break '__lbl_set_default;
                    },
                }
                return (0 as i32);
            },
            145 => '__kf_sw_1: {
                if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
                    match ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as i128) {
                        1 => '__kf_sw_4: {
                            (*(value)) = (0 as u32);
                            break '__kf_sw_4;
                        },
                        0 => '__kf_sw_4: {
                            (*(value)) = (((1 as i32)) as u32);
                            break '__kf_sw_4;
                        },
                        2 => '__kf_sw_4: {
                            (*(value)) = (((2 as i32)) as u32);
                            break '__kf_sw_4;
                        },
                        _ => '__kf_sw_4: {
                            (*(value)) = (0 as u32);
                            break '__lbl_set_default;
                        },
                    }
                } else {
                    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
                        match ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as i128) {
                            0 => '__kf_sw_5: {
                                (*(value)) = (0 as u32);
                                break '__kf_sw_5;
                            },
                            1 => '__kf_sw_5: {
                                (*(value)) = (((1 as i32)) as u32);
                                break '__kf_sw_5;
                            },
                            2 => '__kf_sw_5: {
                                (*(value)) = (((2 as i32)) as u32);
                                break '__kf_sw_5;
                            },
                            _ => '__kf_sw_5: {
                                (*(value)) = (0 as u32);
                                break '__lbl_set_default;
                            },
                        }
                    }
                }
                return (0 as i32);
            },
            108 => '__kf_sw_1: {
                match ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as i128) {
                    3 => '__kf_sw_6: {
                        (*(value)) = (((4 as i32)) as u32);
                        break '__kf_sw_6;
                    },
                    _ => '__kf_sw_6: {
                        (*(value)) = (0 as u32);
                        break '__lbl_set_default;
                    },
                }
                return (0 as i32);
            },
            _ => '__kf_sw_1: {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: mapping not specified for ctrl_id: %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_v4l2_to_hfi_enum\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).v4l2_id) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            },
        }
    } // label: set_default
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid value %lld for ctrl id: %#x. Set default: %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_v4l2_to_hfi_enum\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value, ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).v4l2_id, (*(value))) };
        }
    }
    return (0 as i32);
    0 as i32
}

// source line 680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_packetize_control(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut payload_type: u32, mut hfi_val: *mut core::ffi::c_void, mut payload_size: u32, mut func: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut payload: u64 = (0 as u64);
    if ((((payload_size) as u64)) > ((4u64))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: payload size is more than u32 for cap[%d] %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, cap_id, cap_name(cap_id)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((payload_size) as u64)) == ((4u64))) {
        payload = (((*(((hfi_val) as *mut u32)))) as u64);
    } else {
        if ((((payload_size) as u64)) == ((1u64))) {
            payload = (((*(((hfi_val) as *mut u8)))) as u64);
        } else {
            if ((((payload_size) as u64)) == ((2u64))) {
                payload = (((*(((hfi_val) as *mut u16)))) as u64);
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: set cap: name: %24s, cap value: %#10llx, hfi: %#10llx\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), cap_name(cap_id), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value, payload) };
        }
    }
    rc = venus_hfi_session_property(inst, ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).hfi_id, (0 as u32), msm_vidc_get_port_info(inst, cap_id), payload_type, hfi_val, payload_size);
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to set cap[%d] %s to fw\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, cap_id, cap_name(cap_id)) };
            }
        }
        return rc;
    }
    return (0 as i32);
}

// source line 723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_entropy_mode(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut profile: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((41 as i32)) as isize))).value })) as i32);
    if (((*(inst)).codec) != ((((1 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: incorrect entry in database. fix the database\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_entropy_mode\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (msm_vidc_get_parent_value(inst, (((41 as i32)) as u32), (((58 as i32)) as u32), (((&raw mut (profile))) as *mut i64), ((b"msm_vidc_adjust_entropy_mode\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((profile) == ((0 as i64)))) || (((profile) == ((((1 as i32)) as i64))))) {
        adjusted_value = (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((41 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_entropy_mode\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_bitrate_mode(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut lossless: i32 = 0 as i32;
    let mut frame_rc: i32 = 0 as i32;
    let mut bitrate_mode: i32 = 0 as i32;
    let mut frame_skip: i32 = 0 as i32;
    let mut hfi_value: u32 = 0 as u32;
    '__lbl_update: {
        inst = ((instance) as *mut msm_vidc_inst);
        hfi_value = (0 as u32);
        bitrate_mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((110 as i32)) as isize))).value) as i32);
        lossless = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((111 as i32)) as isize))).value) as i32);
        frame_rc = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((113 as i32)) as isize))).value) as i32);
        frame_skip = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((112 as i32)) as isize))).value) as i32);
        if (((lossless) != 0) || ((((((msm_vidc_lossless_encode) as i32)) != 0) && ((((*(inst)).codec) == ((((2 as i32)) as u32))))))) {
            hfi_value = (((5 as i32)) as u32);
            break '__lbl_update;
        }
        if (((!((frame_rc) != 0))) && ((!(is_image_session(inst))))) {
            hfi_value = (((3 as i32)) as u32);
            break '__lbl_update;
        }
        if ((bitrate_mode) == ((0 as i32))) {
            hfi_value = (0 as u32);
        } else {
            if ((bitrate_mode) == ((1 as i32))) {
                if (frame_skip) != 0 {
                    hfi_value = (((4 as i32)) as u32);
                } else {
                    hfi_value = (((1 as i32)) as u32);
                }
            } else {
                if ((bitrate_mode) == ((2 as i32))) {
                    hfi_value = (((2 as i32)) as u32);
                }
            }
        }
    } // label: update
    (*(inst)).hfi_rc_type = hfi_value;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: hfi rc type: %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_bitrate_mode\0".as_ptr()) as *const u8), (*(inst)).hfi_rc_type) };
        }
    }
    return (0 as i32);
    0 as i32
}

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_profile(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut pix_fmt: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((58 as i32)) as u32), (((76 as i32)) as u32), (((&raw mut (pix_fmt))) as *mut i64), ((b"msm_vidc_adjust_profile\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((pix_fmt) == ((((8 as u32)) as i64)))) || (((pix_fmt) == ((((16 as u32)) as i64))))) {
        if is_image_session(inst) {
            adjusted_value = (3 as i32);
        } else {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) == ((((5 as i32)) as i64))) {
                adjusted_value = (5 as i32);
            } else {
                adjusted_value = (2 as i32);
            }
        }
    } else {
        if is_image_session(inst) {
            adjusted_value = (1 as i32);
        } else {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) == ((((4 as i32)) as i64))) {
                adjusted_value = (4 as i32);
            } else {
                adjusted_value = (0 as i32);
            }
        }
    }
    msm_vidc_update_cap_value(inst, (((58 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_profile\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 834
unsafe extern "C" fn msm_vidc_adjust_h264_level(mut inst: *mut msm_vidc_inst, mut frame_size: u64, mut samples_per_sec: u64, mut dpb_size: u64, mut target_bitrate: u64) -> i64 {
    static mut level_table: [h264_level_table; 20] = unsafe { { let mut __init: [h264_level_table; 20] = core::mem::zeroed();
__init[0].level = (0 as u64);
__init[0].max_mbsps = (((1485 as i32)) as u64);
__init[0].max_frame_size = (((99 as i32)) as u64);
__init[0].max_bit_rate = (((64 as i32)) as u64);
__init[0].max_dpb_mbs = (((396 as i32)) as u64);
__init[1].level = (((1 as i32)) as u64);
__init[1].max_mbsps = (((1485 as i32)) as u64);
__init[1].max_frame_size = (((99 as i32)) as u64);
__init[1].max_bit_rate = (((128 as i32)) as u64);
__init[1].max_dpb_mbs = (((396 as i32)) as u64);
__init[2].level = (((2 as i32)) as u64);
__init[2].max_mbsps = (((3000 as i32)) as u64);
__init[2].max_frame_size = (((396 as i32)) as u64);
__init[2].max_bit_rate = (((192 as i32)) as u64);
__init[2].max_dpb_mbs = (((900 as i32)) as u64);
__init[3].level = (((3 as i32)) as u64);
__init[3].max_mbsps = (((6000 as i32)) as u64);
__init[3].max_frame_size = (((396 as i32)) as u64);
__init[3].max_bit_rate = (((384 as i32)) as u64);
__init[3].max_dpb_mbs = (((2376 as i32)) as u64);
__init[4].level = (((4 as i32)) as u64);
__init[4].max_mbsps = (((11880 as i32)) as u64);
__init[4].max_frame_size = (((396 as i32)) as u64);
__init[4].max_bit_rate = (((768 as i32)) as u64);
__init[4].max_dpb_mbs = (((2376 as i32)) as u64);
__init[5].level = (((5 as i32)) as u64);
__init[5].max_mbsps = (((11880 as i32)) as u64);
__init[5].max_frame_size = (((396 as i32)) as u64);
__init[5].max_bit_rate = (((2000 as i32)) as u64);
__init[5].max_dpb_mbs = (((2376 as i32)) as u64);
__init[6].level = (((6 as i32)) as u64);
__init[6].max_mbsps = (((19800 as i32)) as u64);
__init[6].max_frame_size = (((792 as i32)) as u64);
__init[6].max_bit_rate = (((4000 as i32)) as u64);
__init[6].max_dpb_mbs = (((4752 as i32)) as u64);
__init[7].level = (((7 as i32)) as u64);
__init[7].max_mbsps = (((20250 as i32)) as u64);
__init[7].max_frame_size = (((1620 as i32)) as u64);
__init[7].max_bit_rate = (((4000 as i32)) as u64);
__init[7].max_dpb_mbs = (((8100 as i32)) as u64);
__init[8].level = (((8 as i32)) as u64);
__init[8].max_mbsps = (((40500 as i32)) as u64);
__init[8].max_frame_size = (((1620 as i32)) as u64);
__init[8].max_bit_rate = (((10000 as i32)) as u64);
__init[8].max_dpb_mbs = (((8100 as i32)) as u64);
__init[9].level = (((9 as i32)) as u64);
__init[9].max_mbsps = (((108000 as i32)) as u64);
__init[9].max_frame_size = (((3600 as i32)) as u64);
__init[9].max_bit_rate = (((14000 as i32)) as u64);
__init[9].max_dpb_mbs = (((18000 as i32)) as u64);
__init[10].level = (((10 as i32)) as u64);
__init[10].max_mbsps = (((216000 as i32)) as u64);
__init[10].max_frame_size = (((5120 as i32)) as u64);
__init[10].max_bit_rate = (((20000 as i32)) as u64);
__init[10].max_dpb_mbs = (((20480 as i32)) as u64);
__init[11].level = (((11 as i32)) as u64);
__init[11].max_mbsps = (((245760 as i32)) as u64);
__init[11].max_frame_size = (((8192 as i32)) as u64);
__init[11].max_bit_rate = (((20000 as i32)) as u64);
__init[11].max_dpb_mbs = (((32768 as i32)) as u64);
__init[12].level = (((12 as i32)) as u64);
__init[12].max_mbsps = (((245760 as i32)) as u64);
__init[12].max_frame_size = (((8192 as i32)) as u64);
__init[12].max_bit_rate = (((50000 as i32)) as u64);
__init[12].max_dpb_mbs = (((32768 as i32)) as u64);
__init[13].level = (((13 as i32)) as u64);
__init[13].max_mbsps = (((522240 as i32)) as u64);
__init[13].max_frame_size = (((8704 as i32)) as u64);
__init[13].max_bit_rate = (((50000 as i32)) as u64);
__init[13].max_dpb_mbs = (((34816 as i32)) as u64);
__init[14].level = (((14 as i32)) as u64);
__init[14].max_mbsps = (((589824 as i32)) as u64);
__init[14].max_frame_size = (((22080 as i32)) as u64);
__init[14].max_bit_rate = (((135000 as i32)) as u64);
__init[14].max_dpb_mbs = (((110400 as i32)) as u64);
__init[15].level = (((15 as i32)) as u64);
__init[15].max_mbsps = (((983040 as i32)) as u64);
__init[15].max_frame_size = (((36864 as i32)) as u64);
__init[15].max_bit_rate = (((240000 as i32)) as u64);
__init[15].max_dpb_mbs = (((184320 as i32)) as u64);
__init[16].level = (((16 as i32)) as u64);
__init[16].max_mbsps = (((2073600 as i32)) as u64);
__init[16].max_frame_size = (((36864 as i32)) as u64);
__init[16].max_bit_rate = (((240000 as i32)) as u64);
__init[16].max_dpb_mbs = (((184320 as i32)) as u64);
__init[17].level = (((17 as i32)) as u64);
__init[17].max_mbsps = (((4177920 as i32)) as u64);
__init[17].max_frame_size = (((139264 as i32)) as u64);
__init[17].max_bit_rate = (((240000 as i32)) as u64);
__init[17].max_dpb_mbs = (((696320 as i32)) as u64);
__init[18].level = (((18 as i32)) as u64);
__init[18].max_mbsps = (((8355840 as i32)) as u64);
__init[18].max_frame_size = (((139264 as i32)) as u64);
__init[18].max_bit_rate = (((480000 as i32)) as u64);
__init[18].max_dpb_mbs = (((696320 as i32)) as u64);
__init[19].level = (((19 as i32)) as u64);
__init[19].max_mbsps = (((16711680 as i32)) as u64);
__init[19].max_frame_size = (((139264 as i32)) as u64);
__init[19].max_bit_rate = (((800000 as i32)) as u64);
__init[19].max_dpb_mbs = (((696320 as i32)) as u64);
__init } };
    let mut level: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((138 as i32)) as isize))).value;
    let mut cnt: i32 = 0 as i32;
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u64)) < ((20 as u64)))) { break '__kf_loop_1; }
            if ((((((((frame_size) <= (((((*((((&raw mut (level_table))) as *mut h264_level_table)).wrapping_offset((cnt) as isize))).max_frame_size).wrapping_mul((((256 as i32)) as u64)))))) && (((target_bitrate) <= (((((*((((&raw mut (level_table))) as *mut h264_level_table)).wrapping_offset((cnt) as isize))).max_bit_rate).wrapping_mul((((1000 as i32)) as u64)))))))) && (((dpb_size) <= (((((*((((&raw mut (level_table))) as *mut h264_level_table)).wrapping_offset((cnt) as isize))).max_dpb_mbs).wrapping_mul((((256 as i32)) as u64)))))))) && (((samples_per_sec) <= (((((*((((&raw mut (level_table))) as *mut h264_level_table)).wrapping_offset((cnt) as isize))).max_mbsps).wrapping_mul((((256 as i32)) as u64))))))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((cnt) as u64)) == ((20 as u64))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed. size %llu, samples/sec %llu, bitrate %llu\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_h264_level\0".as_ptr()) as *const u8), frame_size, samples_per_sec, target_bitrate) };
            }
        }
        return level;
    }
    return ((((*((((&raw mut (level_table))) as *mut h264_level_table)).wrapping_offset((cnt) as isize))).level) as i64);
}

// source line 880
unsafe extern "C" fn msm_vidc_adjust_h265_level_tier(mut inst: *mut msm_vidc_inst, mut frame_size: u64, mut samples_per_sec: u64, mut target_bitrate: u64) -> i64 {
    static mut level_table: [h265_level_table; 13] = unsafe { { let mut __init: [h265_level_table; 13] = core::mem::zeroed();
__init[0].level = (0 as u64);
__init[0].max_mbsps = (((552960 as i32)) as u64);
__init[0].max_frame_size = (((36864 as i32)) as u64);
__init[0].max_br_main_tier = (((350 as i32)) as u64);
__init[0].max_br_high_tier = (((350 as i32)) as u64);
__init[1].level = (((1 as i32)) as u64);
__init[1].max_mbsps = (((3686400 as i32)) as u64);
__init[1].max_frame_size = (((122880 as i32)) as u64);
__init[1].max_br_main_tier = (((1500 as i32)) as u64);
__init[1].max_br_high_tier = (((1500 as i32)) as u64);
__init[2].level = (((2 as i32)) as u64);
__init[2].max_mbsps = (((7372800 as i32)) as u64);
__init[2].max_frame_size = (((245760 as i32)) as u64);
__init[2].max_br_main_tier = (((3000 as i32)) as u64);
__init[2].max_br_high_tier = (((3000 as i32)) as u64);
__init[3].level = (((3 as i32)) as u64);
__init[3].max_mbsps = (((16588800 as i32)) as u64);
__init[3].max_frame_size = (((552960 as i32)) as u64);
__init[3].max_br_main_tier = (((6000 as i32)) as u64);
__init[3].max_br_high_tier = (((6000 as i32)) as u64);
__init[4].level = (((4 as i32)) as u64);
__init[4].max_mbsps = (((33177600 as i32)) as u64);
__init[4].max_frame_size = (((983040 as i32)) as u64);
__init[4].max_br_main_tier = (((10000 as i32)) as u64);
__init[4].max_br_high_tier = (((10000 as i32)) as u64);
__init[5].level = (((5 as i32)) as u64);
__init[5].max_mbsps = (((66846720 as i32)) as u64);
__init[5].max_frame_size = (((2228224 as i32)) as u64);
__init[5].max_br_main_tier = (((12000 as i32)) as u64);
__init[5].max_br_high_tier = (((30000 as i32)) as u64);
__init[6].level = (((6 as i32)) as u64);
__init[6].max_mbsps = (((133693440 as i32)) as u64);
__init[6].max_frame_size = (((2228224 as i32)) as u64);
__init[6].max_br_main_tier = (((20000 as i32)) as u64);
__init[6].max_br_high_tier = (((50000 as i32)) as u64);
__init[7].level = (((7 as i32)) as u64);
__init[7].max_mbsps = (((267386880 as i32)) as u64);
__init[7].max_frame_size = (((8912896 as i32)) as u64);
__init[7].max_br_main_tier = (((25000 as i32)) as u64);
__init[7].max_br_high_tier = (((100000 as i32)) as u64);
__init[8].level = (((8 as i32)) as u64);
__init[8].max_mbsps = (((534773760 as i32)) as u64);
__init[8].max_frame_size = (((8912896 as i32)) as u64);
__init[8].max_br_main_tier = (((40000 as i32)) as u64);
__init[8].max_br_high_tier = (((160000 as i32)) as u64);
__init[9].level = (((9 as i32)) as u64);
__init[9].max_mbsps = (((1069547520 as i32)) as u64);
__init[9].max_frame_size = (((8912896 as i32)) as u64);
__init[9].max_br_main_tier = (((60000 as i32)) as u64);
__init[9].max_br_high_tier = (((240000 as i32)) as u64);
__init[10].level = (((10 as i32)) as u64);
__init[10].max_mbsps = (((1069547520 as i32)) as u64);
__init[10].max_frame_size = (((35651584 as i32)) as u64);
__init[10].max_br_main_tier = (((60000 as i32)) as u64);
__init[10].max_br_high_tier = (((240000 as i32)) as u64);
__init[11].level = (((11 as i32)) as u64);
__init[11].max_mbsps = (((2139095040 as i32)) as u64);
__init[11].max_frame_size = (((35651584 as i32)) as u64);
__init[11].max_br_main_tier = (((120000 as i32)) as u64);
__init[11].max_br_high_tier = (((480000 as i32)) as u64);
__init[12].level = (((12 as i32)) as u64);
__init[12].max_mbsps = (((4278190080 as i64)) as u64);
__init[12].max_frame_size = (((35651584 as i32)) as u64);
__init[12].max_br_main_tier = (((240000 as i32)) as u64);
__init[12].max_br_high_tier = (((800000 as i32)) as u64);
__init } };
    let mut level: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((138 as i32)) as isize))).value;
    let mut tier_value: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((139 as i32)) as isize))).value;
    let mut cnt: i32 = 0 as i32;
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u64)) < ((13 as u64)))) { break '__kf_loop_1; }
            if ((((frame_size) <= (((*((((&raw mut (level_table))) as *mut h265_level_table)).wrapping_offset((cnt) as isize))).max_frame_size))) && (((samples_per_sec) <= (((*((((&raw mut (level_table))) as *mut h265_level_table)).wrapping_offset((cnt) as isize))).max_mbsps)))) {
                if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((139 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
                    if ((((tier_value) == ((0 as i64)))) && (((target_bitrate) <= (((((*((((&raw mut (level_table))) as *mut h265_level_table)).wrapping_offset((cnt) as isize))).max_br_main_tier).wrapping_mul((((1000 as i32)) as u64))))))) {
                        break '__kf_loop_1;
                    } else {
                        if ((((tier_value) == ((((1 as i32)) as i64)))) && (((target_bitrate) <= (((((*((((&raw mut (level_table))) as *mut h265_level_table)).wrapping_offset((cnt) as isize))).max_br_high_tier).wrapping_mul((((1000 as i32)) as u64))))))) {
                            break '__kf_loop_1;
                        }
                    }
                } else {
                    if ((target_bitrate) <= (((((*((((&raw mut (level_table))) as *mut h265_level_table)).wrapping_offset((cnt) as isize))).max_br_main_tier).wrapping_mul((((1000 as i32)) as u64))))) {
                        tier_value = (0 as i64);
                        break '__kf_loop_1;
                    } else {
                        if ((target_bitrate) <= (((((*((((&raw mut (level_table))) as *mut h265_level_table)).wrapping_offset((cnt) as isize))).max_br_high_tier).wrapping_mul((((1000 as i32)) as u64))))) {
                            tier_value = (((1 as i32)) as i64);
                            break '__kf_loop_1;
                        }
                    }
                }
            }
        }
    }
    if ((((cnt) as u64)) == ((13 as u64))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed. size %llu, samples/sec %llu, bitrate %llu\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_h265_level_tier\0".as_ptr()) as *const u8), frame_size, samples_per_sec, target_bitrate) };
            }
        }
        return level;
    }
    msm_vidc_update_cap_value(inst, (((139 as i32)) as u32), tier_value, ((b"msm_vidc_adjust_h265_level_tier\0".as_ptr()) as *const u8));
    return ((((*((((&raw mut (level_table))) as *mut h265_level_table)).wrapping_offset((cnt) as isize))).level) as i64);
}

// source line 937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_level_tier(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    let mut frame_size: u64 = 0 as u64;
    let mut frame_rate: u64 = 0 as u64;
    let mut samples_per_sec: u64 = 0 as u64;
    let mut width: u64 = 0 as u64;
    let mut height: u64 = 0 as u64;
    let mut num_ref_frames: u64 = (0 as u64);
    let mut dpb_size: u64 = (0 as u64);
    let mut bitrate: i64 = 0 as i64;
    let mut adjust_level: i64 = 0 as i64;
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    width = ((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32)) as u64);
    height = ((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32)) as u64);
    frame_size = ((width).wrapping_mul(height));
    frame_rate = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u64);
    samples_per_sec = ((frame_size).wrapping_mul(frame_rate));
    if (msm_vidc_get_parent_value(inst, (((138 as i32)) as u32), (((60 as i32)) as u32), (((&raw mut (bitrate))) as *mut i64), ((b"msm_vidc_adjust_level_tier\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    adjust_level = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((138 as i32)) as isize))).value;
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        num_ref_frames = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((12 as i32)) as u32)) } else { (0 as i32) })) as u64);
        if (num_ref_frames) != 0 {
            dpb_size = ((((num_ref_frames).wrapping_sub((((1 as i32)) as u64)))).wrapping_mul(frame_size));
        } else {
            dpb_size = frame_size;
        }
        adjust_level = msm_vidc_adjust_h264_level(inst, frame_size, samples_per_sec, dpb_size, ((bitrate) as u64));
    } else {
        if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
            adjust_level = msm_vidc_adjust_h265_level_tier(inst, frame_size, samples_per_sec, ((bitrate) as u64));
        }
    }
    msm_vidc_update_cap_value(inst, (((138 as i32)) as u32), adjust_level, ((b"msm_vidc_adjust_level_tier\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_ltr_count(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc_type: i64 = 0 as i64;
    let mut all_intra: i64 = 0 as i64;
    let mut pix_fmts: i64 = 0 as i64;
    let mut layer_type: i64 = 0 as i64;
    let mut enh_layer_count: i64 = 0 as i64;
    let mut num_ref_frames: u32 = 0 as u32;
    let mut max_exceeding_ref_frames: u32 = 0 as u32;
    '__lbl_exit: {
        inst = ((instance) as *mut msm_vidc_inst);
        rc_type = ((((1 as i32)).wrapping_neg()) as i64);
        all_intra = (0 as i64);
        pix_fmts = (0 as i64);
        layer_type = ((((1 as i32)).wrapping_neg()) as i64);
        enh_layer_count = ((((1 as i32)).wrapping_neg()) as i64);
        num_ref_frames = (0 as u32);
        max_exceeding_ref_frames = (0 as u32);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((44 as i32)) as isize))).value })) as i32);
        if (msm_vidc_get_parent_value(inst, (((44 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_ltr_count\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((rc_type) != ((((3 as i32)) as i64)))) && (((rc_type) != ((((1 as i32)) as i64)))))) && (((rc_type) != ((((4 as i32)) as i64))))) {
            adjusted_value = (0 as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: ltr count unsupported, rc_type: %#llx\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_ltr_count\0".as_ptr()) as *const u8), rc_type) };
                }
            }
            break '__lbl_exit;
        }
        if is_valid_cap(inst, (((64 as i32)) as u32)) {
            if (msm_vidc_get_parent_value(inst, (((44 as i32)) as u32), (((64 as i32)) as u32), (((&raw mut (all_intra))) as *mut i64), ((b"msm_vidc_adjust_ltr_count\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            if (all_intra) != 0 {
                adjusted_value = (0 as i32);
                break '__lbl_exit;
            }
        }
        if (!((msm_vidc_get_parent_value(inst, (((44 as i32)) as u32), (((76 as i32)) as u32), (((&raw mut (pix_fmts))) as *mut i64), ((b"msm_vidc_adjust_ltr_count\0".as_ptr()) as *const u8))) != 0)) {
            if is_10bit_colorformat(((pix_fmts) as u32)) {
                adjusted_value = (0 as i32);
            }
        }
        if (((!((msm_vidc_get_parent_value(inst, (((44 as i32)) as u32), (((59 as i32)) as u32), (((&raw mut (enh_layer_count))) as *mut i64), ((b"msm_vidc_adjust_ltr_count\0".as_ptr()) as *const u8))) != 0))) && ((!((msm_vidc_get_parent_value(inst, (((44 as i32)) as u32), (((130 as i32)) as u32), (((&raw mut (layer_type))) as *mut i64), ((b"msm_vidc_adjust_ltr_count\0".as_ptr()) as *const u8))) != 0)))) {
            if ((layer_type) == ((((1 as i32)) as i64))) {
                {
                    if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
                        num_ref_frames = ((((((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value).wrapping_add((((1 as i32)) as i64)))).wrapping_add((((1 as i32)) as i64)))) >> (((1 as i32)) as u32))) as u32);
                    } else {
                        if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
                            if ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value).wrapping_add((((1 as i32)) as i64)))) < ((((4 as i32)) as i64))) {
                                num_ref_frames = ((((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value).wrapping_add((((1 as i32)) as i64)))).wrapping_sub((((1 as i32)) as i64)))) as u32);
                            } else {
                                num_ref_frames = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value).wrapping_add((((1 as i32)) as i64)))) as u32);
                            }
                        }
                    }
                    if (adjusted_value) != 0 {
                        num_ref_frames = ((num_ref_frames).wrapping_add(((adjusted_value) as u32)));
                    }
                }
                if ((num_ref_frames) > ((((7 as i32)) as u32))) {
                    max_exceeding_ref_frames = ((num_ref_frames).wrapping_sub((((7 as i32)) as u32)));
                    if ((((adjusted_value) as u32)) >= (max_exceeding_ref_frames)) {
                        { let __old = adjusted_value; let __nv = __old.wrapping_sub(((max_exceeding_ref_frames) as i32)); adjusted_value = __nv; __nv };
                    } else {
                        adjusted_value = (0 as i32);
                    }
                }
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: ltr count %d enh_layers %lld layer_type %lld\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_ltr_count\0".as_ptr()) as *const u8), adjusted_value, ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value, layer_type) };
                }
            }
        }
    } // label: exit
    msm_vidc_update_cap_value(inst, (((44 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_ltr_count\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_use_ltr(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut ltr_count: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((117 as i32)) as isize))).value })) as i32);
    ltr_count = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((44 as i32)) as isize))).value) as i32);
    if (!((ltr_count) != 0)) {
        return (0 as i32);
    }
    if ((((adjusted_value) <= ((0 as i32)))) || (((adjusted_value) > ((((((1 as i32)) << ((ltr_count) as u32))).wrapping_sub((1 as i32))))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid value %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_use_ltr\0".as_ptr()) as *const u8), adjusted_value) };
            }
        }
        return (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((117 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_use_ltr\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_mark_ltr(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut ltr_count: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((118 as i32)) as isize))).value })) as i32);
    ltr_count = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((44 as i32)) as isize))).value) as i32);
    if (!((ltr_count) != 0)) {
        return (0 as i32);
    }
    if ((((adjusted_value) < ((0 as i32)))) || (((adjusted_value) > (((ltr_count).wrapping_sub((1 as i32))))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid value %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_mark_ltr\0".as_ptr()) as *const u8), adjusted_value) };
            }
        }
        return (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((118 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_mark_ltr\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_delta_based_rc(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut rc_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((37 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((37 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_delta_based_rc\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((rc_type) == ((((3 as i32)) as i64)))) || (((rc_type) == ((((2 as i32)) as i64))))) {
        adjusted_value = (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((37 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_delta_based_rc\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_output_order(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut tn_mode: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut display_delay: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut display_delay_enable: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut adjusted_value: u32 = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((48 as i32)) as isize))).value })) as u32);
    if (((msm_vidc_get_parent_value(inst, (((48 as i32)) as u32), (((142 as i32)) as u32), (((&raw mut (display_delay))) as *mut i64), ((b"msm_vidc_adjust_output_order\0".as_ptr()) as *const u8))) != 0) || ((msm_vidc_get_parent_value(inst, (((48 as i32)) as u32), (((141 as i32)) as u32), (((&raw mut (display_delay_enable))) as *mut i64), ((b"msm_vidc_adjust_output_order\0".as_ptr()) as *const u8))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((display_delay_enable) != 0) && ((!((display_delay) != 0)))) {
        adjusted_value = (((1 as i32)) as u32);
    }
    if is_valid_cap(inst, (((159 as i32)) as u32)) {
        if (msm_vidc_get_parent_value(inst, (((48 as i32)) as u32), (((159 as i32)) as u32), (((&raw mut (tn_mode))) as *mut i64), ((b"msm_vidc_adjust_output_order\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if ((tn_mode) == ((((1 as i32)) as i64))) {
            adjusted_value = (((1 as i32)) as u32);
        }
    }
    msm_vidc_update_cap_value(inst, (((48 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_output_order\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_input_buf_host_max_count(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut adjusted_value: u32 = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((49 as i32)) as isize))).value })) as u32);
    if (((((msm_vidc_is_super_buffer(inst)) as i32)) != 0) || ((((is_image_session(inst)) as i32)) != 0)) {
        adjusted_value = (((256 as i32)) as u32);
    }
    msm_vidc_update_cap_value(inst, (((49 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_input_buf_host_max_count\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_output_buf_host_max_count(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut adjusted_value: u32 = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((50 as i32)) as isize))).value })) as u32);
    if (((((((msm_vidc_is_super_buffer(inst)) as i32)) != 0) || ((((is_image_session(inst)) as i32)) != 0))) || ((((is_enc_slice_delivery_mode(inst)) as i32)) != 0)) {
        adjusted_value = (((256 as i32)) as u32);
    }
    msm_vidc_update_cap_value(inst, (((50 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_output_buf_host_max_count\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_transform_8x8(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut profile: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((42 as i32)) as isize))).value })) as i32);
    if (((*(inst)).codec) != ((((1 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: incorrect entry in database. fix the database\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_transform_8x8\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (msm_vidc_get_parent_value(inst, (((42 as i32)) as u32), (((58 as i32)) as u32), (((&raw mut (profile))) as *mut i64), ((b"msm_vidc_adjust_transform_8x8\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((profile) != ((((4 as i32)) as i64)))) && (((profile) != ((((17 as i32)) as i64))))) {
        adjusted_value = (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((42 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_transform_8x8\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_chroma_qp_index_offset(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut chroma_qp: i32 = 0 as i32;
    let mut profile: i32 = (0 as i32);
    let mut chroma_cr_qp: i8 = (0 as i8);
    let mut chroma_cb_qp: i8 = (0 as i8);
    let mut offset: i8 = (((12 as i32)) as i8);
    let mut adjusted_value: u32 = (0 as u32);
    chroma_qp = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((151 as i32)) as isize))).value })) as i32);
    if ((chroma_qp) > ((0 as i32))) {
        chroma_cr_qp = ((((chroma_qp) & ((255 as i32)))) as i8);
        chroma_cb_qp = ((((((chroma_qp) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as i8);
        if ((((((chroma_cr_qp) as i32)) < (((12 as i32)).wrapping_neg()))) || (((((chroma_cr_qp) as i32)) > ((0 as i32))))) {
            chroma_cr_qp = (0 as i8);
        }
        if ((((((chroma_cb_qp) as i32)) < (((12 as i32)).wrapping_neg()))) || (((((chroma_cb_qp) as i32)) > ((0 as i32))))) {
            chroma_cb_qp = (0 as i8);
        }
        { let __old = chroma_cr_qp; let __nv = __old.wrapping_add(((((offset) as i32)) as i8)); chroma_cr_qp = __nv; __nv };
        { let __old = chroma_cb_qp; let __nv = __old.wrapping_add(((((offset) as i32)) as i8)); chroma_cb_qp = __nv; __nv };
    } else {
        if ((chroma_qp) != (((12 as i32)).wrapping_neg())) {
            chroma_qp = (0 as i32);
        }
        chroma_cr_qp = ((((chroma_qp).wrapping_add(((offset) as i32)))) as i8);
        chroma_cb_qp = chroma_cr_qp;
    }
    if ((((chroma_cr_qp) as i32)) != (((chroma_cb_qp) as i32))) {
        profile = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) as i32);
        if (((((*(inst)).codec) == ((((1 as i32)) as u32)))) && (((profile) != ((4 as i32))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: AVC unsupported cr(%d) and cb(%d) for non-high profile\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((chroma_cr_qp) as i32), ((chroma_cb_qp) as i32)) };
                }
            }
            if ((((chroma_cr_qp) as i32)) < (((chroma_cb_qp) as i32))) {
                chroma_cb_qp = chroma_cr_qp;
            } else {
                chroma_cr_qp = chroma_cb_qp;
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: set the same cr and cb(%d) for the non-high profile\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((chroma_cr_qp) as i32)) };
                }
            }
        }
    }
    adjusted_value = ((((((chroma_cr_qp) as i32)) | (((((chroma_cb_qp) as i32)) << (((8 as i32)) as u32))))) as u32);
    msm_vidc_update_cap_value(inst, (((151 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_chroma_qp_index_offset\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1286
unsafe extern "C" fn msm_vidc_check_all_layer_bitrate_set(mut inst: *mut msm_vidc_inst) -> bool {
    let mut layer_bitrate_set: bool = ((1 as i32)) != 0;
    let mut cap_id: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut enh_layer_count: u32 = 0 as u32;
    let mut layer_br_caps: [u32; 6] = { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((132 as i32)) as u32);
__init[1] = (((133 as i32)) as u32);
__init[2] = (((134 as i32)) as u32);
__init[3] = (((135 as i32)) as u32);
__init[4] = (((136 as i32)) as u32);
__init[5] = (((137 as i32)) as u32);
__init };
    enh_layer_count = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (enh_layer_count))) { break '__kf_loop_1; }
            if ((((i) as u64)) >= ((6 as u64))) {
                break '__kf_loop_1;
            }
            cap_id = (*((((&raw mut (layer_br_caps))) as *mut u32)).wrapping_offset((i) as isize));
            if (!((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((16 as i32)) as u32)))) != 0)) {
                layer_bitrate_set = ((0 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return layer_bitrate_set;
}

// source line 1307
unsafe extern "C" fn msm_vidc_get_cumulative_bitrate(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut cap_id: u32 = (0 as u32);
    let mut cumulative_br: u32 = (0 as u32);
    let mut enh_layer_count: i32 = 0 as i32;
    let mut layer_br_caps: [u32; 6] = { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((132 as i32)) as u32);
__init[1] = (((133 as i32)) as u32);
__init[2] = (((134 as i32)) as u32);
__init[3] = (((135 as i32)) as u32);
__init[4] = (((136 as i32)) as u32);
__init[5] = (((137 as i32)) as u32);
__init };
    enh_layer_count = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (enh_layer_count))) { break '__kf_loop_1; }
            if ((((i) as u64)) >= ((6 as u64))) {
                break '__kf_loop_1;
            }
            cap_id = (*((((&raw mut (layer_br_caps))) as *mut u32)).wrapping_offset((i) as isize));
            { let __old = cumulative_br; let __nv = __old.wrapping_add(((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32)); cumulative_br = __nv; __nv };
        }
    }
    return cumulative_br;
}

// source line 1327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_slice_count(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut output_fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut adjusted_value: i32 = 0 as i32;
    let mut slice_mode: i32 = 0 as i32;
    let mut rc_type: i64 = 0 as i64;
    let mut all_intra: i64 = 0 as i64;
    let mut enh_layer_count: i64 = 0 as i64;
    let mut slice_val: u32 = 0 as u32;
    let mut mbpf: u32 = 0 as u32;
    let mut mbps: u32 = 0 as u32;
    let mut max_mbpf: u32 = 0 as u32;
    let mut max_mbps: u32 = 0 as u32;
    let mut bitrate: u32 = 0 as u32;
    let mut update_cap: u32 = 0 as u32;
    let mut max_avg_slicesize: u32 = 0 as u32;
    let mut output_width: u32 = 0 as u32;
    let mut output_height: u32 = 0 as u32;
    let mut min_width: u32 = 0 as u32;
    let mut min_height: u32 = 0 as u32;
    let mut max_width: u32 = 0 as u32;
    let mut max_height: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__690: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__691: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__693: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__694: u32 = 0 as u32;
    '__lbl_exit: {
        inst = ((instance) as *mut msm_vidc_inst);
        rc_type = ((((1 as i32)).wrapping_neg()) as i64);
        all_intra = (0 as i64);
        enh_layer_count = (0 as i64);
        mbpf = (0 as u32);
        mbps = (0 as u32);
        max_mbpf = (0 as u32);
        max_mbps = (0 as u32);
        bitrate = (0 as u32);
        slice_mode = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((69 as i32)) as isize))).value })) as i32);
        if ((slice_mode) == ((0 as i32))) {
            return (0 as i32);
        }
        bitrate = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) as u32);
        if (((msm_vidc_get_parent_value(inst, (((69 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_slice_count\0".as_ptr()) as *const u8))) != 0) || ((msm_vidc_get_parent_value(inst, (((69 as i32)) as u32), (((59 as i32)) as u32), (((&raw mut (enh_layer_count))) as *mut i64), ((b"msm_vidc_adjust_slice_count\0".as_ptr()) as *const u8))) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((enh_layer_count) != 0) && ((((msm_vidc_check_all_layer_bitrate_set(inst)) as i32)) != 0)) {
            bitrate = msm_vidc_get_cumulative_bitrate(inst);
        }
        fps = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
        if ((((fps) > ((((60 as i32)) as u32)))) || (((((((((rc_type) != ((((3 as i32)) as i64)))) && (((rc_type) != ((((1 as i32)) as i64)))))) && (((rc_type) != ((((4 as i32)) as i64)))))) && (((rc_type) != ((0 as i64))))))) {
            adjusted_value = (0 as i32);
            update_cap = (((69 as i32)) as u32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: slice unsupported, fps: %u, rc_type: %#llx\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_slice_count\0".as_ptr()) as *const u8), fps, rc_type) };
                }
            }
            break '__lbl_exit;
        }
        if is_valid_cap(inst, (((64 as i32)) as u32)) {
            if (msm_vidc_get_parent_value(inst, (((69 as i32)) as u32), (((64 as i32)) as u32), (((&raw mut (all_intra))) as *mut i64), ((b"msm_vidc_adjust_slice_count\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            if ((all_intra) == ((((1 as i32)) as i64))) {
                adjusted_value = (0 as i32);
                update_cap = (((69 as i32)) as u32);
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: slice unsupported, all_intra %lld\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_slice_count\0".as_ptr()) as *const u8), all_intra) };
                    }
                }
                break '__lbl_exit;
            }
        }
        output_fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        output_width = core::ptr::read_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).width)) as *const u32);
        output_height = core::ptr::read_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).height)) as *const u32);
        max_width = (((if ((slice_mode) == ((1 as i32))) { (4096 as i32) } else { (1920 as i32) })) as u32);
        max_height = (((if ((slice_mode) == ((1 as i32))) { (2160 as i32) } else { (1088 as i32) })) as u32);
        min_width = (((if (((*(inst)).codec) == ((((2 as i32)) as u32))) { (384 as i32) } else { (192 as i32) })) as u32);
        min_height = (((128 as i32)) as u32);
        if ((((((((output_width) < (min_width))) || (((output_height) < (min_height))))) || (((output_width) > (max_width))))) || (((output_height) > (max_width)))) {
            adjusted_value = (0 as i32);
            update_cap = (((69 as i32)) as u32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: slice unsupported, codec: %#x wxh: [%dx%d]\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_slice_count\0".as_ptr()) as *const u8), (*(inst)).codec, output_width, output_height) };
                }
            }
            break '__lbl_exit;
        }
        mbpf = (({ let __a: u32 = ((((output_height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((output_width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
        mbps = (((({ let __a: u32 = ((((output_height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((output_width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul(fps));
        max_mbpf = (({ let __a: u32 = ((((max_height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((max_width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
        max_mbps = (((({ let __a: u32 = ((((max_height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((max_width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((60 as i32)) as u32)));
        if ((((mbpf) > (max_mbpf))) || (((mbps) > (max_mbps)))) {
            adjusted_value = (0 as i32);
            update_cap = (((69 as i32)) as u32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Unsupported, mbpf[%u] > max[%u], mbps[%u] > max[%u]\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_slice_count\0".as_ptr()) as *const u8), mbpf, max_mbpf, mbps, max_mbps) };
                }
            }
            break '__lbl_exit;
        }
        if ((slice_mode) == ((1 as i32))) {
            update_cap = (((149 as i32)) as u32);
            slice_val = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((149 as i32)) as isize))).value) as u32);
            slice_val = { let mut __UNIQUE_ID_x__690: u32 = slice_val;
let mut __UNIQUE_ID_y__691: u32 = { let __a: u32 = mbpf; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
{
    {
    }
}
(if ((__UNIQUE_ID_x__690) > (__UNIQUE_ID_y__691)) { __UNIQUE_ID_x__690 } else { __UNIQUE_ID_y__691 }) };
        } else {
            slice_val = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((148 as i32)) as isize))).value) as u32);
            update_cap = (((148 as i32)) as u32);
            if ((rc_type) != ((((3 as i32)) as i64))) {
                max_avg_slicesize = { let __a: u32 = { let __a: u32 = { let __a: u32 = bitrate; let __b: u32 = fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                slice_val = { let mut __UNIQUE_ID_x__693: u32 = slice_val;
let mut __UNIQUE_ID_y__694: u32 = max_avg_slicesize;
{
    {
    }
}
(if ((__UNIQUE_ID_x__693) > (__UNIQUE_ID_y__694)) { __UNIQUE_ID_x__693 } else { __UNIQUE_ID_y__694 }) };
            }
        }
        adjusted_value = ((slice_val) as i32);
    } // label: exit
    msm_vidc_update_cap_value(inst, update_cap, ((adjusted_value) as i64), ((b"msm_vidc_adjust_slice_count\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 1446
unsafe extern "C" fn msm_vidc_adjust_static_layer_count_and_type(mut inst: *mut msm_vidc_inst, mut layer_count: i32) -> i32 {
    let mut hb_requested: bool = false;
    '__lbl_exit: {
        hb_requested = ((0 as i32)) != 0;
        if (!((layer_count) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: client not enabled layer encoding\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8)) };
                }
            }
            break '__lbl_exit;
        }
        if (((*(inst)).hfi_rc_type) == ((((2 as i32)) as u32))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: rc type is CQ, disabling layer encoding\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8)) };
                }
            }
            layer_count = (0 as i32);
            break '__lbl_exit;
        }
        if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
            if (!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((131 as i32)) as isize))).value) != 0)) {
                layer_count = (0 as i32);
                break '__lbl_exit;
            }
            hb_requested = ((if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((130 as i32)) as isize))).value) == ((0 as i64))) { (1 as i32) } else { (0 as i32) })) != 0;
        } else {
            if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
                hb_requested = ((if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((130 as i32)) as isize))).value) == ((0 as i64))) { (1 as i32) } else { (0 as i32) })) != 0;
            }
        }
        if (((((hb_requested) as i32)) != 0) && ((((*(inst)).hfi_rc_type) != ((0 as u32))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: HB layer encoding is supported for VBR rc only\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_static_layer_count_and_type\0".as_ptr()) as *const u8)) };
                }
            }
            layer_count = (0 as i32);
            break '__lbl_exit;
        }
        if hb_requested {
            (*(inst)).hfi_layer_type = (((3 as i32)) as u32);
        } else {
            (*(inst)).hfi_layer_type = (((1 as i32)) as u32);
            if (((((*(inst)).codec) == ((((1 as i32)) as u32)))) && ((((*(inst)).hfi_rc_type) == ((0 as u32))))) {
                (*(inst)).hfi_layer_type = (((2 as i32)) as u32);
            }
        }
        if (((*(inst)).hfi_layer_type) == ((((3 as i32)) as u32))) {
            if ((layer_count) > ((3 as i32))) {
                layer_count = (3 as i32);
            }
        } else {
            if (((*(inst)).hfi_layer_type) == ((((2 as i32)) as u32))) {
                if ((layer_count) > ((5 as i32))) {
                    layer_count = (5 as i32);
                }
            } else {
                if (((*(inst)).hfi_layer_type) == ((((1 as i32)) as u32))) {
                    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
                        if ((layer_count) > ((3 as i32))) {
                            layer_count = (3 as i32);
                        }
                    } else {
                        if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
                            if (((*(inst)).hfi_rc_type) == ((0 as u32))) {
                                if ((layer_count) > ((5 as i32))) {
                                    layer_count = (5 as i32);
                                }
                            } else {
                                if ((layer_count) > ((3 as i32))) {
                                    layer_count = (3 as i32);
                                }
                            }
                        }
                    }
                }
            }
        }
    } // label: exit
    msm_vidc_update_cap_value(inst, (((59 as i32)) as u32), ((layer_count) as i64), ((b"msm_vidc_adjust_static_layer_count_and_type\0".as_ptr()) as *const u8));
    ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).max = ((layer_count) as i64);
    return (0 as i32);
    0 as i32
}

// source line 1523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_layer_count(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut client_layer_count: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    '__lbl_exit: {
        rc = (0 as i32);
        inst = ((instance) as *mut msm_vidc_inst);
        client_layer_count = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value })) as i32);
        if (!(is_parent_available(inst, (((59 as i32)) as u32), (((110 as i32)) as u32), ((b"msm_vidc_adjust_layer_count\0".as_ptr()) as *const u8)))) {
            return ((22 as i32)).wrapping_neg();
        }
        if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
            rc = msm_vidc_adjust_static_layer_count_and_type(inst, client_layer_count);
            if (rc) != 0 {
                break '__lbl_exit;
            }
        } else {
            if (((((*(inst)).hfi_rc_type) == ((((1 as i32)) as u32)))) || ((((*(inst)).hfi_rc_type) == ((((4 as i32)) as u32))))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: ignoring dynamic layer count change for CBR mode\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_layer_count\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_exit;
            }
            if (((((*(inst)).hfi_layer_type) == ((((2 as i32)) as u32)))) || ((((*(inst)).hfi_layer_type) == ((((1 as i32)) as u32))))) {
                if ((((client_layer_count) as i64)) > (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).max)) {
                    client_layer_count = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).max) as i32);
                }
                msm_vidc_update_cap_value(inst, (((59 as i32)) as u32), ((client_layer_count) as i64), ((b"msm_vidc_adjust_layer_count\0".as_ptr()) as *const u8));
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 1567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_gop_size(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut adjusted_value: i32 = 0 as i32;
    let mut enh_layer_count: i64 = 0 as i64;
    let mut enable_opengop: i64 = 0 as i64;
    let mut min_gop_size: u32 = 0 as u32;
    let mut num_subgops: u32 = 0 as u32;
    '__lbl_exit: {
        inst = ((instance) as *mut msm_vidc_inst);
        enh_layer_count = ((((1 as i32)).wrapping_neg()) as i64);
        enable_opengop = (0 as i64);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((62 as i32)) as isize))).value })) as i32);
        enable_opengop = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((180 as i32)) as isize))).value;
        if (msm_vidc_get_parent_value(inst, (((62 as i32)) as u32), (((59 as i32)) as u32), (((&raw mut (enh_layer_count))) as *mut i64), ((b"msm_vidc_adjust_gop_size\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (!((enh_layer_count) != 0)) {
            break '__lbl_exit;
        }
        if (!((enable_opengop) != 0)) {
            min_gop_size = (((((1 as i32)) << ((enh_layer_count) as u32))) as u32);
            num_subgops = { let __a: u32 = ((((adjusted_value) as u32)).wrapping_add(((min_gop_size) >> (((1 as i32)) as u32)))); let __b: u32 = min_gop_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if (num_subgops) != 0 {
                adjusted_value = ((((num_subgops).wrapping_mul(min_gop_size))) as i32);
            } else {
                adjusted_value = ((min_gop_size) as i32);
            }
        }
    } // label: exit
    msm_vidc_update_cap_value(inst, (((62 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_gop_size\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 1607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_b_frame(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut adjusted_value: i64 = 0 as i64;
    let mut enh_layer_count: i64 = 0 as i64;
    let mut max_bframe_size: u32 = 0 as u32;
    '__lbl_exit: {
        inst = ((instance) as *mut msm_vidc_inst);
        enh_layer_count = ((((1 as i32)).wrapping_neg()) as i64);
        max_bframe_size = (((7 as i32)) as u32);
        adjusted_value = (if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((63 as i32)) as isize))).value });
        if (msm_vidc_get_parent_value(inst, (((63 as i32)) as u32), (((59 as i32)) as u32), (((&raw mut (enh_layer_count))) as *mut i64), ((b"msm_vidc_adjust_b_frame\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (((!((enh_layer_count) != 0))) || ((((*(inst)).hfi_layer_type) != ((((3 as i32)) as u32))))) {
            adjusted_value = (0 as i64);
            break '__lbl_exit;
        }
        adjusted_value = (((((((1 as i32)) << ((enh_layer_count) as u32))).wrapping_sub((1 as i32)))) as i64);
        if ((adjusted_value) > (((max_bframe_size) as i64))) {
            adjusted_value = ((max_bframe_size) as i64);
        }
    } // label: exit
    msm_vidc_update_cap_value(inst, (((63 as i32)) as u32), adjusted_value, ((b"msm_vidc_adjust_b_frame\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 1634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_bitrate(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut adjusted_value: i64 = 0 as i64;
    let mut enh_layer_count: i64 = 0 as i64;
    let mut cumulative_bitrate: u32 = (0 as u32);
    let mut cap_id: u32 = (0 as u32);
    let mut cap_value: u32 = (0 as u32);
    let mut layer_br_caps: [u32; 6] = { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((132 as i32)) as u32);
__init[1] = (((133 as i32)) as u32);
__init[2] = (((134 as i32)) as u32);
__init[3] = (((135 as i32)) as u32);
__init[4] = (((136 as i32)) as u32);
__init[5] = (((137 as i32)) as u32);
__init };
    let mut max_bitrate: u32 = (0 as u32);
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        adjusted_value = (if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value });
        msm_vidc_update_cap_value(inst, (((60 as i32)) as u32), adjusted_value, ((b"msm_vidc_adjust_bitrate\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
        return (0 as i32);
    }
    if (msm_vidc_get_parent_value(inst, (((60 as i32)) as u32), (((59 as i32)) as u32), (((&raw mut (enh_layer_count))) as *mut i64), ((b"msm_vidc_adjust_bitrate\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    max_bitrate = msm_vidc_get_max_bitrate(inst);
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) > (((max_bitrate) as i64))) {
        msm_vidc_update_cap_value(inst, (((60 as i32)) as u32), ((max_bitrate) as i64), ((b"msm_vidc_adjust_bitrate\0".as_ptr()) as *const u8));
    }
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).max) != 0 {
        if (!(msm_vidc_check_all_layer_bitrate_set(inst))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: client did not set all layer bitrates\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_bitrate\0".as_ptr()) as *const u8)) };
                }
            }
            return (0 as i32);
        }
        cumulative_bitrate = msm_vidc_get_cumulative_bitrate(inst);
        if ((cumulative_bitrate) > (max_bitrate)) {
            let mut decrement_in_value: u32 = (0 as u32);
            let mut decrement_in_percent: u32 = { let __a: u32 = ((((cumulative_bitrate).wrapping_sub(max_bitrate))).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = max_bitrate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            cumulative_bitrate = (0 as u32);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i64)) <= (enh_layer_count))) { break '__kf_loop_1; }
                    if ((((i) as u64)) >= ((6 as u64))) {
                        break '__kf_loop_1;
                    }
                    cap_id = (*((((&raw mut (layer_br_caps))) as *mut u32)).wrapping_offset((i) as isize));
                    cap_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
                    decrement_in_value = { let __a: u32 = ((cap_value).wrapping_mul(decrement_in_percent)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    { let __old = cumulative_bitrate; let __nv = __old.wrapping_add(((cap_value).wrapping_sub(decrement_in_value))); cumulative_bitrate = __nv; __nv };
                    msm_vidc_update_cap_value(inst, cap_id, ((((cap_value).wrapping_sub(decrement_in_value))) as i64), ((b"msm_vidc_adjust_bitrate\0".as_ptr()) as *const u8));
                }
            }
        }
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: update BIT_RATE with cumulative bitrate\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_bitrate\0".as_ptr()) as *const u8)) };
            }
        }
        msm_vidc_update_cap_value(inst, (((60 as i32)) as u32), ((cumulative_bitrate) as i64), ((b"msm_vidc_adjust_bitrate\0".as_ptr()) as *const u8));
    }
    return rc;
}

// source line 1720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_layer_bitrate(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut cumulative_bitrate: u32 = (0 as u32);
    let mut client_set_cap_id: u32 = (0 as u32);
    let mut old_br: u32 = (0 as u32);
    let mut new_br: u32 = (0 as u32);
    let mut exceeded_br: u32 = (0 as u32);
    let mut max_bitrate: i32 = 0 as i32;
    if (!(!(ctrl).is_null())) {
        return (0 as i32);
    }
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        return (0 as i32);
    }
    if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
        return (0 as i32);
    }
    if (!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).max) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: layers not enabled\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_layer_bitrate\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(msm_vidc_check_all_layer_bitrate_set(inst))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: client did not set all layer bitrates\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_layer_bitrate\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    client_set_cap_id = msm_vidc_get_cap_id(inst, (*(ctrl)).id);
    if ((client_set_cap_id) == ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: could not find cap_id for ctrl %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_layer_bitrate\0".as_ptr()) as *const u8), (*(ctrl)).name) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    cumulative_bitrate = msm_vidc_get_cumulative_bitrate(inst);
    max_bitrate = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).max) as i32);
    old_br = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((client_set_cap_id) as isize))).value) as u32);
    new_br = (((*(ctrl)).val) as u32);
    if ((((((cumulative_bitrate).wrapping_sub(old_br))).wrapping_add(new_br))) > (((max_bitrate) as u32))) {
        exceeded_br = ((((((cumulative_bitrate).wrapping_sub(old_br))).wrapping_add(new_br))).wrapping_sub(((max_bitrate) as u32)));
        new_br = (((((*(ctrl)).val) as u32)).wrapping_sub(exceeded_br));
    }
    msm_vidc_update_cap_value(inst, client_set_cap_id, ((new_br) as i64), ((b"msm_vidc_adjust_layer_bitrate\0".as_ptr()) as *const u8));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: update BIT_RATE with cumulative bitrate\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_layer_bitrate\0".as_ptr()) as *const u8)) };
        }
    }
    msm_vidc_update_cap_value(inst, (((60 as i32)) as u32), ((msm_vidc_get_cumulative_bitrate(inst)) as i64), ((b"msm_vidc_adjust_layer_bitrate\0".as_ptr()) as *const u8));
    return rc;
}

// source line 1794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_peak_bitrate(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut rc_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut bitrate: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((40 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((40 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_peak_bitrate\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((rc_type) != ((((1 as i32)) as i64)))) && (((rc_type) != ((((4 as i32)) as i64))))) {
        return (0 as i32);
    }
    if (msm_vidc_get_parent_value(inst, (((40 as i32)) as u32), (((60 as i32)) as u32), (((&raw mut (bitrate))) as *mut i64), ((b"msm_vidc_adjust_peak_bitrate\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((40 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        if ((((adjusted_value) as i64)) < (bitrate)) {
            adjusted_value = ((bitrate) as i32);
        }
    } else {
        adjusted_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) as i32);
    }
    msm_vidc_update_cap_value(inst, (((40 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_peak_bitrate\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1829
unsafe extern "C" fn msm_vidc_adjust_hevc_qp(mut inst: *mut msm_vidc_inst, mut cap_id: u32) -> i32 {
    let mut pix_fmt: i64 = 0 as i64;
    '__lbl_exit: {
        pix_fmt = ((((1 as i32)).wrapping_neg()) as i64);
        if (!((((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: incorrect cap[%d] %s entry in database, fix database\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_hevc_qp\0".as_ptr()) as *const u8), cap_id, cap_name(cap_id)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (msm_vidc_get_parent_value(inst, cap_id, (((76 as i32)) as u32), (((&raw mut (pix_fmt))) as *mut i64), ((b"msm_vidc_adjust_hevc_qp\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if ((((pix_fmt) == ((((16 as u32)) as i64)))) || (((pix_fmt) == ((((8 as u32)) as i64))))) {
            break '__lbl_exit;
        }
        {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) < ((((1 as i32)) as i64))) {
                ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value = (((1 as i32)) as i64);
            }
        }
        if ((cap_id) == ((((32 as i32)) as u32))) {
            {
                if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((124 as i32)) as isize))).value) < ((((1 as i32)) as i64))) {
                    ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((124 as i32)) as isize))).value = (((1 as i32)) as i64);
                }
            }
            {
                if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((125 as i32)) as isize))).value) < ((((1 as i32)) as i64))) {
                    ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((125 as i32)) as isize))).value = (((1 as i32)) as i64);
                }
            }
            {
                if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((126 as i32)) as isize))).value) < ((((1 as i32)) as i64))) {
                    ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((126 as i32)) as isize))).value = (((1 as i32)) as i64);
                }
            }
        } else {
            if ((cap_id) == ((((33 as i32)) as u32))) {
                {
                    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((127 as i32)) as isize))).value) < ((((1 as i32)) as i64))) {
                        ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((127 as i32)) as isize))).value = (((1 as i32)) as i64);
                    }
                }
                {
                    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((128 as i32)) as isize))).value) < ((((1 as i32)) as i64))) {
                        ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((128 as i32)) as isize))).value = (((1 as i32)) as i64);
                    }
                }
                {
                    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((129 as i32)) as isize))).value) < ((((1 as i32)) as i64))) {
                        ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((129 as i32)) as isize))).value = (((1 as i32)) as i64);
                    }
                }
            }
        }
    } // label: exit
    return (0 as i32);
    0 as i32
}

// source line 1863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_hevc_min_qp(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    if !(ctrl).is_null() {
        msm_vidc_update_cap_value(inst, (((32 as i32)) as u32), (((*(ctrl)).val) as i64), ((b"msm_vidc_adjust_hevc_min_qp\0".as_ptr()) as *const u8));
    }
    rc = msm_vidc_adjust_hevc_qp(inst, (((32 as i32)) as u32));
    return rc;
}

// source line 1878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_hevc_max_qp(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    if !(ctrl).is_null() {
        msm_vidc_update_cap_value(inst, (((33 as i32)) as u32), (((*(ctrl)).val) as i64), ((b"msm_vidc_adjust_hevc_max_qp\0".as_ptr()) as *const u8));
    }
    rc = msm_vidc_adjust_hevc_qp(inst, (((33 as i32)) as u32));
    return rc;
}

// source line 1892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_hevc_i_frame_qp(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    if !(ctrl).is_null() {
        msm_vidc_update_cap_value(inst, (((34 as i32)) as u32), (((*(ctrl)).val) as i64), ((b"msm_vidc_adjust_hevc_i_frame_qp\0".as_ptr()) as *const u8));
    }
    rc = msm_vidc_adjust_hevc_qp(inst, (((34 as i32)) as u32));
    return rc;
}

// source line 1906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_hevc_p_frame_qp(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    if !(ctrl).is_null() {
        msm_vidc_update_cap_value(inst, (((35 as i32)) as u32), (((*(ctrl)).val) as i64), ((b"msm_vidc_adjust_hevc_p_frame_qp\0".as_ptr()) as *const u8));
    }
    rc = msm_vidc_adjust_hevc_qp(inst, (((35 as i32)) as u32));
    return rc;
}

// source line 1920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_hevc_b_frame_qp(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    if !(ctrl).is_null() {
        msm_vidc_update_cap_value(inst, (((36 as i32)) as u32), (((*(ctrl)).val) as i64), ((b"msm_vidc_adjust_hevc_b_frame_qp\0".as_ptr()) as *const u8));
    }
    rc = msm_vidc_adjust_hevc_qp(inst, (((36 as i32)) as u32));
    return rc;
}

// source line 1934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_blur_type(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc_type: i64 = 0 as i64;
    let mut roi_enable: i64 = 0 as i64;
    let mut pix_fmts: i64 = 0 as i64;
    let mut min_quality: i64 = 0 as i64;
    '__lbl_exit: {
        inst = ((instance) as *mut msm_vidc_inst);
        rc_type = ((((1 as i32)).wrapping_neg()) as i64);
        roi_enable = ((((1 as i32)).wrapping_neg()) as i64);
        pix_fmts = ((((1 as i32)).wrapping_neg()) as i64);
        min_quality = ((((1 as i32)).wrapping_neg()) as i64);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((67 as i32)) as isize))).value })) as i32);
        if ((adjusted_value) == ((0 as i32))) {
            return (0 as i32);
        }
        if (((msm_vidc_get_parent_value(inst, (((67 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_blur_type\0".as_ptr()) as *const u8))) != 0) || ((msm_vidc_get_parent_value(inst, (((67 as i32)) as u32), (((65 as i32)) as u32), (((&raw mut (min_quality))) as *mut i64), ((b"msm_vidc_adjust_blur_type\0".as_ptr()) as *const u8))) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((adjusted_value) == ((1 as i32))) {
            if (((((is_scaling_enabled(inst)) as i32)) != 0) || ((min_quality) != 0)) {
                adjusted_value = (0 as i32);
            }
        } else {
            if ((adjusted_value) == ((2 as i32))) {
                if is_valid_cap(inst, (((23 as i32)) as u32)) {
                    if (msm_vidc_get_parent_value(inst, (((67 as i32)) as u32), (((23 as i32)) as u32), (((&raw mut (roi_enable))) as *mut i64), ((b"msm_vidc_adjust_blur_type\0".as_ptr()) as *const u8))) != 0 {
                        return ((22 as i32)).wrapping_neg();
                    }
                    if is_meta_tx_inp_enabled(inst, (((23 as i32)) as u32)) {
                        adjusted_value = (0 as i32);
                        break '__lbl_exit;
                    }
                }
                if (((((((is_scaling_enabled(inst)) as i32)) != 0) || ((min_quality) != 0))) || (((((((rc_type) != ((0 as i64)))) && (((rc_type) != ((((1 as i32)) as i64)))))) && (((rc_type) != ((((4 as i32)) as i64))))))) {
                    adjusted_value = (0 as i32);
                    break '__lbl_exit;
                }
                if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
                    if (msm_vidc_get_parent_value(inst, (((67 as i32)) as u32), (((76 as i32)) as u32), (((&raw mut (pix_fmts))) as *mut i64), ((b"msm_vidc_adjust_blur_type\0".as_ptr()) as *const u8))) != 0 {
                        return ((22 as i32)).wrapping_neg();
                    }
                    if is_10bit_colorformat(((pix_fmts) as u32)) {
                        adjusted_value = (0 as i32);
                    }
                }
            }
        }
    } // label: exit
    msm_vidc_update_cap_value(inst, (((67 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_blur_type\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 1990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_all_intra(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut gop_size: i64 = 0 as i64;
    let mut bframe: i64 = 0 as i64;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut mbps: u32 = 0 as u32;
    let mut max_mbps: u32 = 0 as u32;
    '__lbl_exit: {
        inst = ((instance) as *mut msm_vidc_inst);
        gop_size = ((((1 as i32)).wrapping_neg()) as i64);
        bframe = ((((1 as i32)).wrapping_neg()) as i64);
        adjusted_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((64 as i32)) as isize))).value) as i32);
        if (((msm_vidc_get_parent_value(inst, (((64 as i32)) as u32), (((62 as i32)) as u32), (((&raw mut (gop_size))) as *mut i64), ((b"msm_vidc_adjust_all_intra\0".as_ptr()) as *const u8))) != 0) || ((msm_vidc_get_parent_value(inst, (((64 as i32)) as u32), (((63 as i32)) as u32), (((&raw mut (bframe))) as *mut i64), ((b"msm_vidc_adjust_all_intra\0".as_ptr()) as *const u8))) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        width = ((*(inst)).crop).width;
        height = ((*(inst)).crop).height;
        fps = ((msm_vidc_get_fps(inst)) as u32);
        mbps = (((({ let __a: u32 = ((((height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul(fps));
        core = (((*(inst)).core) as *mut msm_vidc_core);
        max_mbps = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((18 as i32)) as isize))).value) as u32);
        if ((mbps) > (max_mbps)) {
            adjusted_value = (0 as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: mbps %d exceeds max supported mbps %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_all_intra\0".as_ptr()) as *const u8), mbps, max_mbps) };
                }
            }
            break '__lbl_exit;
        }
        if (((!((gop_size) != 0))) && ((!((bframe) != 0)))) {
            adjusted_value = (1 as i32);
        }
    } // label: exit
    msm_vidc_update_cap_value(inst, (((64 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_all_intra\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_blur_resolution(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut blur_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((47 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((47 as i32)) as u32), (((67 as i32)) as u32), (((&raw mut (blur_type))) as *mut i64), ((b"msm_vidc_adjust_blur_resolution\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((blur_type) != ((((1 as i32)) as i64))) {
        return (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((47 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_blur_resolution\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_brs(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc_type: i64 = 0 as i64;
    let mut layer_enabled: i64 = 0 as i64;
    let mut layer_type: i64 = 0 as i64;
    let mut hp_requested: bool = false;
    '__lbl_adjust: {
        inst = ((instance) as *mut msm_vidc_inst);
        rc_type = ((((1 as i32)).wrapping_neg()) as i64);
        layer_enabled = ((((1 as i32)).wrapping_neg()) as i64);
        layer_type = ((((1 as i32)).wrapping_neg()) as i64);
        hp_requested = ((0 as i32)) != 0;
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((66 as i32)) as isize))).value })) as i32);
        if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
            return (0 as i32);
        }
        if (((((msm_vidc_get_parent_value(inst, (((66 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_brs\0".as_ptr()) as *const u8))) != 0) || ((msm_vidc_get_parent_value(inst, (((66 as i32)) as u32), (((131 as i32)) as u32), (((&raw mut (layer_enabled))) as *mut i64), ((b"msm_vidc_adjust_brs\0".as_ptr()) as *const u8))) != 0))) || ((msm_vidc_get_parent_value(inst, (((66 as i32)) as u32), (((130 as i32)) as u32), (((&raw mut (layer_type))) as *mut i64), ((b"msm_vidc_adjust_brs\0".as_ptr()) as *const u8))) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((rc_type) != ((0 as i64))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
        if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
            layer_type = (((1 as i32)) as i64);
        } else {
            if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
                layer_type = (((1 as i32)) as i64);
            }
        }
        hp_requested = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((130 as i32)) as isize))).value) == (layer_type));
        if ((((layer_enabled) == ((((1 as i32)) as i64)))) && ((((hp_requested) as i32)) != 0)) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
    } // label: adjust
    msm_vidc_update_cap_value(inst, (((66 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_brs\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_bitrate_boost(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut min_quality: i64 = 0 as i64;
    let mut rc_type: i64 = 0 as i64;
    let mut max_bitrate: u32 = 0 as u32;
    let mut bitrate: u32 = 0 as u32;
    '__lbl_adjust: {
        inst = ((instance) as *mut msm_vidc_inst);
        min_quality = ((((1 as i32)).wrapping_neg()) as i64);
        rc_type = ((((1 as i32)).wrapping_neg()) as i64);
        max_bitrate = (0 as u32);
        bitrate = (0 as u32);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((46 as i32)) as isize))).value })) as i32);
        if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
            return (0 as i32);
        }
        if (((msm_vidc_get_parent_value(inst, (((46 as i32)) as u32), (((65 as i32)) as u32), (((&raw mut (min_quality))) as *mut i64), ((b"msm_vidc_adjust_bitrate_boost\0".as_ptr()) as *const u8))) != 0) || ((msm_vidc_get_parent_value(inst, (((46 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_bitrate_boost\0".as_ptr()) as *const u8))) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((rc_type) != ((0 as i64))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
        if (min_quality) != 0 {
            adjusted_value = (25 as i32);
            break '__lbl_adjust;
        }
        max_bitrate = msm_vidc_get_max_bitrate(inst);
        bitrate = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) as u32);
        if (adjusted_value) != 0 {
            if ((((bitrate).wrapping_add({ let __a: u32 = bitrate; let __b: u32 = (({ let __a: i32 = (100 as i32); let __b: i32 = adjusted_value; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) > (max_bitrate)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: bitrate %d is beyond max bitrate %d, remove bitrate boost\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_bitrate_boost\0".as_ptr()) as *const u8), max_bitrate, bitrate) };
                    }
                }
                adjusted_value = (0 as i32);
            }
        }
    } // label: adjust
    msm_vidc_update_cap_value(inst, (((46 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_bitrate_boost\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_min_quality(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut roi_enable: i64 = 0 as i64;
    let mut rc_type: i64 = 0 as i64;
    let mut enh_layer_count: i64 = 0 as i64;
    let mut pix_fmts: i64 = 0 as i64;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut frame_rate: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    '__lbl_update_and_exit: {
        inst = ((instance) as *mut msm_vidc_inst);
        roi_enable = ((((1 as i32)).wrapping_neg()) as i64);
        rc_type = ((((1 as i32)).wrapping_neg()) as i64);
        enh_layer_count = ((((1 as i32)).wrapping_neg()) as i64);
        pix_fmts = ((((1 as i32)).wrapping_neg()) as i64);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((65 as i32)) as isize))).value })) as i32);
        if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
            return (0 as i32);
        }
        if (((msm_vidc_get_parent_value(inst, (((65 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8))) != 0) || ((msm_vidc_get_parent_value(inst, (((65 as i32)) as u32), (((59 as i32)) as u32), (((&raw mut (enh_layer_count))) as *mut i64), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8))) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((rc_type) != ((0 as i64))) {
            adjusted_value = (0 as i32);
            break '__lbl_update_and_exit;
        }
        frame_rate = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
        f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
        height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
        if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
            if (msm_vidc_get_parent_value(inst, (((65 as i32)) as u32), (((76 as i32)) as u32), (((&raw mut (pix_fmts))) as *mut i64), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            if is_10bit_colorformat(((pix_fmts) as u32)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: min quality is supported only for 8 bit\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8)) };
                    }
                }
                adjusted_value = (0 as i32);
                break '__lbl_update_and_exit;
            }
        }
        if res_is_greater_than(width, height, (((1920 as i32)) as u32), (((1080 as i32)) as u32)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported res, wxh %ux%u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8), width, height) };
                }
            }
            adjusted_value = (0 as i32);
            break '__lbl_update_and_exit;
        }
        if ((frame_rate) > ((((60 as i32)) as u32))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported fps %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8), frame_rate) };
                }
            }
            adjusted_value = (0 as i32);
            break '__lbl_update_and_exit;
        }
        if is_valid_cap(inst, (((23 as i32)) as u32)) {
            if (msm_vidc_get_parent_value(inst, (((65 as i32)) as u32), (((23 as i32)) as u32), (((&raw mut (roi_enable))) as *mut i64), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            if is_meta_tx_inp_enabled(inst, (((23 as i32)) as u32)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: min quality not supported with roi metadata\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8)) };
                    }
                }
                adjusted_value = (0 as i32);
                break '__lbl_update_and_exit;
            }
        }
        if ((((enh_layer_count) > ((0 as i64)))) && ((((*(inst)).hfi_layer_type) != ((((3 as i32)) as u32))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: min quality not supported for HP encoding\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8)) };
                }
            }
            adjusted_value = (0 as i32);
            break '__lbl_update_and_exit;
        }
        adjusted_value = (70 as i32);
    } // label: update_and_exit
    msm_vidc_update_cap_value(inst, (((65 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_min_quality\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_preprocess(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut brs: i64 = 0 as i64;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut frame_rate: u32 = 0 as u32;
    let mut operating_rate: u32 = 0 as u32;
    let mut max_fps: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut __UNIQUE_ID_x__696: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__697: u32 = 0 as u32;
    '__lbl_update_preprocess: {
        inst = ((instance) as *mut msm_vidc_inst);
        brs = (0 as i64);
        adjusted_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((68 as i32)) as isize))).value) as i32);
        width = ((*(inst)).crop).width;
        height = ((*(inst)).crop).height;
        frame_rate = ((msm_vidc_get_frame_rate(inst)) as u32);
        operating_rate = ((msm_vidc_get_operating_rate(inst)) as u32);
        max_fps = { let mut __UNIQUE_ID_x__696: u32 = frame_rate;
let mut __UNIQUE_ID_y__697: u32 = operating_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__696) > (__UNIQUE_ID_y__697)) { __UNIQUE_ID_x__696 } else { __UNIQUE_ID_y__697 }) };
        f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        if is_valid_cap(inst, (((66 as i32)) as u32)) {
            if (msm_vidc_get_parent_value(inst, (((68 as i32)) as u32), (((66 as i32)) as u32), (((&raw mut (brs))) as *mut i64), ((b"msm_vidc_adjust_preprocess\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            if ((brs) == ((0 as i64))) {
                adjusted_value = (0 as i32);
                break '__lbl_update_preprocess;
            }
        } else {
            adjusted_value = (0 as i32);
            break '__lbl_update_preprocess;
        }
        if (((((res_is_less_than_or_equal_to(width, height, (((3840 as i32)) as u32), (((2160 as i32)) as u32))) as i32)) != 0) && (((max_fps) <= ((((60 as i32)) as u32))))) {
            adjusted_value = (1 as i32);
        } else {
            adjusted_value = (0 as i32);
        }
    } // label: update_preprocess
    msm_vidc_update_cap_value(inst, (((68 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_preprocess\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_enc_lowlatency_mode(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut rc_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((61 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((61 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_enc_lowlatency_mode\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((rc_type) == ((((1 as i32)) as i64)))) || (((rc_type) == ((((4 as i32)) as i64)))))) || ((((is_enc_slice_delivery_mode(inst)) as i32)) != 0)) {
        adjusted_value = (1 as i32);
    }
    msm_vidc_update_cap_value(inst, (((61 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_enc_lowlatency_mode\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_dec_lowlatency_mode(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut outbuf_fence: i64 = (0 as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((61 as i32)) as isize))).value })) as i32);
    if is_valid_cap(inst, (((7 as i32)) as u32)) {
        if (msm_vidc_get_parent_value(inst, (((61 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (outbuf_fence))) as *mut i64), ((b"msm_vidc_adjust_dec_lowlatency_mode\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((outbuf_fence) & ((((1 as i32)) as i64)))) != 0) && ((((outbuf_fence) & ((((8 as i32)) as i64)))) != 0)) {
            adjusted_value = (1 as i32);
        }
    }
    msm_vidc_update_cap_value(inst, (((61 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_dec_lowlatency_mode\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_session_priority(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((164 as i32)) as isize))).value })) as i32);
    msm_vidc_update_cap_value(inst, (((164 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_session_priority\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_roi_info(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut rc_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut pix_fmt: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((23 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((23 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_roi_info\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (msm_vidc_get_parent_value(inst, (((23 as i32)) as u32), (((76 as i32)) as u32), (((&raw mut (pix_fmt))) as *mut i64), ((b"msm_vidc_adjust_roi_info\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((((((((rc_type) != ((0 as i64)))) && (((rc_type) != ((((1 as i32)) as i64)))))) && (((rc_type) != ((((4 as i32)) as i64)))))) || ((!(is_8bit_colorformat(((pix_fmt) as u32))))))) || ((((is_scaling_enabled(inst)) as i32)) != 0))) || ((((is_rotation_90_or_270(inst)) as i32)) != 0)) {
        adjusted_value = (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((23 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_roi_info\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_dec_outbuf_fence_type(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut capability: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut adjusted_value: i64 = 0 as i64;
    let mut meta_outbuf_fence: i64 = (0 as i64);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    capability = (((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    adjusted_value = (if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*(capability).wrapping_offset(((55 as i32)) as isize))).value });
    if (msm_vidc_get_parent_value(inst, (((55 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (meta_outbuf_fence))) as *mut i64), ((b"msm_vidc_adjust_dec_outbuf_fence_type\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32)) {
        adjusted_value = (((1 as i32)) as i64);
    } else {
        adjusted_value = (0 as i64);
    }
    msm_vidc_update_cap_value(inst, (((55 as i32)) as u32), adjusted_value, ((b"msm_vidc_adjust_dec_outbuf_fence_type\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_dec_outbuf_fence_direction(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut capability: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut adjusted_value: i64 = 0 as i64;
    let mut meta_outbuf_fence: i64 = (0 as i64);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    capability = (((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    adjusted_value = (if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*(capability).wrapping_offset(((57 as i32)) as isize))).value });
    if (msm_vidc_get_parent_value(inst, (((57 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (meta_outbuf_fence))) as *mut i64), ((b"msm_vidc_adjust_dec_outbuf_fence_direction\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32)) {
        adjusted_value = (((1 as i32)) as i64);
    } else {
        adjusted_value = (0 as i64);
    }
    msm_vidc_update_cap_value(inst, (((57 as i32)) as u32), adjusted_value, ((b"msm_vidc_adjust_dec_outbuf_fence_direction\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_dec_slice_mode(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut adjusted_value: u32 = (0 as u32);
    let mut low_latency: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut picture_order: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut outbuf_fence: i64 = (0 as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((53 as i32)) as isize))).value })) as u32);
    if (((((msm_vidc_get_parent_value(inst, (((53 as i32)) as u32), (((61 as i32)) as u32), (((&raw mut (low_latency))) as *mut i64), ((b"msm_vidc_adjust_dec_slice_mode\0".as_ptr()) as *const u8))) != 0) || ((msm_vidc_get_parent_value(inst, (((53 as i32)) as u32), (((48 as i32)) as u32), (((&raw mut (picture_order))) as *mut i64), ((b"msm_vidc_adjust_dec_slice_mode\0".as_ptr()) as *const u8))) != 0))) || ((msm_vidc_get_parent_value(inst, (((53 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (outbuf_fence))) as *mut i64), ((b"msm_vidc_adjust_dec_slice_mode\0".as_ptr()) as *const u8))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!((low_latency) != 0))) || ((!((picture_order) != 0))))) || ((!(is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32)))))) {
        adjusted_value = (0 as u32);
    }
    msm_vidc_update_cap_value(inst, (((53 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_dec_slice_mode\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_eva_stats(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut rc_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((22 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((22 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_eva_stats\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((rc_type) == ((((2 as i32)) as i64))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported for CQ rate control\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_eva_stats\0".as_ptr()) as *const u8)) };
            }
        }
        adjusted_value = (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((22 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_eva_stats\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_sei_mastering_disp(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut profile: i64 = 0 as i64;
    '__lbl_adjust: {
        inst = ((instance) as *mut msm_vidc_inst);
        profile = ((((1 as i32)).wrapping_neg()) as i64);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((13 as i32)) as isize))).value })) as i32);
        if (msm_vidc_get_parent_value(inst, (((13 as i32)) as u32), (((58 as i32)) as u32), (((&raw mut (profile))) as *mut i64), ((b"msm_vidc_adjust_sei_mastering_disp\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(inst)).codec) != ((((2 as i32)) as u32)))) && ((((*(inst)).codec) != ((((8 as i32)) as u32))))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
        if (((((((*(inst)).codec) == ((((2 as i32)) as u32)))) && (((profile) != ((((2 as i32)) as i64)))))) || ((((((*(inst)).codec) == ((((8 as i32)) as u32)))) && (((profile) != ((((3 as i32)) as i64))))))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
    } // label: adjust
    msm_vidc_update_cap_value(inst, (((13 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_sei_mastering_disp\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_sei_cll(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut profile: i64 = 0 as i64;
    '__lbl_adjust: {
        inst = ((instance) as *mut msm_vidc_inst);
        profile = ((((1 as i32)).wrapping_neg()) as i64);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((14 as i32)) as isize))).value })) as i32);
        if (msm_vidc_get_parent_value(inst, (((14 as i32)) as u32), (((58 as i32)) as u32), (((&raw mut (profile))) as *mut i64), ((b"msm_vidc_adjust_sei_cll\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(inst)).codec) != ((((2 as i32)) as u32)))) && ((((*(inst)).codec) != ((((8 as i32)) as u32))))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
        if (((((((*(inst)).codec) == ((((2 as i32)) as u32)))) && (((profile) != ((((2 as i32)) as i64)))))) || ((((((*(inst)).codec) == ((((8 as i32)) as u32)))) && (((profile) != ((((3 as i32)) as i64))))))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
    } // label: adjust
    msm_vidc_update_cap_value(inst, (((14 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_sei_cll\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_hdr10plus(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut profile: i64 = 0 as i64;
    '__lbl_adjust: {
        inst = ((instance) as *mut msm_vidc_inst);
        profile = ((((1 as i32)).wrapping_neg()) as i64);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((15 as i32)) as isize))).value })) as i32);
        if (msm_vidc_get_parent_value(inst, (((15 as i32)) as u32), (((58 as i32)) as u32), (((&raw mut (profile))) as *mut i64), ((b"msm_vidc_adjust_hdr10plus\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(inst)).codec) != ((((2 as i32)) as u32)))) && ((((*(inst)).codec) != ((((8 as i32)) as u32))))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
        if (((((((*(inst)).codec) == ((((2 as i32)) as u32)))) && (((profile) != ((((2 as i32)) as i64)))))) || ((((((*(inst)).codec) == ((((8 as i32)) as u32)))) && (((profile) != ((((3 as i32)) as i64))))))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
    } // label: adjust
    msm_vidc_update_cap_value(inst, (((15 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_hdr10plus\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_transcoding_stats(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc_type: i64 = 0 as i64;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    '__lbl_exit: {
        inst = ((instance) as *mut msm_vidc_inst);
        rc_type = ((((1 as i32)).wrapping_neg()) as i64);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((25 as i32)) as isize))).value })) as i32);
        if (msm_vidc_get_parent_value(inst, (((25 as i32)) as u32), (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_adjust_transcoding_stats\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if ((rc_type) != ((0 as i64))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported rc_type: %#llx\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_transcoding_stats\0".as_ptr()) as *const u8), rc_type) };
                }
            }
            adjusted_value = (0 as i32);
            break '__lbl_exit;
        }
        fps = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
        if ((fps) > ((((60 as i32)) as u32))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported fps %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_transcoding_stats\0".as_ptr()) as *const u8), fps) };
                }
            }
            adjusted_value = (0 as i32);
            break '__lbl_exit;
        }
        f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
        height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
        if res_is_greater_than(width, height, (((4096 as i32)) as u32), (((2304 as i32)) as u32)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported res, wxh %ux%u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_transcoding_stats\0".as_ptr()) as *const u8), width, height) };
                }
            }
            adjusted_value = (0 as i32);
            break '__lbl_exit;
        }
    } // label: exit
    msm_vidc_update_cap_value(inst, (((25 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_transcoding_stats\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_open_gop(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut enh_layer_count: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((180 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((180 as i32)) as u32), (((59 as i32)) as u32), (((&raw mut (enh_layer_count))) as *mut i64), ((b"msm_vidc_adjust_open_gop\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((*(inst)).codec) != ((((2 as i32)) as u32)))) || ((((*(inst)).hfi_rc_type) != ((0 as u32)))))) || ((!(((((enh_layer_count) >= ((((1 as i32)) as i64)))) && (((enh_layer_count) <= ((((3 as i32)) as i64)))))))))) || ((((*(inst)).hfi_layer_type) != ((((3 as i32)) as u32))))) {
        adjusted_value = (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((180 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_open_gop\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2698
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_histogram_info(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut profile: i64 = 0 as i64;
    '__lbl_adjust: {
        inst = ((instance) as *mut msm_vidc_inst);
        profile = ((((1 as i32)).wrapping_neg()) as i64);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((11 as i32)) as isize))).value })) as i32);
        if (msm_vidc_get_parent_value(inst, (((11 as i32)) as u32), (((58 as i32)) as u32), (((&raw mut (profile))) as *mut i64), ((b"msm_vidc_adjust_histogram_info\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(inst)).codec) != ((((2 as i32)) as u32)))) || (((profile) != ((((2 as i32)) as i64))))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
    } // label: adjust
    msm_vidc_update_cap_value(inst, (((11 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_histogram_info\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_hdr10_max_rgb_info(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut profile: i64 = 0 as i64;
    '__lbl_adjust: {
        inst = ((instance) as *mut msm_vidc_inst);
        profile = ((((1 as i32)).wrapping_neg()) as i64);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((27 as i32)) as isize))).value })) as i32);
        if (msm_vidc_get_parent_value(inst, (((27 as i32)) as u32), (((58 as i32)) as u32), (((&raw mut (profile))) as *mut i64), ((b"msm_vidc_adjust_hdr10_max_rgb_info\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(inst)).codec) != ((((2 as i32)) as u32)))) || (((profile) != ((((2 as i32)) as i64))))) {
            adjusted_value = (0 as i32);
            break '__lbl_adjust;
        }
    } // label: adjust
    msm_vidc_update_cap_value(inst, (((27 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_hdr10_max_rgb_info\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 2752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_header_mode(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut header_mode: i32 = 0 as i32;
    let mut prepend_sps_pps: i32 = 0 as i32;
    let mut hfi_value: u32 = (0 as u32);
    header_mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as i32);
    prepend_sps_pps = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((106 as i32)) as isize))).value) as i32);
    if (prepend_sps_pps) != 0 {
        hfi_value = (((4 as i32)) as u32);
    } else {
        if ((header_mode) == ((1 as i32))) {
            hfi_value = (((2 as i32)) as u32);
        } else {
            hfi_value = (((1 as i32)) as u32);
        }
    }
    if is_meta_rx_out_enabled(inst, (((1 as i32)) as u32)) {
        { let __old = hfi_value; let __nv = (__old | ((((8 as i32)) as u32))); hfi_value = __nv; __nv };
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_header_mode\0".as_ptr()) as *const u8));
    return rc;
}

// source line 2780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_deblock_mode(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut alpha: i32 = (0 as i32);
    let mut beta: i32 = (0 as i32);
    let mut lf_mode: u32 = 0 as u32;
    let mut hfi_value: u32 = (0 as u32);
    let mut lf_offset: u32 = (((6 as i32)) as u32);
    rc = msm_vidc_v4l2_to_hfi_enum(inst, (((145 as i32)) as u32), (((&raw mut (lf_mode))) as *mut u32));
    if (rc) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    beta = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((147 as i32)) as isize))).value).wrapping_add(((lf_offset) as i64)))) as i32);
    alpha = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((146 as i32)) as isize))).value).wrapping_add(((lf_offset) as i64)))) as i32);
    hfi_value = ((((((((alpha) << (((16 as i32)) as u32))) | (((beta) << (((8 as i32)) as u32))))) as u32)) | (lf_mode));
    rc = msm_vidc_packetize_control(inst, cap_id, (((10 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_deblock_mode\0".as_ptr()) as *const u8));
    return rc;
}

// source line 2802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_constant_quality(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    let mut rc_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    if (msm_vidc_get_parent_value(inst, cap_id, (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_set_constant_quality\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((rc_type) != ((((2 as i32)) as i64))) {
        return (0 as i32);
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_constant_quality\0".as_ptr()) as *const u8));
    return rc;
}

// source line 2825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_vbr_related_properties(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    let mut rc_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    if (msm_vidc_get_parent_value(inst, cap_id, (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_set_vbr_related_properties\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((rc_type) != ((0 as i64))) {
        return (0 as i32);
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_vbr_related_properties\0".as_ptr()) as *const u8));
    return rc;
}

// source line 2848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_cbr_related_properties(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    let mut rc_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    if (msm_vidc_get_parent_value(inst, cap_id, (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_set_cbr_related_properties\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((rc_type) != ((((4 as i32)) as i64)))) && (((rc_type) != ((((1 as i32)) as i64))))) {
        return (0 as i32);
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_cbr_related_properties\0".as_ptr()) as *const u8));
    return rc;
}

// source line 2872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_use_and_mark_ltr(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    if (((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((44 as i32)) as isize))).value) != 0))) || (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) == (((((1 as i32)).wrapping_neg()) as i64))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: LTR_COUNT: %lld %s: %lld, cap %s is not set\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_use_and_mark_ltr\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((44 as i32)) as isize))).value, cap_name(cap_id), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value, cap_name(cap_id)) };
            }
        }
        return (0 as i32);
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_use_and_mark_ltr\0".as_ptr()) as *const u8));
    return rc;
}

// source line 2899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_min_qp(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut i_frame_qp: i32 = (0 as i32);
    let mut p_frame_qp: i32 = (0 as i32);
    let mut b_frame_qp: i32 = (0 as i32);
    let mut min_qp_enable: i32 = (0 as i32);
    let mut i_qp_enable: u32 = (0 as u32);
    let mut p_qp_enable: u32 = (0 as u32);
    let mut b_qp_enable: u32 = (0 as u32);
    let mut client_qp_enable: u32 = (0 as u32);
    let mut hfi_value: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((32 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        min_qp_enable = (1 as i32);
    }
    if (((min_qp_enable) != 0) || ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((124 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0)) {
        i_qp_enable = (((1 as i32)) as u32);
    }
    if (((min_qp_enable) != 0) || ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((125 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0)) {
        p_qp_enable = (((1 as i32)) as u32);
    }
    if (((min_qp_enable) != 0) || ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((126 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0)) {
        b_qp_enable = (((1 as i32)) as u32);
    }
    client_qp_enable = ((((i_qp_enable) | (((p_qp_enable) << (((1 as i32)) as u32))))) | (((b_qp_enable) << (((2 as i32)) as u32))));
    if (!((client_qp_enable) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: client did not set min qp, cap %s is not set\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_min_qp\0".as_ptr()) as *const u8), cap_name(cap_id)) };
            }
        }
        return (0 as i32);
    }
    if is_10bit_colorformat(((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).value) as u32)) {
        offset = (((12 as i32)) as u32);
    }
    i_frame_qp = (((({ let mut __UNIQUE_ID_x__699: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((124 as i32)) as isize))).value;
let mut __UNIQUE_ID_y__700: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((32 as i32)) as isize))).value;
{
    {
    }
}
(if ((__UNIQUE_ID_x__699) > (__UNIQUE_ID_y__700)) { __UNIQUE_ID_x__699 } else { __UNIQUE_ID_y__700 }) }).wrapping_add(((offset) as i64)))) as i32);
    p_frame_qp = (((({ let mut __UNIQUE_ID_x__702: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((125 as i32)) as isize))).value;
let mut __UNIQUE_ID_y__703: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((32 as i32)) as isize))).value;
{
    {
    }
}
(if ((__UNIQUE_ID_x__702) > (__UNIQUE_ID_y__703)) { __UNIQUE_ID_x__702 } else { __UNIQUE_ID_y__703 }) }).wrapping_add(((offset) as i64)))) as i32);
    b_frame_qp = (((({ let mut __UNIQUE_ID_x__705: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((126 as i32)) as isize))).value;
let mut __UNIQUE_ID_y__706: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((32 as i32)) as isize))).value;
{
    {
    }
}
(if ((__UNIQUE_ID_x__705) > (__UNIQUE_ID_y__706)) { __UNIQUE_ID_x__705 } else { __UNIQUE_ID_y__706 }) }).wrapping_add(((offset) as i64)))) as i32);
    hfi_value = ((((((((i_frame_qp) | (((p_frame_qp) << (((8 as i32)) as u32))))) | (((b_frame_qp) << (((16 as i32)) as u32))))) as u32)) | (((client_qp_enable) << (((24 as i32)) as u32))));
    rc = msm_vidc_packetize_control(inst, cap_id, (((10 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_min_qp\0".as_ptr()) as *const u8));
    return rc;
}

// source line 2956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_max_qp(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut i_frame_qp: i32 = (0 as i32);
    let mut p_frame_qp: i32 = (0 as i32);
    let mut b_frame_qp: i32 = (0 as i32);
    let mut max_qp_enable: i32 = (0 as i32);
    let mut i_qp_enable: u32 = (0 as u32);
    let mut p_qp_enable: u32 = (0 as u32);
    let mut b_qp_enable: u32 = (0 as u32);
    let mut client_qp_enable: u32 = (0 as u32);
    let mut hfi_value: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((33 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        max_qp_enable = (1 as i32);
    }
    if (((max_qp_enable) != 0) || ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((127 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0)) {
        i_qp_enable = (((1 as i32)) as u32);
    }
    if (((max_qp_enable) != 0) || ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((128 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0)) {
        p_qp_enable = (((1 as i32)) as u32);
    }
    if (((max_qp_enable) != 0) || ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((129 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0)) {
        b_qp_enable = (((1 as i32)) as u32);
    }
    client_qp_enable = ((((i_qp_enable) | (((p_qp_enable) << (((1 as i32)) as u32))))) | (((b_qp_enable) << (((2 as i32)) as u32))));
    if (!((client_qp_enable) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: client did not set max qp, cap %s is not set\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_max_qp\0".as_ptr()) as *const u8), cap_name(cap_id)) };
            }
        }
        return (0 as i32);
    }
    if is_10bit_colorformat(((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).value) as u32)) {
        offset = (((12 as i32)) as u32);
    }
    i_frame_qp = (((({ let mut __UNIQUE_ID_x__708: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((127 as i32)) as isize))).value;
let mut __UNIQUE_ID_y__709: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((33 as i32)) as isize))).value;
{
    {
    }
}
(if ((__UNIQUE_ID_x__708) < (__UNIQUE_ID_y__709)) { __UNIQUE_ID_x__708 } else { __UNIQUE_ID_y__709 }) }).wrapping_add(((offset) as i64)))) as i32);
    p_frame_qp = (((({ let mut __UNIQUE_ID_x__711: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((128 as i32)) as isize))).value;
let mut __UNIQUE_ID_y__712: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((33 as i32)) as isize))).value;
{
    {
    }
}
(if ((__UNIQUE_ID_x__711) < (__UNIQUE_ID_y__712)) { __UNIQUE_ID_x__711 } else { __UNIQUE_ID_y__712 }) }).wrapping_add(((offset) as i64)))) as i32);
    b_frame_qp = (((({ let mut __UNIQUE_ID_x__714: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((129 as i32)) as isize))).value;
let mut __UNIQUE_ID_y__715: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((33 as i32)) as isize))).value;
{
    {
    }
}
(if ((__UNIQUE_ID_x__714) < (__UNIQUE_ID_y__715)) { __UNIQUE_ID_x__714 } else { __UNIQUE_ID_y__715 }) }).wrapping_add(((offset) as i64)))) as i32);
    hfi_value = ((((((((i_frame_qp) | (((p_frame_qp) << (((8 as i32)) as u32))))) | (((b_frame_qp) << (((16 as i32)) as u32))))) as u32)) | (((client_qp_enable) << (((24 as i32)) as u32))));
    rc = msm_vidc_packetize_control(inst, cap_id, (((10 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_max_qp\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_frame_qp(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut capab: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut i_frame_qp: i32 = (0 as i32);
    let mut p_frame_qp: i32 = (0 as i32);
    let mut b_frame_qp: i32 = (0 as i32);
    let mut i_qp_enable: u32 = (0 as u32);
    let mut p_qp_enable: u32 = (0 as u32);
    let mut b_qp_enable: u32 = (0 as u32);
    let mut client_qp_enable: u32 = (0 as u32);
    let mut hfi_value: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut rc_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    capab = (((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap);
    if (msm_vidc_get_parent_value(inst, cap_id, (((110 as i32)) as u32), (((&raw mut (rc_type))) as *mut i64), ((b"msm_vidc_set_frame_qp\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
        if ((rc_type) != ((((3 as i32)) as i64))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dynamic qp not allowed for rc type %lld\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_frame_qp\0".as_ptr()) as *const u8), rc_type) };
                }
            }
            return (0 as i32);
        }
    }
    if ((rc_type) == ((((3 as i32)) as i64))) {
        i_qp_enable = (((1 as i32)) as u32);
        p_qp_enable = (((1 as i32)) as u32);
        b_qp_enable = (((1 as i32)) as u32);
    } else {
        if (((((*(capab).wrapping_offset(((34 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
            i_qp_enable = (((1 as i32)) as u32);
        }
        if (((((*(capab).wrapping_offset(((35 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
            p_qp_enable = (((1 as i32)) as u32);
        }
        if (((((*(capab).wrapping_offset(((36 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
            b_qp_enable = (((1 as i32)) as u32);
        }
    }
    client_qp_enable = ((((i_qp_enable) | (((p_qp_enable) << (((1 as i32)) as u32))))) | (((b_qp_enable) << (((2 as i32)) as u32))));
    if (!((client_qp_enable) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: client did not set frame qp, cap %s is not set\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_frame_qp\0".as_ptr()) as *const u8), cap_name(cap_id)) };
            }
        }
        return (0 as i32);
    }
    if is_10bit_colorformat(((((*(capab).wrapping_offset(((76 as i32)) as isize))).value) as u32)) {
        offset = (((12 as i32)) as u32);
    }
    i_frame_qp = ((((((*(capab).wrapping_offset(((34 as i32)) as isize))).value).wrapping_add(((offset) as i64)))) as i32);
    p_frame_qp = ((((((*(capab).wrapping_offset(((35 as i32)) as isize))).value).wrapping_add(((offset) as i64)))) as i32);
    b_frame_qp = ((((((*(capab).wrapping_offset(((36 as i32)) as isize))).value).wrapping_add(((offset) as i64)))) as i32);
    hfi_value = ((((((((i_frame_qp) | (((p_frame_qp) << (((8 as i32)) as u32))))) | (((b_frame_qp) << (((16 as i32)) as u32))))) as u32)) | (((client_qp_enable) << (((24 as i32)) as u32))));
    rc = msm_vidc_packetize_control(inst, cap_id, (((10 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_frame_qp\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_req_sync_frame(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut prepend_spspps: i32 = 0 as i32;
    let mut hfi_value: u32 = (0 as u32);
    prepend_spspps = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((106 as i32)) as isize))).value) as i32);
    if (prepend_spspps) != 0 {
        hfi_value = (((2 as i32)) as u32);
    } else {
        hfi_value = (((1 as i32)) as u32);
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_req_sync_frame\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_chroma_qp_index_offset(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    let mut chroma_qp_offset_mode: u32 = (0 as u32);
    let mut chroma_qp: u32 = (0 as u32);
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        chroma_qp_offset_mode = (((1 as i32)) as u32);
    } else {
        chroma_qp_offset_mode = (0 as u32);
    }
    chroma_qp = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    hfi_value = ((chroma_qp_offset_mode) | (((chroma_qp) << (((8 as i32)) as u32))));
    rc = msm_vidc_packetize_control(inst, cap_id, (((10 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_chroma_qp_index_offset\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_slice_count(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut slice_mode: i32 = ((1 as i32)).wrapping_neg();
    let mut hfi_value: u32 = (0 as u32);
    let mut set_cap_id: u32 = (0 as u32);
    slice_mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((69 as i32)) as isize))).value) as i32);
    if ((slice_mode) == ((0 as i32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: slice mode is: %u, ignore setting to fw\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_slice_count\0".as_ptr()) as *const u8), slice_mode) };
            }
        }
        return (0 as i32);
    }
    if ((slice_mode) == ((1 as i32))) {
        hfi_value = (((if (((*(inst)).codec) == ((((2 as i32)) as u32))) { { let __a: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((149 as i32)) as isize))).value).wrapping_add((((3 as i32)) as i64))); let __b: i64 = (((4 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((149 as i32)) as isize))).value })) as u32);
        set_cap_id = (((149 as i32)) as u32);
    } else {
        if ((slice_mode) == ((2 as i32))) {
            hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((148 as i32)) as isize))).value) as u32);
            set_cap_id = (((148 as i32)) as u32);
        }
    }
    rc = msm_vidc_packetize_control(inst, set_cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_slice_count\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_nal_length(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    if (!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((107 as i32)) as isize))).value) != 0)) {
        hfi_value = (0 as u32);
    } else {
        rc = msm_vidc_v4l2_to_hfi_enum(inst, (((108 as i32)) as u32), (((&raw mut (hfi_value))) as *mut u32));
        if (rc) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_nal_length\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_layer_count_and_type(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut hfi_layer_count: u32 = 0 as u32;
    let mut hfi_layer_type: u32 = 0 as u32;
    '__lbl_exit: {
        rc = (0 as i32);
        inst = ((instance) as *mut msm_vidc_inst);
        hfi_layer_type = (0 as u32);
        if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
            hfi_layer_type = (*(inst)).hfi_layer_type;
            cap_id = (((130 as i32)) as u32);
            rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_layer_type))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_layer_count_and_type\0".as_ptr()) as *const u8));
            if (rc) != 0 {
                break '__lbl_exit;
            }
        } else {
            if (((*(inst)).hfi_layer_type) == ((((3 as i32)) as u32))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: HB dyn layers change is not supported\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_layer_count_and_type\0".as_ptr()) as *const u8)) };
                    }
                }
                return (0 as i32);
            }
        }
        cap_id = (((59 as i32)) as u32);
        hfi_layer_count = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value).wrapping_add((((1 as i32)) as i64)))) as u32);
        rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_layer_count))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_layer_count_and_type\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 3209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_gop_size(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
        if (((*(inst)).hfi_layer_type) == ((((3 as i32)) as u32))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: HB dyn GOP setting is not supported\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_gop_size\0".as_ptr()) as *const u8)) };
                }
            }
            return (0 as i32);
        }
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((62 as i32)) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_gop_size\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_bitrate(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    '__lbl_set_total_bitrate: {
        rc = (0 as i32);
        inst = ((instance) as *mut msm_vidc_inst);
        hfi_value = (0 as u32);
        if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
            break '__lbl_set_total_bitrate;
        }
        if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
            return (0 as i32);
        }
    } // label: set_total_bitrate
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, (((60 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_bitrate\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 3261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_layer_bitrate(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
        return (0 as i32);
    }
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Total bitrate is set, ignore layer bitrate\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_layer_bitrate\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).max) != 0))) || ((!(msm_vidc_check_all_layer_bitrate_set(inst))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid layer bitrate, ignore setting to fw\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_layer_bitrate\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, (((60 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_layer_bitrate\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_session_priority(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hfi_value: u32 = (0 as u32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    if (!(is_critical_priority_session(inst))) {
        hfi_value = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value).wrapping_add(((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((165 as i32)) as isize))).value))) as u32);
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_session_priority\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_flip(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hflip: u32 = 0 as u32;
    let mut vflip: u32 = 0 as u32;
    let mut hfi_value: u32 = (0 as u32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    hflip = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((101 as i32)) as isize))).value) as u32);
    vflip = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((102 as i32)) as isize))).value) as u32);
    if (hflip) != 0 {
        { let __old = hfi_value; let __nv = (__old | ((((1 as i32)) as u32))); hfi_value = __nv; __nv };
    }
    if (vflip) != 0 {
        { let __old = hfi_value; let __nv = (__old | ((((2 as i32)) as u32))); hfi_value = __nv; __nv };
    }
    if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
        if ((hfi_value) != ((0 as u32))) {
            rc = msm_vidc_set_req_sync_frame(((inst) as *mut core::ffi::c_void), (((109 as i32)) as u32));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_flip\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_preprocess(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_preprocess\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_rotation(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    rc = msm_vidc_v4l2_to_hfi_enum(inst, cap_id, (((&raw mut (hfi_value))) as *mut u32));
    if (rc) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_rotation\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_blur_resolution(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut blur_type: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut hfi_value: u32 = 0 as u32;
    let mut blur_width: u32 = 0 as u32;
    let mut blur_height: u32 = 0 as u32;
    if (msm_vidc_get_parent_value(inst, cap_id, (((67 as i32)) as u32), (((&raw mut (blur_type))) as *mut i64), ((b"msm_vidc_set_blur_resolution\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((blur_type) != ((((1 as i32)) as i64))) {
        return (0 as i32);
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    blur_width = ((((hfi_value) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
    blur_height = ((hfi_value) & ((((65535 as i32)) as u32)));
    if ((((blur_width) > (((*(inst)).crop).width))) || (((blur_height) > (((*(inst)).crop).height)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: blur wxh: %dx%d exceeds crop wxh: %dx%d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_blur_resolution\0".as_ptr()) as *const u8), blur_width, blur_height, ((*(inst)).crop).width, ((*(inst)).crop).height) };
            }
        }
        hfi_value = (0 as u32);
    }
    if ((((blur_width) == (((*(inst)).crop).width))) && (((blur_height) == (((*(inst)).crop).height)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: blur wxh: %dx%d is equal to crop wxh: %dx%d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_blur_resolution\0".as_ptr()) as *const u8), blur_width, blur_height, ((*(inst)).crop).width, ((*(inst)).crop).height) };
            }
        }
        hfi_value = (0 as u32);
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((10 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_blur_resolution\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3425
unsafe extern "C" fn msm_venc_set_csc_coeff(mut inst: *mut msm_vidc_inst, mut prop_name: *const u8, mut hfi_id: u32, mut payload: *mut core::ffi::c_void, mut payload_size: u32, mut row_count: u32, mut column_count: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: set cap: name: %24s, hard coded %dx%d matrix array\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), prop_name, row_count, column_count) };
        }
    }
    rc = venus_hfi_session_property(inst, hfi_id, (0 as u32), (((1 as i32)) as u32), (((12 as i32)) as u32), payload, payload_size);
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to set %s to fw\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_csc_coeff\0".as_ptr()) as *const u8), prop_name) };
            }
        }
    }
    return rc;
}

// source line 3450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_csc_custom_matrix(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut csc_coeff: *mut msm_vidc_csc_coeff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_csc_coeff);
    let mut matrix_payload: [i32; 11] = core::mem::zeroed::<[i32; 11]>();
    let mut csc_bias_payload: [i32; 5] = core::mem::zeroed::<[i32; 5]>();
    let mut csc_limit_payload: [i32; 8] = core::mem::zeroed::<[i32; 8]>();
    core = (((*(inst)).core) as *mut msm_vidc_core);
    csc_coeff = (((&raw mut ((*((*(core)).platform)).data).csc_data)) as *mut msm_vidc_csc_coeff);
    if (((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) != 0))) || ((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((115 as i32)) as isize))).value) != 0)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: ignored as custom martix %llu, csc %llu\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_csc_custom_matrix\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value, ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((115 as i32)) as isize))).value) };
            }
        }
        return (0 as i32);
    }
    (*((((&raw mut (matrix_payload))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (3 as i32);
    (*((((&raw mut (matrix_payload))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (3 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            if ((((((i).wrapping_add((2 as i32)))) as u64)) >= ((11 as u64))) {
                break '__kf_loop_1;
            }
            (*((((&raw mut (matrix_payload))) as *mut i32)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize)) = (((*((*(csc_coeff)).vpe_csc_custom_matrix_coeff).wrapping_offset((i) as isize))) as i32);
        }
    }
    rc = msm_venc_set_csc_coeff(inst, ((b"CSC_CUSTOM_MATRIX\0".as_ptr()) as *const u8), (((50331992 as i32)) as u32), (((((((((&raw mut (matrix_payload))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32)) as *mut core::ffi::c_void), (((44 as u64)) as u32), (((*((((&raw mut (matrix_payload))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32), (((*((((&raw mut (matrix_payload))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32));
    if (rc) != 0 {
        return rc;
    }
    (*((((&raw mut (csc_bias_payload))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (1 as i32);
    (*((((&raw mut (csc_bias_payload))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (3 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
            if ((((((i).wrapping_add((2 as i32)))) as u64)) >= ((5 as u64))) {
                break '__kf_loop_2;
            }
            (*((((&raw mut (csc_bias_payload))) as *mut i32)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize)) = (((*((*(csc_coeff)).vpe_csc_custom_bias_coeff).wrapping_offset((i) as isize))) as i32);
        }
    }
    rc = msm_venc_set_csc_coeff(inst, ((b"CSC_BIAS\0".as_ptr()) as *const u8), (((50331993 as i32)) as u32), (((((((((&raw mut (csc_bias_payload))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32)) as *mut core::ffi::c_void), (((20 as u64)) as u32), (((*((((&raw mut (csc_bias_payload))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32), (((*((((&raw mut (csc_bias_payload))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32));
    if (rc) != 0 {
        return rc;
    }
    (*((((&raw mut (csc_limit_payload))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (1 as i32);
    (*((((&raw mut (csc_limit_payload))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (6 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_3; }
            if ((((((i).wrapping_add((2 as i32)))) as u64)) >= ((8 as u64))) {
                break '__kf_loop_3;
            }
            (*((((&raw mut (csc_limit_payload))) as *mut i32)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize)) = (((*((*(csc_coeff)).vpe_csc_custom_limit_coeff).wrapping_offset((i) as isize))) as i32);
        }
    }
    rc = msm_venc_set_csc_coeff(inst, ((b"CSC_LIMIT\0".as_ptr()) as *const u8), (((50331994 as i32)) as u32), (((((((((&raw mut (csc_limit_payload))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32)) as *mut core::ffi::c_void), (((32 as u64)) as u32), (((*((((&raw mut (csc_limit_payload))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32), (((*((((&raw mut (csc_limit_payload))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32));
    return rc;
}

// source line 3535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_reserve_duration(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hfi_value: u32 = (0 as u32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
        return (0 as i32);
    }
    if (!((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((16 as i32)) as u32)))) != 0)) {
        return (0 as i32);
    }
    { let __lp = ((&raw mut ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((16 as i32)))) as u32))); *__lp = __nv; __nv };
    if (!(is_critical_priority_session(inst))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: reserve duration allowed only for critical session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_reserve_duration\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    rc = venus_hfi_reserve_hardware(inst, hfi_value);
    return rc;
}

// source line 3563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_level(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_level\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_q16(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((8 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_q16\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_u32(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((2 as i32)) as u32)))) != 0 {
        rc = msm_vidc_v4l2_menu_to_hfi(inst, cap_id, (((&raw mut (hfi_value))) as *mut u32));
        if (rc) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_u32\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_u32_packed(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((2 as i32)) as u32)))) != 0 {
        rc = msm_vidc_v4l2_menu_to_hfi(inst, cap_id, (((&raw mut (hfi_value))) as *mut u32));
        if (rc) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((10 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_u32_packed\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_u32_enum(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    rc = msm_vidc_v4l2_to_hfi_enum(inst, cap_id, (((&raw mut (hfi_value))) as *mut u32));
    if (rc) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_u32_enum\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_s32(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: i32 = (0 as i32);
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as i32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((2 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut i32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_s32\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_stage(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut stage: u32 = (0 as u32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    rc = (if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).decide_work_mode).is_some())) { (((*((*(core)).session_ops)).decide_work_mode).unwrap_unchecked())(inst) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: decide_work_mode failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_stage\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    stage = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (stage))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_stage\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_pipe(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pipe: u32 = 0 as u32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    rc = (if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).decide_work_route).is_some())) { (((*((*(core)).session_ops)).decide_work_route).unwrap_unchecked())(inst) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: decide_work_route failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_pipe\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pipe = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((152 as i32)) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (pipe))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_pipe\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_vui_timing_info(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) == ((((1 as i32)) as i64))) {
        hfi_value = (0 as u32);
    } else {
        hfi_value = (((1 as i32)) as u32);
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((1 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_vui_timing_info\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_outbuf_fence_type(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((55 as i32)) as isize))).value) == ((0 as i64))) {
        return (0 as i32);
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_outbuf_fence_type\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_outbuf_fence_direction(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = 0 as u32;
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((57 as i32)) as isize))).value) == ((0 as i64))) {
        return (0 as i32);
    }
    hfi_value = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    rc = msm_vidc_packetize_control(inst, cap_id, (((9 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_outbuf_fence_direction\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_conceal_color(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut hfi_value: u32 = (0 as u32);
    if ((cap_id) == ((((143 as i32)) as u32))) {
        { let __old = hfi_value; let __nv = (__old | (((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) & ((((255 as i32)) as i64)))) as u32))); hfi_value = __nv; __nv };
        { let __old = hfi_value; let __nv = (__old | (((((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) & ((((16711680 as i32)) as i64)))) >> (((6 as i32)) as u32))) as u32))); hfi_value = __nv; __nv };
        { let __old = hfi_value; let __nv = (__old | (((((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) & ((1095216660480 as i64)))) >> (((12 as i32)) as u32))) as u32))); hfi_value = __nv; __nv };
    } else {
        if ((cap_id) == ((((144 as i32)) as u32))) {
            { let __old = hfi_value; let __nv = (__old | (((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) & ((((1023 as i32)) as i64)))) as u32))); hfi_value = __nv; __nv };
            { let __old = hfi_value; let __nv = (__old | (((((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) & ((((67043328 as i32)) as i64)))) >> (((6 as i32)) as u32))) as u32))); hfi_value = __nv; __nv };
            { let __old = hfi_value; let __nv = (__old | (((((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) & ((4393751543808 as i64)))) >> (((12 as i32)) as u32))) as u32))); hfi_value = __nv; __nv };
        } else {
            return (0 as i32);
        }
    }
    rc = msm_vidc_packetize_control(inst, cap_id, (((10 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_conceal_color\0".as_ptr()) as *const u8));
    return rc;
}

