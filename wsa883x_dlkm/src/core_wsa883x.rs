// ===========================================================================
// LAYER 1: Module Core Logic — wsa883x
// Source: qcom/opensource/audio-kernel/asoc/codecs/wsa883x/wsa883x.c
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
    pub static reg_init: [wsa_reg_mask_val; 50] = unsafe { { let mut __init: [wsa_reg_mask_val; 50] = core::mem::zeroed();
__init[0].reg = (((13334 as i32)) as u16);
__init[0].mask = (((1 as i32)) as u8);
__init[0].val = (0 as u8);
__init[1].reg = (((12308 as i32)) as u16);
__init[1].mask = (((224 as i32)) as u8);
__init[1].val = (((64 as i32)) as u8);
__init[2].reg = (((12317 as i32)) as u16);
__init[2].mask = (((2 as i32)) as u8);
__init[2].val = (((2 as i32)) as u8);
__init[3].reg = (((13363 as i32)) as u16);
__init[3].mask = (((255 as i32)) as u8);
__init[3].val = (((10 as i32)) as u8);
__init[4].reg = (((13364 as i32)) as u16);
__init[4].mask = (((15 as i32)) as u8);
__init[4].val = (((8 as i32)) as u8);
__init[5].reg = (((13365 as i32)) as u16);
__init[5].mask = (((255 as i32)) as u8);
__init[5].val = (((243 as i32)) as u8);
__init[6].reg = (((13366 as i32)) as u16);
__init[6].mask = (((7 as i32)) as u8);
__init[6].val = (((7 as i32)) as u8);
__init[7].reg = (((13367 as i32)) as u16);
__init[7].mask = (((255 as i32)) as u8);
__init[7].val = (((121 as i32)) as u8);
__init[8].reg = (((13368 as i32)) as u16);
__init[8].mask = (((3 as i32)) as u8);
__init[8].val = (((2 as i32)) as u8);
__init[9].reg = (((13369 as i32)) as u16);
__init[9].mask = (((255 as i32)) as u8);
__init[9].val = (((11 as i32)) as u8);
__init[10].reg = (((13370 as i32)) as u16);
__init[10].mask = (((3 as i32)) as u8);
__init[10].val = (((2 as i32)) as u8);
__init[11].reg = (((13371 as i32)) as u16);
__init[11].mask = (((255 as i32)) as u8);
__init[11].val = (((138 as i32)) as u8);
__init[12].reg = (((13372 as i32)) as u16);
__init[12].mask = (((255 as i32)) as u8);
__init[12].val = (((155 as i32)) as u8);
__init[13].reg = (((13373 as i32)) as u16);
__init[13].mask = (((255 as i32)) as u8);
__init[13].val = (((104 as i32)) as u8);
__init[14].reg = (((13374 as i32)) as u16);
__init[14].mask = (((255 as i32)) as u8);
__init[14].val = (((84 as i32)) as u8);
__init[15].reg = (((13375 as i32)) as u16);
__init[15].mask = (((255 as i32)) as u8);
__init[15].val = (((242 as i32)) as u8);
__init[16].reg = (((13376 as i32)) as u16);
__init[16].mask = (((63 as i32)) as u8);
__init[16].val = (((32 as i32)) as u8);
__init[17].reg = (((13377 as i32)) as u16);
__init[17].mask = (((255 as i32)) as u8);
__init[17].val = (((131 as i32)) as u8);
__init[18].reg = (((13378 as i32)) as u16);
__init[18].mask = (((255 as i32)) as u8);
__init[18].val = (((127 as i32)) as u8);
__init[19].reg = (((13379 as i32)) as u16);
__init[19].mask = (((255 as i32)) as u8);
__init[19].val = (((157 as i32)) as u8);
__init[20].reg = (((13380 as i32)) as u16);
__init[20].mask = (((255 as i32)) as u8);
__init[20].val = (((130 as i32)) as u8);
__init[21].reg = (((13381 as i32)) as u16);
__init[21].mask = (((255 as i32)) as u8);
__init[21].val = (((139 as i32)) as u8);
__init[22].reg = (((13382 as i32)) as u16);
__init[22].mask = (((255 as i32)) as u8);
__init[22].val = (((155 as i32)) as u8);
__init[23].reg = (((13383 as i32)) as u16);
__init[23].mask = (((255 as i32)) as u8);
__init[23].val = (((63 as i32)) as u8);
__init[24].reg = (((12301 as i32)) as u16);
__init[24].mask = (((96 as i32)) as u8);
__init[24].val = (((32 as i32)) as u8);
__init[25].reg = (((13420 as i32)) as u16);
__init[25].mask = (((240 as i32)) as u8);
__init[25].val = (((144 as i32)) as u8);
__init[26].reg = (((13422 as i32)) as u16);
__init[26].mask = (((16 as i32)) as u8);
__init[26].val = (0 as u8);
__init[27].reg = (((12356 as i32)) as u16);
__init[27].mask = (((120 as i32)) as u8);
__init[27].val = (((64 as i32)) as u8);
__init[28].reg = (((13420 as i32)) as u16);
__init[28].mask = (((7 as i32)) as u8);
__init[28].val = (((2 as i32)) as u8);
__init[29].reg = (((13437 as i32)) as u16);
__init[29].mask = (((15 as i32)) as u8);
__init[29].val = (((15 as i32)) as u8);
__init[30].reg = (((13438 as i32)) as u16);
__init[30].mask = (((119 as i32)) as u8);
__init[30].val = (0 as u8);
__init[31].reg = (((13439 as i32)) as u16);
__init[31].mask = (((7 as i32)) as u8);
__init[31].val = (((1 as i32)) as u8);
__init[32].reg = (((13436 as i32)) as u16);
__init[32].mask = (((1 as i32)) as u8);
__init[32].val = (((1 as i32)) as u8);
__init[33].reg = (((13432 as i32)) as u16);
__init[33].mask = (((14 as i32)) as u8);
__init[33].val = (((10 as i32)) as u8);
__init[34].reg = (((13433 as i32)) as u16);
__init[34].mask = (((12 as i32)) as u8);
__init[34].val = (((12 as i32)) as u8);
__init[35].reg = (((13434 as i32)) as u16);
__init[35].mask = (((31 as i32)) as u8);
__init[35].val = (((2 as i32)) as u8);
__init[36].reg = (((13348 as i32)) as u16);
__init[36].mask = (((7 as i32)) as u8);
__init[36].val = (((2 as i32)) as u8);
__init[37].reg = (((13349 as i32)) as u16);
__init[37].mask = (((7 as i32)) as u8);
__init[37].val = (((2 as i32)) as u8);
__init[38].reg = (((13697 as i32)) as u16);
__init[38].mask = (((255 as i32)) as u8);
__init[38].val = (((73 as i32)) as u8);
__init[39].reg = (((13698 as i32)) as u16);
__init[39].mask = (((192 as i32)) as u8);
__init[39].val = (((128 as i32)) as u8);
__init[40].reg = (((13699 as i32)) as u16);
__init[40].mask = (((255 as i32)) as u8);
__init[40].val = (((201 as i32)) as u8);
__init[41].reg = (((13700 as i32)) as u16);
__init[41].mask = (((192 as i32)) as u8);
__init[41].val = (((64 as i32)) as u8);
__init[42].reg = (((13432 as i32)) as u16);
__init[42].mask = (((1 as i32)) as u8);
__init[42].val = (((1 as i32)) as u8);
__init[43].reg = (((12313 as i32)) as u16);
__init[43].mask = (((64 as i32)) as u8);
__init[43].val = (0 as u8);
__init[44].reg = (((12318 as i32)) as u16);
__init[44].mask = (((4 as i32)) as u8);
__init[44].val = (((4 as i32)) as u8);
__init[45].reg = (((12318 as i32)) as u16);
__init[45].mask = (((2 as i32)) as u8);
__init[45].val = (((2 as i32)) as u8);
__init[46].reg = (((12381 as i32)) as u16);
__init[46].mask = (((96 as i32)) as u8);
__init[46].val = (0 as u8);
__init[47].reg = (((13421 as i32)) as u16);
__init[47].mask = (((62 as i32)) as u8);
__init[47].val = (((32 as i32)) as u8);
__init[48].reg = (((12382 as i32)) as u16);
__init[48].mask = (((31 as i32)) as u8);
__init[48].val = (((27 as i32)) as u8);
__init[49].reg = (((12371 as i32)) as u16);
__init[49].mask = (((96 as i32)) as u8);
__init[49].val = (((96 as i32)) as u8);
__init } };
    pub static wsa883x_irqs: [regmap_irq; 10] = unsafe { { let mut __init: [regmap_irq; 10] = core::mem::zeroed();
__init[0].reg_offset = (0 as u32);
__init[0].mask = (((1 as i32)) as u32);
__init[1].reg_offset = (0 as u32);
__init[1].mask = (((2 as i32)) as u32);
__init[2].reg_offset = (0 as u32);
__init[2].mask = (((4 as i32)) as u32);
__init[3].reg_offset = (0 as u32);
__init[3].mask = (((8 as i32)) as u32);
__init[4].reg_offset = (0 as u32);
__init[4].mask = (((16 as i32)) as u32);
__init[5].reg_offset = (0 as u32);
__init[5].mask = (((32 as i32)) as u32);
__init[6].reg_offset = (0 as u32);
__init[6].mask = (((64 as i32)) as u32);
__init[7].reg_offset = (0 as u32);
__init[7].mask = (((128 as i32)) as u32);
__init[8].reg_offset = (((1 as i32)) as u32);
__init[8].mask = (((1 as i32)) as u32);
__init[9].reg_offset = (((1 as i32)) as u32);
__init[9].mask = (((2 as i32)) as u32);
__init } };
    pub static mut wsa883x_regmap_irq_chip: regmap_irq_chip = unsafe { { let mut __init: regmap_irq_chip = core::mem::zeroed();
__init.name = ((b"wsa883x\0".as_ptr()) as *const u8);
__init.irqs = (((&raw const (wsa883x_irqs))) as *const regmap_irq);
__init.num_irqs = (((10 as u64)) as i32);
__init.num_regs = (2 as i32);
__init.status_base = (((13443 as i32)) as u32);
__init.mask_base = (((13441 as i32)) as u32);
__init.ack_base = (((13445 as i32)) as u32);
regmap_irq_chip::__bf_set_use_ack(&raw mut __init, (((1 as i32)) as u32));
regmap_irq_chip::__bf_set_runtime_pm(&raw mut __init, (0 as u32));
__init.handle_post_irq = Some(wsa883x_handle_post_irq);
__init.irq_drv_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static codec_debug_write_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(codec_debug_open);
__init.write = Some(codec_debug_write);
__init } };
    pub static codec_debug_read_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(codec_debug_open);
