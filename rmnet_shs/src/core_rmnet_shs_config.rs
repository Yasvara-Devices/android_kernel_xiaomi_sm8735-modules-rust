// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_shs_config
// Source: qcom/opensource/datarmnet-ext/shs/rmnet_shs_config.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_shs_t0_trace_rmnet_shs_high"]
    fn trace_rmnet_shs_high(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET5fc54f7a13: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(DATARMNETe9173bbe0e);
__init.priority = (2 as i32);
__init } };
    pub static mut DATARMNETbc8418e817: [*mut u8; 7] = unsafe { { let mut __init: [*mut u8; 7] = core::mem::zeroed();
__init[0] = ((b"43a6b\0".as_ptr()) as *mut u8);
__init[1] = ((b"a2ce6\0".as_ptr()) as *mut u8);
__init[2] = ((b"d1ab1\0".as_ptr()) as *mut u8);
__init[3] = ((b"d879b\0".as_ptr()) as *mut u8);
__init[4] = ((b"ac626\0".as_ptr()) as *mut u8);
__init[5] = ((b"5cff7\0".as_ptr()) as *mut u8);
__init[6] = ((b"a586b\0".as_ptr()) as *mut u8);
__init } };
    pub static __param_arr_DATARMNETbc8418e817: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((7 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_charp))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETbc8418e817))) as *mut *mut u8)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETbc8418e817: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 98u8, 99u8, 56u8, 52u8, 49u8, 56u8, 101u8, 56u8, 49u8, 55u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETbc8418e817: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETbc8418e817))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETbc8418e817))) as *const kparam_array);
__init } };
    pub static DATARMNETf6217b20b8: rmnet_module_hook_register_info = unsafe { { let mut __init: rmnet_module_hook_register_info = core::mem::zeroed();
__init.hooknum = (3 as i32);
__init.func = ((DATARMNETf5821256ad as *const ()) as *mut core::ffi::c_void);
__init } };
    pub static mut DATARMNET2cb9ae589c: i32 = 0 as i32;
}
use __globals::DATARMNET5fc54f7a13;
use __globals::DATARMNETbc8418e817;
use __globals::__param_arr_DATARMNETbc8418e817;
use __globals::__param_str_DATARMNETbc8418e817;
use __globals::__param_DATARMNETbc8418e817;
use __globals::DATARMNETf6217b20b8;
use __globals::DATARMNET2cb9ae589c;

core::arch::global_asm!(".globl init_module\n.set init_module, DATARMNET163e93649e");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, DATARMNETf3298dab6f");