__init.read = Some(codec_debug_read);
__init.write = Some(codec_debug_peek_write);
__init } };
    pub static codec_debug_dump_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(codec_debug_open);
__init.read = Some(codec_debug_dump);
__init } };
    pub static mut wsa_dev_mode_text: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"speaker\0".as_ptr()) as *const u8);
__init[1] = ((b"receiver\0".as_ptr()) as *const u8);
__init[2] = ((b"ultrasound\0".as_ptr()) as *const u8);
__init } };
    pub static wsa_dev_mode_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (wsa_dev_mode_text))) as *const *const u8);
__init } };
    pub static mut wsa_pa_gain_text: [*const u8; 17] = unsafe { { let mut __init: [*const u8; 17] = core::mem::zeroed();
__init[0] = ((b"G_21_DB\0".as_ptr()) as *const u8);
__init[1] = ((b"G_19P5_DB\0".as_ptr()) as *const u8);
__init[2] = ((b"G_18_DB\0".as_ptr()) as *const u8);
__init[3] = ((b"G_16P5_DB\0".as_ptr()) as *const u8);
__init[4] = ((b"G_15_DB\0".as_ptr()) as *const u8);
__init[5] = ((b"G_13P5_DB\0".as_ptr()) as *const u8);
__init[6] = ((b"G_12_DB\0".as_ptr()) as *const u8);
__init[7] = ((b"G_10P5_DB\0".as_ptr()) as *const u8);
__init[8] = ((b"G_9_DB\0".as_ptr()) as *const u8);
__init[9] = ((b"G_7P5_DB\0".as_ptr()) as *const u8);
__init[10] = ((b"G_6_DB\0".as_ptr()) as *const u8);
__init[11] = ((b"G_4P5_DB\0".as_ptr()) as *const u8);
__init[12] = ((b"G_3_DB\0".as_ptr()) as *const u8);
__init[13] = ((b"G_1P5_DB\0".as_ptr()) as *const u8);
__init[14] = ((b"G_0_DB\0".as_ptr()) as *const u8);
__init[15] = ((b"N_1P5_DB\0".as_ptr()) as *const u8);
__init[16] = ((b"N_3_DB\0".as_ptr()) as *const u8);
__init } };
    pub static wsa_pa_gain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((17 as u64)) as u32);
__init.texts = (((&raw mut (wsa_pa_gain_text))) as *const *const u8);
__init } };
    pub static mut wsa883x_codec_info_ops: snd_info_entry_ops = unsafe { { let mut __init: snd_info_entry_ops = core::mem::zeroed();
__init.read = Some(wsa883x_codec_version_read);
__init } };
    pub static mut wsa883x_variant_ops: snd_info_entry_ops = unsafe { { let mut __init: snd_info_entry_ops = core::mem::zeroed();
__init.read = Some(wsa883x_variant_read);
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_1: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (((!((0 as u32)))) as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_2: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (((!((0 as u32)))) as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_3: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (4 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_4: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_5: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_6: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static wsa883x_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 9]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 9]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"WSA PA Gain\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(wsa_pa_gain_get);
(*__p)[0].put = Some(wsa_pa_gain_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (wsa_pa_gain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"WSA PA Mute\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(wsa883x_get_mute);
(*__p)[1].put = Some(wsa883x_set_mute);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"WSA Temp\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(wsa_get_temp);
(*__p)[2].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"WSA Get DevNum\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(wsa883x_get_dev_num);
(*__p)[3].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"WSA MODE\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_enum_double);
(*__p)[4].get = Some(wsa_dev_mode_get);
(*__p)[4].put = Some(wsa_dev_mode_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (wsa_dev_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"COMP Offset\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(wsa883x_get_comp_offset);
(*__p)[5].put = Some(wsa883x_set_comp_offset);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"COMP Switch\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(wsa883x_get_compander);
(*__p)[6].put = Some(wsa883x_set_compander);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_4))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"VISENSE Switch\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(wsa883x_get_visense);
(*__p)[7].put = Some(wsa883x_set_visense);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_5))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[8].iface = (2 as i32);
(*__p)[8].name = ((b"External VDD_SPK\0".as_ptr()) as *const u8);
(*__p)[8].info = Some(snd_soc_info_volsw);
(*__p)[8].get = Some(wsa883x_get_ext_vdd_spk);
(*__p)[8].put = Some(wsa883x_put_ext_vdd_spk);
*((&raw mut (*__p)[8].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_6))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_7: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static swr_dac_port: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_7))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static wsa883x_dapm_widgets: [snd_soc_dapm_widget; 3] = unsafe { { let mut __init: [snd_soc_dapm_widget; 3] = core::mem::zeroed();
__init[0].id = (0 as u32);
__init[0].name = ((b"IN\0".as_ptr()) as *const u8);
__init[0].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[0].num_kcontrols = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[1].id = (((5 as i32)) as u32);
__init[1].name = ((b"SWR DAC_Port\0".as_ptr()) as *const u8);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[1].mask = (((1 as i32)) as u32);
__init[1].shift = (0 as u8);
__init[1].on_val = (((1 as i32)) as u32);
__init[1].off_val = (0 as u32);
__init[1].kcontrol_news = (((((&raw const (swr_dac_port))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[1].num_kcontrols = (((1 as u64)) as i32);
__init[1].event = Some(wsa883x_enable_swr_dac_port);
__init[1].event_flags = (((15 as i32)) as u16);
__init[2].id = (((14 as i32)) as u32);
__init[2].name = ((b"SPKR\0".as_ptr()) as *const u8);
__init[2].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[2].num_kcontrols = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[2].event = Some(wsa883x_spkr_event);
__init[2].event_flags = (((6 as i32)) as u16);
__init } };
    pub static wsa883x_audio_map: [snd_soc_dapm_route; 2] = unsafe { { let mut __init: [snd_soc_dapm_route; 2] = core::mem::zeroed();
__init[0].sink = ((b"SWR DAC_Port\0".as_ptr()) as *const u8);
__init[0].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[0].source = ((b"IN\0".as_ptr()) as *const u8);
__init[1].sink = ((b"SPKR\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"SWR DAC_Port\0".as_ptr()) as *const u8);
__init } };
    pub static soc_codec_dev_wsa883x_wsa: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = ((b"\0".as_ptr()) as *const u8);
__init.probe = Some(wsa883x_codec_probe);
__init.remove = Some(wsa883x_codec_remove);
__init.controls = (((((&raw const (wsa883x_snd_controls))) as *const [snd_kcontrol_new; 9])) as *const snd_kcontrol_new);
__init.num_controls = (((9 as u64)) as u32);
__init.dapm_widgets = (((&raw const (wsa883x_dapm_widgets))) as *const snd_soc_dapm_widget);
__init.num_dapm_widgets = (((3 as u64)) as u32);
__init.dapm_routes = (((&raw const (wsa883x_audio_map))) as *const snd_soc_dapm_route);
__init.num_dapm_routes = (((2 as u64)) as u32);
__init.suspend = Some(wsa883x_soc_codec_suspend);
__init.resume = Some(wsa883x_soc_codec_resume);
__init } };
    pub static mut wsa_dai: [snd_soc_dai_driver; 1] = unsafe { { let mut __init: [snd_soc_dai_driver; 1] = core::mem::zeroed();
__init[0].name = ((b"\0".as_ptr()) as *const u8);
__init[0].playback.stream_name = ((b"\0".as_ptr()) as *const u8);
__init[0].playback.rates = (32490 as u32);
__init[0].playback.formats = (4294968388 as u64);
__init[0].playback.rate_max = (((192000 as i32)) as u32);
__init[0].playback.rate_min = (((8000 as i32)) as u32);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((2 as i32)) as u32);
__init } };
    pub static wsa883x_proc_ops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(wsa883x_proc_read);
__init } };
    pub static wsa883x_swr_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend_late = Some(wsa883x_swr_suspend);
__init.resume_early = Some(wsa883x_swr_resume);
__init } };
    pub static wsa883x_swr_id: [swr_device_id; 3] = unsafe { { let mut __init: [swr_device_id; 3] = core::mem::zeroed();
__init[0].name[0] = 119u8;
__init[0].name[1] = 115u8;
__init[0].name[2] = 97u8;
__init[0].name[3] = 56u8;
__init[0].name[4] = 56u8;
__init[0].name[5] = 51u8;
__init[0].name[6] = 120u8;
__init[0].driver_data = (0 as u64);
__init[1].name[0] = 119u8;
__init[1].name[1] = 115u8;
__init[1].name[2] = 97u8;
__init[1].name[3] = 56u8;
__init[1].name[4] = 56u8;
__init[1].name[5] = 51u8;
__init[1].name[6] = 120u8;
__init[1].name[7] = 95u8;
__init[1].name[8] = 50u8;
__init[1].driver_data = (0 as u64);
__init } };
    pub static wsa883x_swr_dt_match: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 119u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 97u8;
__init[0].compatible[8] = 56u8;
__init[0].compatible[9] = 56u8;
__init[0].compatible[10] = 51u8;
__init[0].compatible[11] = 120u8;
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 119u8;
__init[1].compatible[6] = 115u8;
__init[1].compatible[7] = 97u8;
__init[1].compatible[8] = 56u8;
__init[1].compatible[9] = 56u8;
__init[1].compatible[10] = 51u8;
__init[1].compatible[11] = 120u8;
__init[1].compatible[12] = 95u8;
__init[1].compatible[13] = 50u8;
__init } };
    pub static mut wsa883x_swr_driver: swr_driver = unsafe { { let mut __init: swr_driver = core::mem::zeroed();
__init.driver.name = ((b"wsa883x\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (wsa883x_swr_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (wsa883x_swr_dt_match))) as *const of_device_id);
__init.probe = Some(wsa883x_swr_probe);
__init.remove = Some(wsa883x_swr_remove);
__init.id_table = (((&raw const (wsa883x_swr_id))) as *const swr_device_id);
__init } };
}
use __globals::reg_init;
use __globals::wsa883x_irqs;
use __globals::wsa883x_regmap_irq_chip;
use __globals::codec_debug_write_ops;
use __globals::codec_debug_read_ops;
use __globals::codec_debug_dump_ops;
use __globals::wsa_dev_mode_text;
use __globals::wsa_dev_mode_enum;
use __globals::wsa_pa_gain_text;
use __globals::wsa_pa_gain_enum;
use __globals::wsa883x_codec_info_ops;
use __globals::wsa883x_variant_ops;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::__kforge_cl_4;
use __globals::__kforge_cl_5;
use __globals::__kforge_cl_6;
use __globals::wsa883x_snd_controls;
use __globals::__kforge_cl_7;
use __globals::swr_dac_port;
use __globals::wsa883x_dapm_widgets;
use __globals::wsa883x_audio_map;
use __globals::soc_codec_dev_wsa883x_wsa;
use __globals::wsa_dai;
use __globals::wsa883x_proc_ops;
use __globals::wsa883x_swr_pm_ops;
use __globals::wsa883x_swr_id;
use __globals::wsa883x_swr_dt_match;
use __globals::wsa883x_swr_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, wsa883x_swr_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, wsa883x_swr_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wsa883x_codec_info_create_codec_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wsa883x_codec_info_create_codec_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wsa883x_codec_get_dev_num: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wsa883x_codec_get_dev_num ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wsa883x_set_channel_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wsa883x_set_channel_map ; .previous");

// source line 204
unsafe extern "C" fn wsa883x_handle_post_irq(mut data: *mut core::ffi::c_void) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = ((data) as *mut wsa883x_priv);
    let mut sts1: u32 = (0 as u32);
    let mut sts2: u32 = (0 as u32);
    regmap_read((*(wsa883x)).regmap, (((13443 as i32)) as u32), (((&raw mut (sts1))) as *mut u32));
    regmap_read((*(wsa883x)).regmap, (((13444 as i32)) as u32), (((&raw mut (sts2))) as *mut u32));
    (*((*(wsa883x)).swr_slave)).slave_irq_pending = ((if (((sts1) != 0) || ((sts2) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
    return (1 as i32);
}

// source line 219
unsafe extern "C" fn codec_debug_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 225
unsafe extern "C" fn get_parameters(mut buf: *mut u8, mut param1: *mut u32, mut num_of_par: i32) -> i32 {
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut base: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    token = strsep((((&raw mut (buf))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < (num_of_par))) { break '__kf_loop_1; }
            if !(token).is_null() {
                if (((((((*(token).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((120 as i32)))) || ((((((*(token).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((88 as i32))))) {
                    base = (16 as i32);
                } else {
                    base = (10 as i32);
                }
                if ((kstrtou32(((token) as *const u8), ((base) as u32), ((((param1).wrapping_offset((cnt) as isize))) as *mut u32))) != ((0 as i32))) {
                    return ((22 as i32)).wrapping_neg();
                }
                token = strsep((((&raw mut (buf))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
            } else {
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 249
unsafe extern "C" fn is_swr_slave_reg_readable(mut reg: i32) -> bool {
    let mut ret: i32 = (1 as i32);
    if ((((((((((((((((((((((((((((((((((((((((((((reg) > ((70 as i32)))) && (((reg) < ((74 as i32)))))) || (((((reg) > ((74 as i32)))) && (((reg) < ((80 as i32)))))))) || (((((reg) > ((85 as i32)))) && (((reg) < ((208 as i32)))))))) || (((((reg) > ((208 as i32)))) && (((reg) < ((224 as i32)))))))) || (((((reg) > ((224 as i32)))) && (((reg) < ((240 as i32)))))))) || (((((reg) > ((240 as i32)))) && (((reg) < ((256 as i32)))))))) || (((((reg) > ((261 as i32)))) && (((reg) < ((288 as i32)))))))) || (((((reg) > ((517 as i32)))) && (((reg) < ((544 as i32)))))))) || (((((reg) > ((773 as i32)))) && (((reg) < ((800 as i32)))))))) || (((((reg) > ((1029 as i32)))) && (((reg) < ((1056 as i32)))))))) || (((((reg) > ((296 as i32)))) && (((reg) < ((304 as i32)))))))) || (((((reg) > ((552 as i32)))) && (((reg) < ((560 as i32)))))))) || (((((reg) > ((808 as i32)))) && (((reg) < ((816 as i32)))))))) || (((((reg) > ((1064 as i32)))) && (((reg) < ((1072 as i32)))))))) || (((((reg) > ((312 as i32)))) && (((reg) < ((517 as i32)))))))) || (((((reg) > ((568 as i32)))) && (((reg) < ((773 as i32)))))))) || (((((reg) > ((824 as i32)))) && (((reg) < ((1029 as i32)))))))) || (((((reg) > ((1029 as i32)))) && (((reg) < ((3840 as i32)))))))) || (((((reg) > ((3845 as i32)))) && (((reg) < ((3872 as i32)))))))) || (((((reg) > ((3877 as i32)))) && (((reg) < ((3888 as i32)))))))) || (((((reg) > ((3893 as i32)))) && (((reg) < ((8192 as i32))))))) {
        ret = (0 as i32);
    }
    return (ret) != 0;
}

// source line 279
unsafe extern "C" fn swr_slave_reg_show(mut pdev: *mut swr_device, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut reg_val: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut total: i64 = 0 as i64;
    let mut tmp_buf: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    '__lbl_copy_err: {
        total = (0 as i64);
        if (((!(!(ubuf).is_null()))) || ((!(!(ppos).is_null())))) {
            return (0 as i64);
        }
        {
            i = (({ let __a: i32 = (((*(ppos))) as i32); let __b: i32 = (12 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((64 as i32)));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= ((8201 as i32)))) { break '__kf_loop_1; }
                if (!(is_swr_slave_reg_readable(i))) {
                    continue '__kf_loop_1;
                }
                swr_read(pdev, (*(pdev)).dev_num, ((i) as u16), (((((&raw mut (reg_val))) as *mut i32)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
                len = snprintf((((&raw mut (tmp_buf))) as *mut u8), (20u64), ((b"0x%.3x: 0x%.2x\n\0".as_ptr()) as *const u8), i, ((reg_val) & ((255 as i32))));
                if ((len) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: fail to fill the buffer\n\0".as_ptr()) as *const u8), ((b"swr_slave_reg_show\0".as_ptr()) as *const u8)) };
                    total = ((((14 as i32)).wrapping_neg()) as i64);
                    break '__lbl_copy_err;
                }
                if ((((((total).wrapping_add(((len) as i64)))) as u64)) >= (((count).wrapping_sub((((1 as i32)) as u64))))) {
                    break '__kf_loop_1;
                }
                if (copy_to_user((((ubuf).wrapping_offset((total) as isize)) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
                    { {
}
_printk(((b"\x013%s: fail to copy reg dump\n\0".as_ptr()) as *const u8), ((b"swr_slave_reg_show\0".as_ptr()) as *const u8)) };
                    total = ((((14 as i32)).wrapping_neg()) as i64);
                    break '__lbl_copy_err;
                }
                { let __old = total; let __nv = __old.wrapping_add(((len) as i64)); total = __nv; __nv };
                { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
            }
        }
    } // label: copy_err
    (*(ppos)) = (((98412 as i32)) as i64);
    return total;
    0 as i64
}

// source line 317
unsafe extern "C" fn codec_debug_dump(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return swr_slave_reg_show(pdev, ubuf, count, ppos);
}

// source line 335
unsafe extern "C" fn codec_debug_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut wsa883x: *mut wsa883x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wsa883x = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    snprintf((((&raw mut (lbuf))) as *mut u8), (8u64), ((b"0x%x\n\0".as_ptr()) as *const u8), (((*(wsa883x)).read_data) & ((((255 as i32)) as u32))));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (lbuf))) as *mut u8)) as *const core::ffi::c_void), strnlen((((((&raw mut (lbuf))) as *mut u8)) as *const u8), (((7 as i32)) as u64)));
}

// source line 363
unsafe extern "C" fn codec_debug_peek_write(mut file: *mut file, mut ubuf: *const u8, mut cnt: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut rc: i32 = (0 as i32);
    let mut param: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut wsa883x: *mut wsa883x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv);
    if (((((((!((cnt) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wsa883x = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((cnt) > ((31 as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    rc = ((copy_from_user((((((&raw mut (lbuf))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), cnt)) as i32);
    if (rc) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (lbuf))) as *mut u8)).wrapping_offset((cnt) as isize)) = (0 as u8);
    rc = get_parameters((((&raw mut (lbuf))) as *mut u8), (((&raw mut (param))) as *mut u32), (1 as i32));
    if (!((((((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) <= ((((8201 as i32)) as u32)))) && (((rc) == ((0 as i32))))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    swr_read(pdev, (*(pdev)).dev_num, (((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u16), (((((&raw mut (*(wsa883x)).read_data)) as *mut u32)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    if ((rc) == ((0 as i32))) {
        rc = ((cnt) as i32);
    } else {
        { {
}
_printk(((b"\x013%s: rc = %d\n\0".as_ptr()) as *const u8), ((b"codec_debug_peek_write\0".as_ptr()) as *const u8), rc) };
    }
    return ((rc) as i64);
}

// source line 406
unsafe extern "C" fn codec_debug_write(mut file: *mut file, mut ubuf: *const u8, mut cnt: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut rc: i32 = (0 as i32);
    let mut param: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    if (((((!(!(file).is_null()))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((cnt) > ((31 as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    rc = ((copy_from_user((((((&raw mut (lbuf))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), cnt)) as i32);
    if (rc) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (lbuf))) as *mut u8)).wrapping_offset((cnt) as isize)) = (0 as u8);
    rc = get_parameters((((&raw mut (lbuf))) as *mut u8), (((&raw mut (param))) as *mut u32), (2 as i32));
    if (!((((((((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) <= ((((8201 as i32)) as u32)))) && ((((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) <= ((((255 as i32)) as u32)))))) && (((rc) == ((0 as i32))))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    swr_write(pdev, (*(pdev)).dev_num, (((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u16), (((((((((&raw mut (param))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void));
    if ((rc) == ((0 as i32))) {
        rc = ((cnt) as i32);
    } else {
        { {
}
_printk(((b"\x013%s: rc = %d\n\0".as_ptr()) as *const u8), ((b"codec_debug_write\0".as_ptr()) as *const u8), rc) };
    }
    return ((rc) as i64);
}

// source line 459
unsafe extern "C" fn wsa883x_regcache_sync(mut wsa883x: *mut wsa883x_priv) {
    mutex_lock((((&raw mut (*(wsa883x)).res_lock)) as *mut mutex));
    regcache_mark_dirty((*(wsa883x)).regmap);
    regcache_sync((*(wsa883x)).regmap);
    mutex_unlock((((&raw mut (*(wsa883x)).res_lock)) as *mut mutex));
}

// source line 467
unsafe extern "C" fn wsa883x_saf2war_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_saf2war_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_saf2war_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 474
unsafe extern "C" fn wsa883x_war2saf_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_war2saf_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_war2saf_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 481
unsafe extern "C" fn wsa883x_otp_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_otp_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_otp_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 488
unsafe extern "C" fn wsa883x_ocp_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_ocp_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_ocp_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 495
unsafe extern "C" fn wsa883x_clip_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_clip_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_clip_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 502
unsafe extern "C" fn wsa883x_pdm_wd_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_pdm_wd_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_pdm_wd_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 509
unsafe extern "C" fn wsa883x_clk_wd_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_clk_wd_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_clk_wd_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 516
unsafe extern "C" fn wsa883x_ext_int_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_ext_int_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_ext_int_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 523
unsafe extern "C" fn wsa883x_uvlo_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_uvlo_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_uvlo_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 530
unsafe extern "C" fn wsa883x_pa_on_err_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut pa_fsm_sta: u8 = (0 as u8);
    let mut pa_fsm_err: u8 = (0 as u8);
    let mut wsa883x: *mut wsa883x_priv = ((data) as *mut wsa883x_priv);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    if (!(!(wsa883x).is_null())) {
        return (0 as u32);
    }
    component = (*(wsa883x)).component;
    if (!(!(component).is_null())) {
        return (0 as u32);
    }
    pa_fsm_sta = ((((snd_soc_component_read(component, (((13331 as i32)) as u32))) & ((((112 as i32)) as u32)))) as u8);
    if (pa_fsm_sta) != 0 {
        pa_fsm_err = ((snd_soc_component_read(component, (((13332 as i32)) as u32))) as u8);
    }
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_pa_on_err_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa883x_pa_on_err_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
    snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
    return (((1 as i32)) as u32);
}

// source line 575
unsafe extern "C" fn wsa_dev_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa883x)).dev_mode) as i64);
    {  };
    return (0 as i32);
}

// source line 590
unsafe extern "C" fn wsa_dev_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    {  };
    (*(wsa883x)).dev_mode = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    return (0 as i32);
}

// source line 614
unsafe extern "C" fn wsa_pa_gain_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa883x)).pa_gain) as i64);
    {  };
    return (0 as i32);
}

// source line 629
unsafe extern "C" fn wsa_pa_gain_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    {  };
    (*(wsa883x)).pa_gain = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u8);
    if (!((*(wsa883x)).comp_enable)) {
        snd_soc_component_update_bits(component, (((13421 as i32)) as u32), (((62 as i32)) as u32), (((((((*(wsa883x)).pa_gain) as i32)) << (((1 as i32)) as u32))) as u32));
    }
    return (0 as i32);
}

// source line 648
unsafe extern "C" fn wsa883x_get_mute(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa883x)).pa_mute) as i64);
    return (0 as i32);
}

// source line 660
unsafe extern "C" fn wsa883x_set_mute(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    (*(wsa883x)).pa_mute = value;
    return (0 as i32);
}

// source line 676
unsafe extern "C" fn wsa_get_temp(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut temp: i32 = (0 as i32);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        temp = (*(wsa883x)).curr_temp;
    } else {
        wsa883x_get_temperature(component, (((&raw mut (temp))) as *mut i32));
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((temp) as i64);
    return (0 as i32);
}

// source line 694
unsafe extern "C" fn wsa883x_codec_version_read(mut entry: *mut snd_info_entry, mut file_private_data: *mut core::ffi::c_void, mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: i64) -> i64 {
    let mut wsa883x: *mut wsa883x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv);
    let mut buffer: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: i32 = (0 as i32);
    wsa883x = (((*(entry)).private_data) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        { {
}
_printk(((b"\x013%s: wsa883x priv is null\n\0".as_ptr()) as *const u8), ((b"wsa883x_codec_version_read\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match (((*(wsa883x)).version) as i128) {
        0 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WSA883X_1_0\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WSA883X_1_1\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"VER_UNDEFINED\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, (((&raw mut (pos))) as *mut i64), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 727
unsafe extern "C" fn wsa883x_variant_read(mut entry: *mut snd_info_entry, mut file_private_data: *mut core::ffi::c_void, mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: i64) -> i64 {
    let mut wsa883x: *mut wsa883x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv);
    let mut buffer: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: i32 = (0 as i32);
    wsa883x = (((*(entry)).private_data) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        { {
}
_printk(((b"\x013%s: wsa883x priv is null\n\0".as_ptr()) as *const u8), ((b"wsa883x_variant_read\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match (((*(wsa883x)).variant) as i128) {
        0 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WSA8830\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        1 | 5 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WSA8835\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WSA8832\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"UNDEFINED\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, (((&raw mut (pos))) as *mut i64), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wsa883x_codec_info_create_codec_entry(mut codec_root: *mut snd_info_entry, mut component: *mut snd_soc_component) -> i32 {
    let mut version_entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut variant_entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut wsa883x: *mut wsa883x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    let mut name: [u8; 80] = core::mem::zeroed::<[u8; 80]>();
    if (((!(!(codec_root).is_null()))) || ((!(!(component).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    wsa883x = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    if !((*(wsa883x)).entry).is_null() {
        {  };
        return (0 as i32);
    }
    card = (*(component)).card;
    snprintf((((&raw mut (name))) as *mut u8), (80u64), ((b"%s.%llx\0".as_ptr()) as *const u8), ((b"wsa883x\0".as_ptr()) as *mut u8), (*((*(wsa883x)).swr_slave)).addr);
    (*(wsa883x)).entry = snd_info_create_module_entry((*(codec_root)).module, (((((&raw mut (name))) as *mut u8)) as *const u8), codec_root);
    if (!(!((*(wsa883x)).entry).is_null())) {
        {  };
        return ((12 as i32)).wrapping_neg();
    }
    (*((*(wsa883x)).entry)).mode = (((16749 as i32)) as u16);
    if ((snd_info_register((*(wsa883x)).entry)) < ((0 as i32))) {
        snd_info_free_entry((*(wsa883x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    version_entry = snd_info_create_card_entry((*(card)).snd_card, ((b"version\0".as_ptr()) as *const u8), (*(wsa883x)).entry);
    if (!(!(version_entry).is_null())) {
        {  };
        snd_info_free_entry((*(wsa883x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(version_entry)).private_data = ((wsa883x) as *mut core::ffi::c_void);
    (*(version_entry)).size = (((32 as i32)) as i64);
    (*(version_entry)).content = (((1 as i32)) as u16);
    ((*(version_entry)).c).ops = (((((&raw mut (wsa883x_codec_info_ops))) as *mut snd_info_entry_ops)) as *const snd_info_entry_ops);
    if ((snd_info_register(version_entry)) < ((0 as i32))) {
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(wsa883x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(wsa883x)).version_entry = version_entry;
    variant_entry = snd_info_create_card_entry((*(card)).snd_card, ((b"variant\0".as_ptr()) as *const u8), (*(wsa883x)).entry);
    if (!(!(variant_entry).is_null())) {
        {  };
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(wsa883x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(variant_entry)).private_data = ((wsa883x) as *mut core::ffi::c_void);
    (*(variant_entry)).size = (((32 as i32)) as i64);
    (*(variant_entry)).content = (((1 as i32)) as u16);
    ((*(variant_entry)).c).ops = (((((&raw mut (wsa883x_variant_ops))) as *mut snd_info_entry_ops)) as *const snd_info_entry_ops);
    if ((snd_info_register(variant_entry)) < ((0 as i32))) {
        snd_info_free_entry(variant_entry);
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(wsa883x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(wsa883x)).variant_entry = variant_entry;
    return (0 as i32);
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wsa883x_codec_get_dev_num(mut component: *mut snd_soc_component) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wsa883x = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        { {
}
_printk(((b"\x013%s: wsa883x component is NULL\n\0".as_ptr()) as *const u8), ((b"wsa883x_codec_get_dev_num\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(wsa883x)).swr_slave)).dev_num) as i32);
}

// source line 888
unsafe extern "C" fn wsa883x_get_dev_num(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wsa883x = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        { {
}
_printk(((b"\x013%s: wsa883x component is NULL\n\0".as_ptr()) as *const u8), ((b"wsa883x_get_dev_num\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((*(wsa883x)).swr_slave)).dev_num) as i64);
    return (0 as i32);
}

// source line 908
unsafe extern "C" fn wsa883x_get_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa883x)).comp_enable) as i64);
    return (0 as i32);
}

// source line 919
unsafe extern "C" fn wsa883x_set_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    (*(wsa883x)).comp_enable = (value) != 0;
    return (0 as i32);
}

// source line 933
unsafe extern "C" fn wsa883x_get_comp_offset(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa883x)).comp_offset) as i64);
    return (0 as i32);
}

// source line 944
unsafe extern "C" fn wsa883x_set_comp_offset(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    (*(wsa883x)).comp_offset = value;
    return (0 as i32);
}

// source line 958
unsafe extern "C" fn wsa883x_get_visense(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa883x)).visense_enable) as i64);
    return (0 as i32);
}

// source line 969
unsafe extern "C" fn wsa883x_set_visense(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    (*(wsa883x)).visense_enable = (value) != 0;
    return (0 as i32);
}

// source line 983
unsafe extern "C" fn wsa883x_get_ext_vdd_spk(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa883x)).ext_vdd_spk) as i64);
    return (0 as i32);
}

// source line 995
unsafe extern "C" fn wsa883x_put_ext_vdd_spk(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    (*(wsa883x)).ext_vdd_spk = (value) != 0;
    return (0 as i32);
}

// source line 1043
unsafe extern "C" fn wsa883x_set_port(mut component: *mut snd_soc_component, mut port_idx: i32, mut port_id: *mut u8, mut num_ch: *mut u8, mut ch_mask: *mut u8, mut ch_rate: *mut u32, mut port_type: *mut u8) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    (*(port_id)) = ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).port_id;
    (*(num_ch)) = ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).num_ch;
    (*(ch_mask)) = ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).ch_mask;
    (*(ch_rate)) = ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).ch_rate;
    (*(port_type)) = ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).port_type;
    return (0 as i32);
}

// source line 1057
unsafe extern "C" fn wsa883x_enable_swr_dac_port(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut port_id: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut num_ch: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ch_mask: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ch_rate: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut port_type: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut num_port: u8 = (0 as u8);
    {  };
    if ((wsa883x) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wsa883x_set_port(component, (0 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
            if (((*(wsa883x)).dev_mode) == ((1 as i32))) {
                (*((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize)) = (((4800000 as i32)) as u32);
            }
            { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
            if (*(wsa883x)).comp_enable {
                wsa883x_set_port(component, (1 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                set_bit((0 as i64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            if (*(wsa883x)).visense_enable {
                wsa883x_set_port(component, (3 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                set_bit((((1 as i32)) as i64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            swr_connect_port((*(wsa883x)).swr_slave, (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), num_port, (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            set_bit((0 as i64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wsa883x_set_port(component, (0 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
            { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
            if ((((((*(wsa883x)).comp_enable) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wsa883x_set_port(component, (1 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                clear_bit((0 as i64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            if ((((((*(wsa883x)).visense_enable) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wsa883x_set_port(component, (3 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                clear_bit((((1 as i32)) as i64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            swr_disconnect_port((*(wsa883x)).swr_slave, (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), num_port, (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (swr_set_device_group((*(wsa883x)).swr_slave, (0 as u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: set num ch failed\n\0".as_ptr()) as *const u8), ((b"wsa883x_enable_swr_dac_port\0".as_ptr()) as *const u8));
 };
            }
            swr_slvdev_datapath_control((*(wsa883x)).swr_slave, (*((*(wsa883x)).swr_slave)).dev_num, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1151
unsafe extern "C" fn wsa883x_spkr_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    {  };
    match ((event) as i128) {
        2 => '__kf_sw_1: {
            if (((*(wsa883x)).dev_mode) == ((1 as i32))) {
                snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                snd_soc_component_update_bits(component, (((12345 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
                snd_soc_component_update_bits(component, (((13420 as i32)) as u32), (((240 as i32)) as u32), (0 as u32));
            } else {
                if (((*(wsa883x)).dev_mode) == ((0 as i32))) {
                    snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((12345 as i32)) as u32), (((8 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((13420 as i32)) as u32), (((240 as i32)) as u32), (((144 as i32)) as u32));
                }
            }
            swr_slvdev_datapath_control((*(wsa883x)).swr_slave, (*((*(wsa883x)).swr_slave)).dev_num, ((1 as i32)) != 0);
            usleep_range((((250 as i32)) as u64), (((300 as i32)) as u64));
            snd_soc_component_update_bits(component, (((13421 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            usleep_range((((250 as i32)) as u64), (((300 as i32)) as u64));
            swr_remove_from_group((*(wsa883x)).swr_slave, (*((*(wsa883x)).swr_slave)).dev_num);
            if ((((((*(wsa883x)).comp_enable) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                snd_soc_component_update_bits(component, (((13420 as i32)) as u32), (((7 as i32)) as u32), (((*(wsa883x)).comp_offset) as u32));
            }
            wcd_enable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (9 as i32));
            wcd_enable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (8 as i32));
            wcd_enable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (0 as i32));
            wcd_enable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (1 as i32));
            wcd_enable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (2 as i32));
            wcd_enable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (3 as i32));
            wcd_enable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (6 as i32));
            snd_soc_component_update_bits(component, (((13350 as i32)) as u32), (((14 as i32)) as u32), (((6 as i32)) as u32));
            snd_soc_component_update_bits(component, (((13350 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (((((*(wsa883x)).pdm_wd_enabled) as i32)) != 0)) {
                wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (5 as i32));
                (*(wsa883x)).pdm_wd_enabled = ((0 as i32)) != 0;
            }
            snd_soc_component_update_bits(component, (((13350 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((13350 as i32)) as u32), (((14 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((13387 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (6 as i32));
            wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (3 as i32));
            wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (2 as i32));
            wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (1 as i32));
            wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (0 as i32));
            wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (8 as i32));
            wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (9 as i32));
            clear_bit((0 as i64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *mut u64));
            clear_bit((((2 as i32)) as i64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wsa883x_set_channel_map(mut component: *mut snd_soc_component, mut port: *mut u8, mut num_port: u8, mut ch_mask: *mut u32, mut ch_rate: *mut u32, mut port_type: *mut u8) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut i: i32 = 0 as i32;
    if (((((((!(!(port).is_null()))) || ((!(!(ch_mask).is_null()))))) || ((!(!(ch_rate).is_null()))))) || (((((num_port) as i32)) > ((4 as i32))))) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid port=%pK, ch_mask=%pK, ch_rate=%pK\n\0".as_ptr()) as *const u8), ((b"wsa883x_set_channel_map\0".as_ptr()) as *const u8), port, ch_mask, ch_rate);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_port) as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).port_id = (*(port).wrapping_offset((i) as isize));
            ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).ch_mask = (((*(ch_mask).wrapping_offset((i) as isize))) as u8);
            ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).ch_rate = (*(ch_rate).wrapping_offset((i) as isize));
            ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).num_ch = ((__sw_hweight8((*(ch_mask).wrapping_offset((i) as isize)))) as u8);
            if !(port_type).is_null() {
                ((*((((&raw mut (*(wsa883x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).port_type = (*(port_type).wrapping_offset((i) as isize));
            }
        }
    }
    return (0 as i32);
}

// source line 1297
unsafe extern "C" fn wsa883x_codec_init(mut component: *mut snd_soc_component) {
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut i: i32 = 0 as i32;
    if (!(!(wsa883x).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((50 as u64)))) { break '__kf_loop_1; }
            snd_soc_component_update_bits(component, ((((*((((&raw const (reg_init))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).reg) as u32), ((((*((((&raw const (reg_init))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).mask) as u32), ((((*((((&raw const (reg_init))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).val) as u32));
        }
    }
    if (((((*(wsa883x)).variant) == ((0 as i32)))) || ((((*(wsa883x)).variant) == ((2 as i32))))) {
        snd_soc_component_update_bits(component, (((13420 as i32)) as u32), (((7 as i32)) as u32), (((3 as i32)) as u32));
        (*(wsa883x)).comp_offset = (3 as i32);
    }
}

// source line 1316
unsafe extern "C" fn wsa883x_temp_reg_read(mut component: *mut snd_soc_component, mut wsa_temp_reg: *mut wsa_temp_register) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wsa883x is NULL\n\0".as_ptr()) as *const u8), ((b"wsa883x_temp_reg_read\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(wsa883x)).res_lock)) as *mut mutex));
    snd_soc_component_update_bits(component, (((13334 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13334 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13334 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13334 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13334 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13334 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13344 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    (*(wsa_temp_reg)).dmeas_msb = ((snd_soc_component_read(component, (((13346 as i32)) as u32))) as u8);
    (*(wsa_temp_reg)).dmeas_lsb = ((snd_soc_component_read(component, (((13347 as i32)) as u32))) as u8);
    snd_soc_component_update_bits(component, (((13344 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    (*(wsa_temp_reg)).d1_msb = ((snd_soc_component_read(component, (((13697 as i32)) as u32))) as u8);
    (*(wsa_temp_reg)).d1_lsb = ((snd_soc_component_read(component, (((13698 as i32)) as u32))) as u8);
    (*(wsa_temp_reg)).d2_msb = ((snd_soc_component_read(component, (((13699 as i32)) as u32))) as u8);
    (*(wsa_temp_reg)).d2_lsb = ((snd_soc_component_read(component, (((13700 as i32)) as u32))) as u8);
    snd_soc_component_update_bits(component, (((13334 as i32)) as u32), (((231 as i32)) as u32), (0 as u32));
    mutex_unlock((((&raw mut (*(wsa883x)).res_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1365
unsafe extern "C" fn wsa883x_get_temperature(mut component: *mut snd_soc_component, mut temp: *mut i32) -> i32 {
    let mut reg: wsa_temp_register = core::mem::zeroed::<wsa_temp_register>();
    let mut dmeas: i32 = 0 as i32;
    let mut d1: i32 = 0 as i32;
    let mut d2: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut temp_val: i32 = (0 as i32);
    let mut t1: i32 = ((10 as i32)).wrapping_neg();
    let mut t2: i32 = (150 as i32);
    let mut retry: u8 = (((3 as i32)) as u8);
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            ret = wsa883x_temp_reg_read(component, (((&raw mut (reg))) as *mut wsa_temp_register));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: temp read failed: %d, current temp: %d\n\0".as_ptr()) as *const u8), ((b"wsa883x_get_temperature\0".as_ptr()) as *const u8), ret, (*(wsa883x)).curr_temp) };
                if !(temp).is_null() {
                    (*(temp)) = (*(wsa883x)).curr_temp;
                }
                return (0 as i32);
            }
            if (((((((((((((reg).d1_msb) as i32)) < ((68 as i32)))) || ((((((reg).d1_msb) as i32)) > ((92 as i32)))))) || ((!((((((((((((reg).d1_lsb) as i32)) == ((0 as i32)))) || ((((((reg).d1_lsb) as i32)) == ((64 as i32)))))) || ((((((reg).d1_lsb) as i32)) == ((128 as i32)))))) || ((((((reg).d1_lsb) as i32)) == ((192 as i32)))))))))) || ((((((((reg).d2_msb) as i32)) < ((185 as i32)))) || ((((((reg).d2_msb) as i32)) > ((218 as i32)))))))) || ((!((((((((((((reg).d2_lsb) as i32)) == ((0 as i32)))) || ((((((reg).d2_lsb) as i32)) == ((64 as i32)))))) || ((((((reg).d2_lsb) as i32)) == ((128 as i32)))))) || ((((((reg).d2_lsb) as i32)) == ((192 as i32))))))))) {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa883x_get_temperature\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"%s: Temperature registers[%d %d %d %d] are out of range\n\0".as_ptr()) as *const u8), ((b"wsa883x_get_temperature\0".as_ptr()) as *const u8), (((reg).d1_msb) as i32), (((reg).d1_lsb) as i32), (((reg).d2_msb) as i32), (((reg).d2_lsb) as i32)) };
}
 };
            }
            dmeas = (((((((((reg).dmeas_msb) as i32)) << (((8 as i32)) as u32))) | ((((reg).dmeas_lsb) as i32)))) >> (((6 as i32)) as u32));
            d1 = (((((((((reg).d1_msb) as i32)) << (((8 as i32)) as u32))) | ((((reg).d1_lsb) as i32)))) >> (((6 as i32)) as u32));
            d2 = (((((((((reg).d2_msb) as i32)) << (((8 as i32)) as u32))) | ((((reg).d2_lsb) as i32)))) >> (((6 as i32)) as u32));
            if ((d1) == (d2)) {
                temp_val = (65535 as i32);
            } else {
                temp_val = ((t1).wrapping_add({ let __a: i32 = ((((dmeas).wrapping_sub(d1))).wrapping_mul(((t2).wrapping_sub(t1)))); let __b: i32 = ((d2).wrapping_sub(d1)); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }));
            }
            if ((((temp_val) <= ((5 as i32)))) || (((temp_val) >= ((45 as i32))))) {
                (0 as i32);
                if ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
                    msleep((((10 as i32)) as u32));
                }
            } else {
                break '__kf_loop_1;
            }
        }
        if !((retry) != 0) { break '__kf_loop_1; }
    }
    (*(wsa883x)).curr_temp = temp_val;
    if !(temp).is_null() {
        (*(temp)) = temp_val;
    }
    (0 as i32);
    return ret;
}

// source line 1434
unsafe extern "C" fn wsa883x_codec_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut w_name: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    let mut dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut variant: i32 = (0 as i32);
    let mut version: i32 = (0 as i32);
    let mut dapm: *mut snd_soc_dapm_context = snd_soc_component_to_dapm(component);
    if (!(!(wsa883x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(component)).name_prefix).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    snd_soc_component_init_regmap(component, (*(wsa883x)).regmap);
    dev = (*(wsa883x)).swr_slave;
    (*(wsa883x)).component = component;
    variant = ((((snd_soc_component_read(component, (((13696 as i32)) as u32))) & ((((15 as i32)) as u32)))) as i32);
    (*(wsa883x)).variant = variant;
    version = ((((snd_soc_component_read(component, (((13313 as i32)) as u32))) & ((((255 as i32)) as u32)))) as i32);
    (*(wsa883x)).version = version;
    (*(wsa883x)).comp_offset = (2 as i32);
    wsa883x_codec_init(component);
    (*(wsa883x)).global_pa_cnt = (0 as i32);
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), ((*((*(wsa883x)).dai_driver)).playback).stream_name, (40 as u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), ((b"IN\0".as_ptr()) as *const u8), (40 as u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), ((b"SWR DAC_Port\0".as_ptr()) as *const u8), (40 as u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), ((b"SPKR\0".as_ptr()) as *const u8), (40 as u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    snd_soc_dapm_sync(dapm);
    return (0 as i32);
}

// source line 1488
unsafe extern "C" fn wsa883x_codec_remove(mut component: *mut snd_soc_component) {
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        return;
    }
    snd_soc_component_exit_regmap(component);
    return;
}

// source line 1500
unsafe extern "C" fn wsa883x_soc_codec_suspend(mut component: *mut snd_soc_component) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        return (0 as i32);
    }
    (*(wsa883x)).dapm_bias_off = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 1511
unsafe extern "C" fn wsa883x_soc_codec_resume(mut component: *mut snd_soc_component) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        return (0 as i32);
    }
    (*(wsa883x)).dapm_bias_off = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 1536
unsafe extern "C" fn wsa883x_gpio_ctrl(mut wsa883x: *mut wsa883x_priv, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if enable {
        ret = msm_cdc_pinctrl_select_active_state((*(wsa883x)).wsa_rst_np);
    } else {
        ret = msm_cdc_pinctrl_select_sleep_state((*(wsa883x)).wsa_rst_np);
    }
    if ((ret) != ((0 as i32))) {
        { {
}
_dev_err((((*(wsa883x)).dev) as *const device), ((b"%s: Failed to turn state %d; ret=%d\n\0".as_ptr()) as *const u8), ((b"wsa883x_gpio_ctrl\0".as_ptr()) as *const u8), ((enable) as i32), ret);
 };
    }
    return ret;
}

// source line 1554
unsafe extern "C" fn wsa883x_swr_up(mut wsa883x: *mut wsa883x_priv) -> i32 {
    let mut ret: i32 = wsa883x_gpio_ctrl(wsa883x, ((1 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_dev_err((((*(wsa883x)).dev) as *const device), ((b"%s: Failed to enable gpio\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_up\0".as_ptr()) as *const u8));
 };
    }
    return ret;
}

// source line 1565
unsafe extern "C" fn wsa883x_swr_down(mut wsa883x: *mut wsa883x_priv) -> i32 {
    let mut ret: i32 = wsa883x_gpio_ctrl(wsa883x, ((0 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_dev_err((((*(wsa883x)).dev) as *const device), ((b"%s: Failed to disable gpio\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_down\0".as_ptr()) as *const u8));
 };
    }
    return ret;
}

// source line 1576
unsafe extern "C" fn wsa883x_swr_reset(mut wsa883x: *mut wsa883x_priv) -> i32 {
    let mut retry: u8 = (((5 as i32)) as u8);
    let mut devnum: u8 = (0 as u8);
    let mut pdev: *mut swr_device = (*(wsa883x)).swr_slave;
    '__kf_loop_1: while (((swr_get_logical_dev_num(pdev, (*(pdev)).addr, (((&raw mut (devnum))) as *mut u8))) != 0) && (((({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) as i32)) != 0)) {
        usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
    }
    (*(pdev)).dev_num = devnum;
    wsa883x_regcache_sync(wsa883x);
    return (0 as i32);
}

// source line 1593
unsafe extern "C" fn wsa883x_event_notify(mut nb: *mut notifier_block, mut val: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut event: u16 = ((((val) & ((((65535 as i32)) as u64)))) as u16);
    let mut wsa883x: *mut wsa883x_priv = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((288 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wsa883x_priv) };
    if (!(!(wsa883x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((((event) as i32)) as i128) {
        4 => '__kf_sw_1: {
            wsa883x_swr_down(wsa883x);
            usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
            wsa883x_swr_up(wsa883x);
            usleep_range((((20000 as i32)) as u64), (((20010 as i32)) as u64));
            wsa883x_swr_reset(wsa883x);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits((*(wsa883x)).component, (((13387 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                snd_soc_component_update_bits((*(wsa883x)).component, (((13328 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                if (!((*(wsa883x)).pdm_wd_enabled)) {
                    wcd_enable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (5 as i32));
                    (*(wsa883x)).pdm_wd_enabled = ((1 as i32)) != 0;
                }
                usleep_range((((3000 as i32)) as u64), (((3100 as i32)) as u64));
                if ((((((*(wsa883x)).comp_enable) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    snd_soc_component_update_bits((*(wsa883x)).component, (((13421 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                    usleep_range((((5000 as i32)) as u64), (((5050 as i32)) as u64));
                }
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                set_bit((((2 as i32)) as i64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *mut u64));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {  };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1652
unsafe extern "C" fn wsa883x_enable_supplies(mut dev: *mut device, mut r#priv: *mut wsa883x_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    msm_cdc_get_power_supplies(dev, (((&raw mut (*(r#priv)).regulator)) as *mut *mut cdc_regulator), (((&raw mut (*(r#priv)).num_supplies)) as *mut i32));
    if (((!(!((*(r#priv)).regulator).is_null()))) || ((((*(r#priv)).num_supplies) <= ((0 as i32))))) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: no power supplies defined\n\0".as_ptr()) as *const u8), ((b"wsa883x_enable_supplies\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = msm_cdc_init_supplies(dev, (((&raw mut (*(r#priv)).supplies)) as *mut *mut regulator_bulk_data), (*(r#priv)).regulator, (*(r#priv)).num_supplies);
    if (!(!((*(r#priv)).supplies).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: Cannot init wsa supplies\n\0".as_ptr()) as *const u8), ((b"wsa883x_enable_supplies\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = msm_cdc_enable_static_supplies(dev, (*(r#priv)).supplies, (*(r#priv)).regulator, (*(r#priv)).num_supplies);
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: wsa static supply enable failed!\n\0".as_ptr()) as *const u8), ((b"wsa883x_enable_supplies\0".as_ptr()) as *const u8));
 };
    }
    return ret;
}

// source line 1698
unsafe extern "C" fn regdump_read(mut map: *mut regmap, mut baseReg: i32, mut endReg: i32, mut user_buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut pos: u64 = (0 as u64);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reg_val: u32 = (0 as u32);
    let mut reg_len: u32 = (0 as u32);
    let mut reg_val_len: u32 = (0 as u32);
    let mut regdump_wr_len: u32 = (0 as u32);
    i = (((((*(ppos))) as i32)).wrapping_add(baseReg));
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    reg_len = ((scnprintf(buf, count, ((b"%x\0".as_ptr()) as *const u8), endReg)) as u32);
    reg_val_len = (((2 as i32)) as u32);
    regdump_wr_len = ((((reg_len).wrapping_add(reg_val_len))).wrapping_add((((3 as i32)) as u32)));
    regcache_cache_bypass(map, ((1 as i32)) != 0);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) >= ((0 as i32)))) && (((i) <= (endReg))))) { break '__kf_loop_1; }
            scnprintf((buf).wrapping_offset((pos) as isize), ((count).wrapping_sub(pos)), ((b"%.*x: \0".as_ptr()) as *const u8), reg_len, i);
            { let __old = pos; let __nv = __old.wrapping_add(((((reg_len).wrapping_add((((2 as i32)) as u32)))) as u64)); pos = __nv; __nv };
            ret = regmap_read(map, ((i) as u32), (((&raw mut (reg_val))) as *mut u32));
            if ((ret) == ((0 as i32))) {
                scnprintf((buf).wrapping_offset((pos) as isize), ((count).wrapping_sub(pos)), ((b"%.*x\0".as_ptr()) as *const u8), reg_val_len, reg_val);
            } else {
                memset((((buf).wrapping_offset((pos) as isize)) as *mut core::ffi::c_void), (88 as i32), ((reg_val_len) as u64));
            }
            { let __old = pos; let __nv = __old.wrapping_add(((reg_val_len) as u64)); pos = __nv; __nv };
            (*(buf).wrapping_offset(({ let __old = pos; let __nv = (__old).wrapping_add(1); pos = __nv; __old }) as isize)) = (((10 as i32)) as u8);
            { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as i64)); *__lp = __nv; __nv };
            if ((((pos).wrapping_add(((regdump_wr_len) as u64)))) >= (count)) {
                break '__kf_loop_1;
            }
        }
    }
    regcache_cache_bypass(map, ((0 as i32)) != 0);
    ret = ((pos) as i32);
    if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), pos)) != 0 {
        ret = ((14 as i32)).wrapping_neg();
    }
    kfree(((buf) as *const core::ffi::c_void));
    return ret;
}

// source line 1756
unsafe extern "C" fn wsa883x_proc_read(mut filep: *mut file, mut buf: *mut u8, mut size: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i64 = (0 as i64);
    let mut wsa883x: *mut wsa883x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv);
    if (((((((((!((size) != 0))) || ((!(!(filep).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(buf).is_null()))))) || ((((*(ppos))) < ((0 as i64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wsa883x = ((pde_data(((file_inode(((filep) as *const file))) as *const inode))) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = ((regdump_read((*(wsa883x)).regmap, (12288 as i32), (13823 as i32), buf, size, ppos)) as i64);
    return ret;
}

// source line 1775
unsafe extern "C" fn wsa883x_swr_probe(mut pdev: *mut swr_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut wsa883x: *mut wsa883x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa883x_priv);
    let mut devnum: u8 = 0 as u8;
    let mut pin_state_current: bool = false;
    let mut plat_data: *mut wsa_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa_ctrl_platform_data);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut buffer: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut dev_index: i32 = 0 as i32;
    let mut proc_entry_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wsa883x_proc_regdump_file: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    let mut wsa883x_sub_regmap_irq_chip: *mut regmap_irq_chip = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap_irq_chip);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        '__lbl_err_supply: {
            '__lbl_dev_err: {
                '__lbl_err_irq: {
                    '__lbl_err_mem: {
                        ret = (0 as i32);
                        i = (0 as i32);
                        devnum = (0 as u8);
                        pin_state_current = ((0 as i32)) != 0;
                        plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa_ctrl_platform_data);
                        dev_index = (0 as i32);
                        wsa883x_proc_regdump_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
                        wsa883x_sub_regmap_irq_chip = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap_irq_chip);
                        wsa883x = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (392u64), (3264 as u32))) as *mut wsa883x_priv);
                        if (!(!(wsa883x).is_null())) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        wsa883x_sub_regmap_irq_chip = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (168u64), (3264 as u32))) as *mut regmap_irq_chip);
                        if (!(!(wsa883x_sub_regmap_irq_chip).is_null())) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        memcpy(((wsa883x_sub_regmap_irq_chip) as *mut core::ffi::c_void), (((((&raw mut (wsa883x_regmap_irq_chip))) as *mut regmap_irq_chip)) as *const core::ffi::c_void), (168u64));
                        ret = wsa883x_enable_supplies((((&raw mut (*(pdev)).dev)) as *mut device), wsa883x);
                        if (ret) != 0 {
                            ret = ((517 as i32)).wrapping_neg();
                            break '__lbl_err;
                        }
                        (*(wsa883x)).wsa_rst_np = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,spkr-sd-n-node\0".as_ptr()) as *const u8), (0 as i32));
                        if (!(!((*(wsa883x)).wsa_rst_np).is_null())) {
                            {  };
                            break '__lbl_err_supply;
                        }
                        swr_set_dev_data(pdev, ((wsa883x) as *mut core::ffi::c_void));
                        (*(wsa883x)).swr_slave = pdev;
                        (*(wsa883x)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                        pin_state_current = (msm_cdc_pinctrl_get_state((*(wsa883x)).wsa_rst_np)) != 0;
                        wsa883x_gpio_ctrl(wsa883x, ((1 as i32)) != 0);
                        usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
                        ret = swr_get_logical_dev_num(pdev, (*(pdev)).addr, (((&raw mut (devnum))) as *mut u8));
                        if (ret) != 0 {
                            {  };
                            ret = ((517 as i32)).wrapping_neg();
                            break '__lbl_err_supply;
                        }
                        (*(pdev)).dev_num = devnum;
                        (*(wsa883x)).regmap = __devm_regmap_init_swr(pdev, (((((&raw mut (wsa883x_regmap_config))) as *mut regmap_config)) as *const regmap_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
                        if __kforge_is_err((((*(wsa883x)).regmap) as *const core::ffi::c_void)) {
                            ret = ((__kforge_ptr_err((((*(wsa883x)).regmap) as *const core::ffi::c_void))) as i32);
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: regmap_init failed %d\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_probe\0".as_ptr()) as *const u8), ret);
 };
                            break '__lbl_dev_err;
                        }
                        devm_regmap_qti_debugfs_register((((&raw mut (*(pdev)).dev)) as *mut device), (*(wsa883x)).regmap);
                        proc_entry_name = devm_kasprintf((((&raw mut (*(pdev)).dev)) as *mut device), (3264 as u32), ((b"wsa883x_reginfo_%d\0".as_ptr()) as *const u8), ((devnum) as i32));
                        (*(wsa883x)).wsa883x_proc_entry = proc_mkdir(((proc_entry_name) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
                        if !((*(wsa883x)).wsa883x_proc_entry).is_null() {
                            wsa883x_proc_regdump_file = proc_create_data(((b"wsa883x_regdump\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(wsa883x)).wsa883x_proc_entry, (((&raw const (wsa883x_proc_ops))) as *const proc_ops), ((wsa883x) as *mut core::ffi::c_void));
                            if (!(!(wsa883x_proc_regdump_file).is_null())) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Error creating proc read file interface\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_probe\0".as_ptr()) as *const u8));
 };
                                proc_remove((*(wsa883x)).wsa883x_proc_entry);
                                (*(wsa883x)).wsa883x_proc_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
                            }
                        } else {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Error creating proc dir interface\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_probe\0".as_ptr()) as *const u8));
 };
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((*(wsa883x_sub_regmap_irq_chip)).num_regs))) { break '__kf_loop_1; }
                                regmap_write((*(wsa883x)).regmap, (((((13447 as i32)).wrapping_add(i))) as u32), (0 as u32));
                            }
                        }
                        (*(wsa883x_sub_regmap_irq_chip)).irq_drv_data = ((wsa883x) as *mut core::ffi::c_void);
                        ((*(wsa883x)).irq_info).wcd_regmap_irq_chip = wsa883x_sub_regmap_irq_chip;
                        ((*(wsa883x)).irq_info).codec_name = ((b"WSA883X\0".as_ptr()) as *mut u8);
                        ((*(wsa883x)).irq_info).regmap = (*(wsa883x)).regmap;
                        ((*(wsa883x)).irq_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                        ret = wcd_irq_init((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (((&raw mut (*(wsa883x)).virq)) as *mut *mut irq_domain));
                        if (ret) != 0 {
                            { {
}
_dev_err((((*(wsa883x)).dev) as *const device), ((b"%s: IRQ init failed: %d\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_probe\0".as_ptr()) as *const u8), ret);
 };
                            break '__lbl_dev_err;
                        }
                        (*((*(wsa883x)).swr_slave)).slave_irq = (*(wsa883x)).virq;
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (0 as i32), ((b"WSA SAF2WAR\0".as_ptr()) as *const u8), Some(wsa883x_saf2war_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (0 as i32));
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (1 as i32), ((b"WSA WAR2SAF\0".as_ptr()) as *const u8), Some(wsa883x_war2saf_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (1 as i32));
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (2 as i32), ((b"WSA OTP\0".as_ptr()) as *const u8), Some(wsa883x_otp_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (2 as i32));
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (3 as i32), ((b"WSA OCP\0".as_ptr()) as *const u8), Some(wsa883x_ocp_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (3 as i32));
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (4 as i32), ((b"WSA CLIP\0".as_ptr()) as *const u8), Some(wsa883x_clip_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (4 as i32));
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (5 as i32), ((b"WSA PDM WD\0".as_ptr()) as *const u8), Some(wsa883x_pdm_wd_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (5 as i32));
                        (*(wsa883x)).pdm_wd_enabled = ((0 as i32)) != 0;
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (6 as i32), ((b"WSA CLK WD\0".as_ptr()) as *const u8), Some(wsa883x_clk_wd_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (6 as i32));
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (7 as i32), ((b"WSA EXT INT\0".as_ptr()) as *const u8), Some(wsa883x_ext_int_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (7 as i32));
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (8 as i32), ((b"WSA UVLO\0".as_ptr()) as *const u8), Some(wsa883x_uvlo_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (8 as i32));
                        wcd_request_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (9 as i32), ((b"WSA PA ERR\0".as_ptr()) as *const u8), Some(wsa883x_pa_on_err_handle_irq), ((wsa883x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (9 as i32));
                        (*(wsa883x)).driver = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (392u64), (3264 as u32))) as *mut snd_soc_component_driver);
                        if (!(!((*(wsa883x)).driver).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_irq;
                        }
                        memcpy((((*(wsa883x)).driver) as *mut core::ffi::c_void), (((((&raw const (soc_codec_dev_wsa883x_wsa))) as *const snd_soc_component_driver)) as *const core::ffi::c_void), (392u64));
                        (*(wsa883x)).dai_driver = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (208u64), (3264 as u32))) as *mut snd_soc_dai_driver);
                        if (!(!((*(wsa883x)).dai_driver).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_mem;
                        }
                        memcpy((((*(wsa883x)).dai_driver) as *mut core::ffi::c_void), (((((&raw mut (wsa_dai))) as *mut snd_soc_dai_driver)) as *const core::ffi::c_void), (208u64));
                        dev_index = (((((((*(pdev)).addr) & ((((15 as i32)) as u64)))) as u8)) as i32);
                        if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wsa883x_2\0".as_ptr()) as *const u8))) != 0 {
                            { let __old = dev_index; let __nv = __old.wrapping_add((2 as i32)); dev_index = __nv; __nv };
                        }
                        snprintf((((&raw mut (buffer))) as *mut u8), (40u64), ((b"wsa-codec.%d\0".as_ptr()) as *const u8), dev_index);
                        (*((*(wsa883x)).driver)).name = ((kstrndup((((((&raw mut (buffer))) as *mut u8)) as *const u8), strlen((((((&raw mut (buffer))) as *mut u8)) as *const u8)), (3264 as u32))) as *const u8);
                        snprintf((((&raw mut (buffer))) as *mut u8), (40u64), ((b"wsa_rx%d\0".as_ptr()) as *const u8), dev_index);
                        (*((*(wsa883x)).dai_driver)).name = ((kstrndup((((((&raw mut (buffer))) as *mut u8)) as *const u8), strlen((((((&raw mut (buffer))) as *mut u8)) as *const u8)), (3264 as u32))) as *const u8);
                        snprintf((((&raw mut (buffer))) as *mut u8), (40u64), ((b"WSA883X_AIF%d Playback\0".as_ptr()) as *const u8), dev_index);
                        ((*((*(wsa883x)).dai_driver)).playback).stream_name = ((kstrndup((((((&raw mut (buffer))) as *mut u8)) as *const u8), strlen((((((&raw mut (buffer))) as *mut u8)) as *const u8)), (3264 as u32))) as *const u8);
                        ret = snd_soc_register_component((((&raw mut (*(pdev)).dev)) as *mut device), (((*(wsa883x)).driver) as *const snd_soc_component_driver), (*(wsa883x)).dai_driver, (1 as i32));
                        component = snd_soc_component_lookup((((&raw mut (*(pdev)).dev)) as *mut device), (*((*(wsa883x)).driver)).name);
                        if (!(!(component).is_null())) {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: component is NULL \n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_probe\0".as_ptr()) as *const u8));
 };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_err_mem;
                        }
                        (*(wsa883x)).parent_np = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,bolero-handle\0".as_ptr()) as *const u8), (0 as i32));
                        if (!(!((*(wsa883x)).parent_np).is_null())) {
                            (*(wsa883x)).parent_np = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,lpass-cdc-handle\0".as_ptr()) as *const u8), (0 as i32));
                        }
                        if !((*(wsa883x)).parent_np).is_null() {
                            (*(wsa883x)).parent_dev = of_find_device_by_node((*(wsa883x)).parent_np);
                            if !((*(wsa883x)).parent_dev).is_null() {
                                plat_data = ((dev_get_platdata((((((&raw mut (*((*(wsa883x)).parent_dev)).dev)) as *mut device)) as *const device))) as *mut wsa_ctrl_platform_data);
                                if !(plat_data).is_null() {
                                    ((*(wsa883x)).parent_nblock).notifier_call = Some(wsa883x_event_notify);
                                    if ((*(plat_data)).register_notifier).is_some() {
                                        (((*(plat_data)).register_notifier).unwrap_unchecked())((*(plat_data)).handle, (((&raw mut (*(wsa883x)).parent_nblock)) as *mut notifier_block), ((1 as i32)) != 0);
                                    }
                                    (*(wsa883x)).register_notifier = (*(plat_data)).register_notifier;
                                    (*(wsa883x)).handle = (*(plat_data)).handle;
                                } else {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: plat data not found\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_probe\0".as_ptr()) as *const u8));
 };
                                }
                            } else {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: parent dev not found\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_probe\0".as_ptr()) as *const u8));
 };
                            }
                        } else {
                            { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: parent node not found\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_probe\0".as_ptr()) as *const u8));
 };
                        }
                        {
                            __mutex_init((((&raw mut (*(wsa883x)).res_lock)) as *mut mutex), ((b"&wsa883x->res_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        if (!(!((*(wsa883x)).debugfs_dent).is_null())) {
                            (*(wsa883x)).debugfs_dent = debugfs_create_dir(dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
                            if (!(__kforge_is_err((((*(wsa883x)).debugfs_dent) as *const core::ffi::c_void)))) {
                                (*(wsa883x)).debugfs_peek = debugfs_create_file_full(((b"swrslave_peek\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(wsa883x)).debugfs_dent, ((pdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_read_ops))) as *const file_operations));
                                (*(wsa883x)).debugfs_poke = debugfs_create_file_full(((b"swrslave_poke\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(wsa883x)).debugfs_dent, ((pdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_write_ops))) as *const file_operations));
                                (*(wsa883x)).debugfs_reg_dump = debugfs_create_file_full(((b"swrslave_reg_dump\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(wsa883x)).debugfs_dent, ((pdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_dump_ops))) as *const file_operations));
                            }
                        }
                        return (0 as i32);
                    } // label: err_mem
                    if !((*(wsa883x)).dai_driver).is_null() {
                        kfree((((*((*(wsa883x)).dai_driver)).name) as *const core::ffi::c_void));
                        kfree(((((*((*(wsa883x)).dai_driver)).playback).stream_name) as *const core::ffi::c_void));
                        kfree((((*(wsa883x)).dai_driver) as *const core::ffi::c_void));
                    }
                    if !((*(wsa883x)).driver).is_null() {
                        kfree((((*((*(wsa883x)).driver)).name) as *const core::ffi::c_void));
                        kfree((((*(wsa883x)).driver) as *const core::ffi::c_void));
                    }
                } // label: err_irq
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (2 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (3 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (4 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (5 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (6 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (7 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (8 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (9 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                wcd_irq_exit((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (*(wsa883x)).virq);
            } // label: dev_err
            if ((((pin_state_current) as i32)) == ((0 as i32))) {
                wsa883x_gpio_ctrl(wsa883x, ((0 as i32)) != 0);
            }
            swr_remove_device(pdev);
        } // label: err_supply
        msm_cdc_release_supplies((((&raw mut (*(pdev)).dev)) as *mut device), (*(wsa883x)).supplies, (*(wsa883x)).regulator, (*(wsa883x)).num_supplies);
    } // label: err
    swr_set_dev_data(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2083
unsafe extern "C" fn wsa883x_swr_remove(mut pdev: *mut swr_device) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: wsa883x is NULL\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_remove\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(wsa883x)).wsa883x_proc_entry).is_null() {
        proc_remove((*(wsa883x)).wsa883x_proc_entry);
    }
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (2 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (3 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (4 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (5 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (6 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (7 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (8 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wsa883x)).irq_info)) as *mut wcd_irq_info), (9 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((*(wsa883x)).register_notifier).is_some() {
        (((*(wsa883x)).register_notifier).unwrap_unchecked())((*(wsa883x)).handle, (((&raw mut (*(wsa883x)).parent_nblock)) as *mut notifier_block), ((0 as i32)) != 0);
    }
    debugfs_remove((*(wsa883x)).debugfs_dent);
    (*(wsa883x)).debugfs_dent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    mutex_destroy((((&raw mut (*(wsa883x)).res_lock)) as *mut mutex));
    snd_soc_unregister_component_by_driver((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
    if !((*(wsa883x)).dai_driver).is_null() {
        kfree((((*((*(wsa883x)).dai_driver)).name) as *const core::ffi::c_void));
        kfree(((((*((*(wsa883x)).dai_driver)).playback).stream_name) as *const core::ffi::c_void));
        kfree((((*(wsa883x)).dai_driver) as *const core::ffi::c_void));
    }
    if !((*(wsa883x)).driver).is_null() {
        kfree((((*((*(wsa883x)).driver)).name) as *const core::ffi::c_void));
        kfree((((*(wsa883x)).driver) as *const core::ffi::c_void));
    }
    msm_cdc_release_supplies((((&raw mut (*(pdev)).dev)) as *mut device), (*(wsa883x)).supplies, (*(wsa883x)).regulator, (*(wsa883x)).num_supplies);
    swr_set_dev_data(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 2133
unsafe extern "C" fn wsa883x_swr_suspend(mut dev: *mut device) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = ((swr_get_dev_data(((to_swr_device(dev)) as *const swr_device))) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: wsa883x private data is NULL\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_suspend\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    if ((((((*(wsa883x)).dapm_bias_off) as i32)) != 0) || (((!((*(wsa883x)).component).is_null()) && (((snd_soc_dapm_get_bias_level(snd_soc_component_to_dapm((*(wsa883x)).component))) == ((0 as u32))))))) {
        msm_cdc_set_supplies_lpm_mode(dev, (*(wsa883x)).supplies, (*(wsa883x)).regulator, (*(wsa883x)).num_supplies, ((1 as i32)) != 0);
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *mut u64));
    }
    return (0 as i32);
}

// source line 2155
unsafe extern "C" fn wsa883x_swr_resume(mut dev: *mut device) -> i32 {
    let mut wsa883x: *mut wsa883x_priv = ((swr_get_dev_data(((to_swr_device(dev)) as *const swr_device))) as *mut wsa883x_priv);
    if (!(!(wsa883x).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: wsa883x private data is NULL\n\0".as_ptr()) as *const u8), ((b"wsa883x_swr_resume\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_cdc_set_supplies_lpm_mode(dev, (*(wsa883x)).supplies, (*(wsa883x)).regulator, (*(wsa883x)).num_supplies, ((0 as i32)) != 0);
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(wsa883x)).status_mask)) as *mut u64)) as *mut u64));
    }
    {  };
    return (0 as i32);
}

// source line 2208
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn wsa883x_swr_init() -> i32 {
    return swr_driver_register((((&raw mut (wsa883x_swr_driver))) as *mut swr_driver));
}

// source line 2213
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn wsa883x_swr_exit() {
    swr_driver_unregister((((&raw mut (wsa883x_swr_driver))) as *mut swr_driver));
}