// source line 40
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn DATARMNET163e93649e() -> i32 {
    { {
}
_printk(((b"\x016%s(): Loaded rmnet SHS module \n\0".as_ptr()) as *const u8), ((b"DATARMNET163e93649e\0".as_ptr()) as *const u8)) };
    trace_rmnet_shs_high((0 as u8), (0 as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (DATARMNET0dbc627e8f()) != 0 {
        {
        }
    }
    return register_netdevice_notifier((((&raw mut (DATARMNET5fc54f7a13))) as *mut notifier_block));
}

// source line 47
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
pub unsafe extern "C" fn DATARMNETf3298dab6f() {
    trace_rmnet_shs_high((0 as u8), (((3 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    unregister_netdevice_notifier((((&raw mut (DATARMNET5fc54f7a13))) as *mut notifier_block));
    DATARMNETeabd69d1ab();
    { {
}
_printk(((b"\x016%s(): Exiting rmnet SHS module\n\0".as_ptr()) as *const u8), ((b"DATARMNETf3298dab6f\0".as_ptr()) as *const u8)) };
}

// source line 52
unsafe extern "C" fn DATARMNETe9173bbe0e(mut DATARMNET272c159b3c: *mut notifier_block, mut DATARMNET7f045a1e6e: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut dev: *mut net_device = netdev_notifier_info_to_dev(((data) as *const netdev_notifier_info));
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut ret: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    if (!(((strncmp((((((&raw mut (*(dev)).name)) as *mut u8)) as *const u8), ((b"rmnet_data\0".as_ptr()) as *const u8), (((10 as i32)) as u64))) == ((0 as i32))))) {
        return (0 as i32);
    }
    match ((DATARMNET7f045a1e6e) as i128) {
        2 => '__kf_sw_1: {
            DATARMNETd6ee05f1b4(dev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            { let __old = DATARMNET2cb9ae589c; let __nv = (__old).wrapping_sub(1); DATARMNET2cb9ae589c = __nv; __old };
            if (((!((DATARMNET2cb9ae589c) != 0))) && (((((DATARMNETecc0627c70).DATARMNETfc89d842ae) as i32)) != 0)) {
                let mut DATARMNET9f4bc49c6f: u32 = 0 as u32;
                { {
}
_printk(((b"\x016rmnet_shs deinit %s going down\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8)) };
                DATARMNET203752febd();
                DATARMNETa871eeb7e7();
                rmnet_module_hook_unregister_no_sync((((&raw const (DATARMNETf6217b20b8))) as *const rmnet_module_hook_register_info), (1 as i32));
                qmi_rmnet_ps_ind_deregister((((DATARMNETecc0627c70).port) as *mut core::ffi::c_void), (((&raw mut (DATARMNETecc0627c70).rmnet_idl_ind_cb)) as *mut qmi_rmnet_ps_ind));
                rmnet_map_dl_ind_deregister((DATARMNETecc0627c70).port, (((&raw mut (DATARMNETecc0627c70).DATARMNET08dbb5ab35)) as *mut rmnet_map_dl_ind));
                rmnet_map_pb_ind_deregister((DATARMNETecc0627c70).port, (((&raw mut (DATARMNETecc0627c70).DATARMNET6b783c98fe)) as *mut rmnet_map_pb_ind));
                DATARMNETeacad8334e();
                DATARMNET90fe3a4b56();
                DATARMNET9f4bc49c6f = DATARMNET02cdd9b125();
                if ((DATARMNETecc0627c70).DATARMNET9c869c1ec2) != 0 {
                    DATARMNET7fcf8c178f();
                }
                DATARMNETf7dcab9a9e();
                DATARMNET9297340f58(DATARMNET9f4bc49c6f);
                trace_rmnet_shs_high((0 as u8), (((1 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            { let __old = DATARMNET2cb9ae589c; let __nv = (__old).wrapping_add(1); DATARMNET2cb9ae589c = __nv; __old };
            if (((DATARMNET2cb9ae589c) != 0) && ((!(((DATARMNETecc0627c70).DATARMNETfc89d842ae) != 0)))) {
                { {
}
_printk(((b"\x016rmnet_shs initializing %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8)) };
                r#priv = ((netdev_priv(((dev) as *const net_device))) as *mut rmnet_priv);
                port = rmnet_get_port((*(r#priv)).real_dev);
                if (!(!(port).is_null())) {
                    { {
}
_printk(((b"\x013rmnet_shs: invalid rmnet_port\n\0".as_ptr()) as *const u8)) };
                    break '__kf_sw_1;
                }
                DATARMNET45d8cdb224((*(r#priv)).real_dev, dev);
                DATARMNET3ae0d614d6();
                DATARMNETe1f95274f1();
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (((!(((DATARMNETecc0627c70).DATARMNET9c869c1ec2) != 0))) && (((((DATARMNETecc0627c70).DATARMNETfc89d842ae) as i32)) != 0)) {
                port = (DATARMNETecc0627c70).port;
                if (!(!(port).is_null())) {
                    { {
}
_printk(((b"\x013rmnet_shs: invalid rmnet_cfg_port\n\0".as_ptr()) as *const u8)) };
                    break '__kf_sw_1;
                }
                ((DATARMNETecc0627c70).DATARMNET08dbb5ab35).priority = (((1 as i32)) as u8);
                ((DATARMNETecc0627c70).DATARMNET6b783c98fe).priority = (((1 as i32)) as u8);
                if ((((((*(port)).data_format) as u64)) & ((536870912 as u64)))) != 0 {
                    ((DATARMNETecc0627c70).DATARMNET08dbb5ab35).dl_hdr_handler_v2 = Some(DATARMNET78bb6be330);
                    ((DATARMNETecc0627c70).DATARMNET08dbb5ab35).dl_trl_handler_v2 = Some(DATARMNETf61cd23b90);
                    ((DATARMNETecc0627c70).DATARMNET6b783c98fe).pb_ind_handler = Some(DATARMNET4684d6c911);
                }
                ((DATARMNETecc0627c70).rmnet_idl_ind_cb).ps_on_handler = Some(DATARMNET7f1d9480cb);
                ((DATARMNETecc0627c70).rmnet_idl_ind_cb).ps_off_handler = Some(DATARMNETa4bd2ef52c);
                ret = rmnet_map_dl_ind_register(port, (((&raw mut (DATARMNETecc0627c70).DATARMNET08dbb5ab35)) as *mut rmnet_map_dl_ind));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s(): rmnet dl_ind registration fail\n\0".as_ptr()) as *const u8), ((b"DATARMNETe9173bbe0e\0".as_ptr()) as *const u8)) };
                }
                ret = rmnet_map_pb_ind_register(port, (((&raw mut (DATARMNETecc0627c70).DATARMNET6b783c98fe)) as *mut rmnet_map_pb_ind));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s(): rmnet pb_ind registration fail\n\0".as_ptr()) as *const u8), ((b"DATARMNETe9173bbe0e\0".as_ptr()) as *const u8)) };
                }
                ret = qmi_rmnet_ps_ind_register(((port) as *mut core::ffi::c_void), (((&raw mut (DATARMNETecc0627c70).rmnet_idl_ind_cb)) as *mut qmi_rmnet_ps_ind));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s(): rmnet ps_ind registration fail\n\0".as_ptr()) as *const u8), ((b"DATARMNETe9173bbe0e\0".as_ptr()) as *const u8)) };
                }
                DATARMNET7492293980(dev);
                DATARMNET039ac6d55d();
                DATARMNET0a6fb12cb2();
                DATARMNETe46c480d71();
                trace_rmnet_shs_high((0 as u8), (((1 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                DATARMNETa871eeb7e7();
                DATARMNET7520667b38();
                rmnet_module_hook_register((((&raw const (DATARMNETf6217b20b8))) as *const rmnet_module_hook_register_info), (1 as i32));
                DATARMNETed3cac41ac();
                (DATARMNETecc0627c70).DATARMNET9c869c1ec2 = (((1 as i32)) as u8);
                break '__kf_sw_1;
            }
            DATARMNET7492293980(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

