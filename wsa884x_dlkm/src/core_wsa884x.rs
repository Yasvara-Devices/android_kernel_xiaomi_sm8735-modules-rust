// ===========================================================================
// LAYER 1: Module Core Logic — wsa884x
// Source: qcom/opensource/audio-kernel/asoc/codecs/wsa884x/wsa884x.c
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
    pub static reg_init: [wsa_reg_mask_val; 35] = unsafe { { let mut __init: [wsa_reg_mask_val; 35] = core::mem::zeroed();
__init[0].reg = (((12474 as i32)) as u16);
__init[0].mask = (((32 as i32)) as u8);
__init[0].val = (0 as u8);
__init[1].reg = (((13427 as i32)) as u16);
__init[1].mask = (((255 as i32)) as u8);
__init[1].val = (((10 as i32)) as u8);
__init[2].reg = (((13428 as i32)) as u16);
__init[2].mask = (((15 as i32)) as u8);
__init[2].val = (((8 as i32)) as u8);
__init[3].reg = (((13429 as i32)) as u16);
__init[3].mask = (((255 as i32)) as u8);
__init[3].val = (((243 as i32)) as u8);
__init[4].reg = (((13430 as i32)) as u16);
__init[4].mask = (((7 as i32)) as u8);
__init[4].val = (((7 as i32)) as u8);
__init[5].reg = (((13431 as i32)) as u16);
__init[5].mask = (((255 as i32)) as u8);
__init[5].val = (((121 as i32)) as u8);
__init[6].reg = (((13433 as i32)) as u16);
__init[6].mask = (((255 as i32)) as u8);
__init[6].val = (((11 as i32)) as u8);
__init[7].reg = (((13435 as i32)) as u16);
__init[7].mask = (((255 as i32)) as u8);
__init[7].val = (((138 as i32)) as u8);
__init[8].reg = (((13436 as i32)) as u16);
__init[8].mask = (((255 as i32)) as u8);
__init[8].val = (((155 as i32)) as u8);
__init[9].reg = (((13437 as i32)) as u16);
__init[9].mask = (((240 as i32)) as u8);
__init[9].val = (((96 as i32)) as u8);
__init[10].reg = (((13437 as i32)) as u16);
__init[10].mask = (((15 as i32)) as u8);
__init[10].val = (((8 as i32)) as u8);
__init[11].reg = (((13439 as i32)) as u16);
__init[11].mask = (((240 as i32)) as u8);
__init[11].val = (((240 as i32)) as u8);
__init[12].reg = (((13440 as i32)) as u16);
__init[12].mask = (((63 as i32)) as u8);
__init[12].val = (((32 as i32)) as u8);
__init[13].reg = (((13441 as i32)) as u16);
__init[13].mask = (((255 as i32)) as u8);
__init[13].val = (((131 as i32)) as u8);
__init[14].reg = (((13442 as i32)) as u16);
__init[14].mask = (((255 as i32)) as u8);
__init[14].val = (((127 as i32)) as u8);
__init[15].reg = (((13443 as i32)) as u16);
__init[15].mask = (((255 as i32)) as u8);
__init[15].val = (((157 as i32)) as u8);
__init[16].reg = (((13444 as i32)) as u16);
__init[16].mask = (((255 as i32)) as u8);
__init[16].val = (((130 as i32)) as u8);
__init[17].reg = (((13445 as i32)) as u16);
__init[17].mask = (((255 as i32)) as u8);
__init[17].val = (((139 as i32)) as u8);
__init[18].reg = (((13446 as i32)) as u16);
__init[18].mask = (((255 as i32)) as u8);
__init[18].val = (((155 as i32)) as u8);
__init[19].reg = (((13447 as i32)) as u16);
__init[19].mask = (((255 as i32)) as u8);
__init[19].val = (((63 as i32)) as u8);
__init[20].reg = (((13409 as i32)) as u16);
__init[20].mask = (((30 as i32)) as u8);
__init[20].val = (((16 as i32)) as u8);
__init[21].reg = (((13400 as i32)) as u16);
__init[21].mask = (((14 as i32)) as u8);
__init[21].val = (((8 as i32)) as u8);
__init[22].reg = (((13520 as i32)) as u16);
__init[22].mask = (((112 as i32)) as u8);
__init[22].val = (((96 as i32)) as u8);
__init[23].reg = (((13526 as i32)) as u16);
__init[23].mask = (((255 as i32)) as u8);
__init[23].val = (((255 as i32)) as u8);
__init[24].reg = (((14502 as i32)) as u16);
__init[24].mask = (((7 as i32)) as u8);
__init[24].val = (0 as u8);
__init[25].reg = (((14504 as i32)) as u16);
__init[25].mask = (((60 as i32)) as u8);
__init[25].val = (((32 as i32)) as u8);
__init[26].reg = (((12432 as i32)) as u16);
__init[26].mask = (((248 as i32)) as u8);
__init[26].val = (((104 as i32)) as u8);
__init[27].reg = (((12458 as i32)) as u16);
__init[27].mask = (((7 as i32)) as u8);
__init[27].val = (((3 as i32)) as u8);
__init[28].reg = (((12433 as i32)) as u16);
__init[28].mask = (((124 as i32)) as u8);
__init[28].val = (((36 as i32)) as u8);
__init[29].reg = (((12474 as i32)) as u16);
__init[29].mask = (((31 as i32)) as u8);
__init[29].val = (((19 as i32)) as u8);
__init[30].reg = (((12292 as i32)) as u16);
__init[30].mask = (((240 as i32)) as u8);
__init[30].val = (((96 as i32)) as u8);
__init[31].reg = (((12292 as i32)) as u16);
__init[31].mask = (((15 as i32)) as u8);
__init[31].val = (((6 as i32)) as u8);
__init[32].reg = (((13401 as i32)) as u16);
__init[32].mask = (((14 as i32)) as u8);
__init[32].val = (((4 as i32)) as u8);
__init[33].reg = (((12299 as i32)) as u16);
__init[33].mask = (((3 as i32)) as u8);
__init[33].val = (((1 as i32)) as u8);
__init[34].reg = (((12448 as i32)) as u16);
__init[34].mask = (((24 as i32)) as u8);
__init[34].val = (((24 as i32)) as u8);
__init } };
    pub static reg_init_2S: [wsa_reg_mask_val; 10] = unsafe { { let mut __init: [wsa_reg_mask_val; 10] = core::mem::zeroed();
__init[0].reg = (((13521 as i32)) as u16);
__init[0].mask = (((240 as i32)) as u8);
__init[0].val = (((32 as i32)) as u8);
__init[1].reg = (((13522 as i32)) as u16);
__init[1].mask = (((31 as i32)) as u8);
__init[1].val = (((19 as i32)) as u8);
__init[2].reg = (((12293 as i32)) as u16);
__init[2].mask = (((15 as i32)) as u8);
__init[2].val = (((3 as i32)) as u8);
__init[3].reg = (((12293 as i32)) as u16);
__init[3].mask = (((240 as i32)) as u8);
__init[3].val = (((48 as i32)) as u8);
__init[4].reg = (((12357 as i32)) as u16);
__init[4].mask = (((255 as i32)) as u8);
__init[4].val = (((6 as i32)) as u8);
__init[5].reg = (((12358 as i32)) as u16);
__init[5].mask = (((255 as i32)) as u8);
__init[5].val = (((20 as i32)) as u8);
__init[6].reg = (((12359 as i32)) as u16);
__init[6].mask = (((255 as i32)) as u8);
__init[6].val = (((25 as i32)) as u8);
__init[7].reg = (((12360 as i32)) as u16);
__init[7].mask = (((255 as i32)) as u8);
__init[7].val = (((27 as i32)) as u8);
__init[8].reg = (((12361 as i32)) as u16);
__init[8].mask = (((255 as i32)) as u8);
__init[8].val = (((28 as i32)) as u8);
__init[9].reg = (((12394 as i32)) as u16);
__init[9].mask = (((2 as i32)) as u8);
__init[9].val = (((2 as i32)) as u8);
__init } };
    pub static reg_init_uvlo: [wsa_reg_mask_val; 4] = unsafe { { let mut __init: [wsa_reg_mask_val; 4] = core::mem::zeroed();
__init[0].reg = (((12293 as i32)) as u16);
__init[0].mask = (((255 as i32)) as u8);
__init[0].val = (((119 as i32)) as u8);
__init[1].reg = (((13363 as i32)) as u16);
__init[1].mask = (((255 as i32)) as u8);
__init[1].val = (((192 as i32)) as u8);
__init[2].reg = (((13408 as i32)) as u16);
__init[2].mask = (((255 as i32)) as u8);
__init[2].val = (((29 as i32)) as u8);
__init[3].reg = (((12294 as i32)) as u16);
__init[3].mask = (((255 as i32)) as u8);
__init[3].val = (((64 as i32)) as u8);
__init } };
    pub static wsa884x_irqs: [regmap_irq; 10] = unsafe { { let mut __init: [regmap_irq; 10] = core::mem::zeroed();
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
    pub static mut wsa884x_regmap_irq_chip: regmap_irq_chip = unsafe { { let mut __init: regmap_irq_chip = core::mem::zeroed();
__init.name = ((b"wsa884x\0".as_ptr()) as *const u8);
__init.irqs = (((&raw const (wsa884x_irqs))) as *const regmap_irq);
__init.num_irqs = (((10 as u64)) as i32);
__init.num_regs = (2 as i32);
__init.status_base = (((13699 as i32)) as u32);
__init.mask_base = (((13697 as i32)) as u32);
__init.ack_base = (((13701 as i32)) as u32);
regmap_irq_chip::__bf_set_use_ack(&raw mut __init, (((1 as i32)) as u32));
regmap_irq_chip::__bf_set_runtime_pm(&raw mut __init, (0 as u32));
__init.handle_post_irq = Some(wsa884x_handle_post_irq);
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
    pub static isense_gain_data: [[u8; 4]; 19] = unsafe { { let mut __init: [[u8; 4]; 19] = core::mem::zeroed();
__init[0][0] = (0 as u8);
__init[0][1] = (0 as u8);
__init[0][2] = (((1 as i32)) as u8);
__init[0][3] = (((3 as i32)) as u8);
__init[1][0] = (0 as u8);
__init[1][1] = (0 as u8);
__init[1][2] = (((1 as i32)) as u8);
__init[1][3] = (((3 as i32)) as u8);
__init[2][0] = (0 as u8);
__init[2][1] = (0 as u8);
__init[2][2] = (((2 as i32)) as u8);
__init[2][3] = (((3 as i32)) as u8);
__init[3][0] = (((1 as i32)) as u8);
__init[3][1] = (((1 as i32)) as u8);
__init[3][2] = (((2 as i32)) as u8);
__init[3][3] = (((3 as i32)) as u8);
__init[4][0] = (((1 as i32)) as u8);
__init[4][1] = (((1 as i32)) as u8);
__init[4][2] = (((3 as i32)) as u8);
__init[4][3] = (((3 as i32)) as u8);
__init[5][0] = (((1 as i32)) as u8);
__init[5][1] = (((1 as i32)) as u8);
__init[5][2] = (((3 as i32)) as u8);
__init[5][3] = (((3 as i32)) as u8);
__init[6][0] = (((1 as i32)) as u8);
__init[6][1] = (((1 as i32)) as u8);
__init[6][2] = (((3 as i32)) as u8);
__init[6][3] = (((3 as i32)) as u8);
__init[7][0] = (((1 as i32)) as u8);
__init[7][1] = (((1 as i32)) as u8);
__init[7][2] = (((3 as i32)) as u8);
__init[7][3] = (((3 as i32)) as u8);
__init[8][0] = (((1 as i32)) as u8);
__init[8][1] = (((1 as i32)) as u8);
__init[8][2] = (((3 as i32)) as u8);
__init[8][3] = (((3 as i32)) as u8);
__init[9][0] = (((1 as i32)) as u8);
__init[9][1] = (((1 as i32)) as u8);
__init[9][2] = (((3 as i32)) as u8);
__init[9][3] = (((3 as i32)) as u8);
__init[10][0] = (((1 as i32)) as u8);
__init[10][1] = (((1 as i32)) as u8);
__init[10][2] = (((3 as i32)) as u8);
__init[10][3] = (((3 as i32)) as u8);
__init[11][0] = (((1 as i32)) as u8);
__init[11][1] = (((1 as i32)) as u8);
__init[11][2] = (((3 as i32)) as u8);
__init[11][3] = (((3 as i32)) as u8);
__init[12][0] = (((1 as i32)) as u8);
__init[12][1] = (((1 as i32)) as u8);
__init[12][2] = (((3 as i32)) as u8);
__init[12][3] = (((3 as i32)) as u8);
__init[13][0] = (((1 as i32)) as u8);
__init[13][1] = (((1 as i32)) as u8);
__init[13][2] = (((3 as i32)) as u8);
__init[13][3] = (((3 as i32)) as u8);
__init[14][0] = (((1 as i32)) as u8);
__init[14][1] = (((1 as i32)) as u8);
__init[14][2] = (((3 as i32)) as u8);
__init[14][3] = (((3 as i32)) as u8);
__init[15][0] = (((1 as i32)) as u8);
__init[15][1] = (((1 as i32)) as u8);
__init[15][2] = (((3 as i32)) as u8);
__init[15][3] = (((3 as i32)) as u8);
__init[16][0] = (((1 as i32)) as u8);
__init[16][1] = (((1 as i32)) as u8);
__init[16][2] = (((3 as i32)) as u8);
__init[16][3] = (((3 as i32)) as u8);
__init[17][0] = (((1 as i32)) as u8);
__init[17][1] = (((1 as i32)) as u8);
__init[17][2] = (((3 as i32)) as u8);
__init[17][3] = (((3 as i32)) as u8);
__init[18][0] = (((1 as i32)) as u8);
__init[18][1] = (((1 as i32)) as u8);
__init[18][2] = (((3 as i32)) as u8);
__init[18][3] = (((3 as i32)) as u8);
__init } };
    pub static vsense_gain_data: [u8; 19] = unsafe { { let mut __init: [u8; 19] = core::mem::zeroed();
__init[0] = (((4 as i32)) as u8);
__init[1] = (((4 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((2 as i32)) as u8);
__init[6] = (((1 as i32)) as u8);
__init[7] = (((1 as i32)) as u8);
__init[8] = (0 as u8);
__init[9] = (0 as u8);
__init[10] = (0 as u8);
__init[11] = (0 as u8);
__init[12] = (0 as u8);
__init[13] = (0 as u8);
__init[14] = (0 as u8);
__init[15] = (0 as u8);
__init[16] = (0 as u8);
__init[17] = (0 as u8);
__init[18] = (0 as u8);
__init } };
    pub static pa_aux_no_comp: [u8; 19] = unsafe { { let mut __init: [u8; 19] = core::mem::zeroed();
__init[0] = (((10 as i32)) as u8);
__init[1] = (((10 as i32)) as u8);
__init[2] = (((10 as i32)) as u8);
__init[3] = (((10 as i32)) as u8);
__init[4] = (((10 as i32)) as u8);
__init[5] = (((9 as i32)) as u8);
__init[6] = (((9 as i32)) as u8);
__init[7] = (((9 as i32)) as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((8 as i32)) as u8);
__init[10] = (((8 as i32)) as u8);
__init[11] = (((8 as i32)) as u8);
__init[12] = (((7 as i32)) as u8);
__init[13] = (((7 as i32)) as u8);
__init[14] = (((7 as i32)) as u8);
__init[15] = (((6 as i32)) as u8);
__init[16] = (((5 as i32)) as u8);
__init[17] = (((4 as i32)) as u8);
__init[18] = (((3 as i32)) as u8);
__init } };
    pub static pbr_vth1_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (2000 as i32);
__init[0][1][1] = (2000 as i32);
__init[0][1][2] = (863 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (2000 as i32);
__init[0][2][1] = (2000 as i32);
__init[0][2][2] = (1098 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (2000 as i32);
__init[0][3][1] = (2000 as i32);
__init[0][3][2] = (1404 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (2000 as i32);
__init[1][1][1] = (769 as i32);
__init[1][1][2] = (2000 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (2000 as i32);
__init[1][2][1] = (957 as i32);
__init[1][2][2] = (2000 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (2000 as i32);
__init[1][3][1] = (1216 as i32);
__init[1][3][2] = (2000 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (643 as i32);
__init[2][1][1] = (2000 as i32);
__init[2][1][2] = (2000 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (808 as i32);
__init[2][2][1] = (2000 as i32);
__init[2][2][2] = (2000 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1027 as i32);
__init[2][3][1] = (2000 as i32);
__init[2][3][2] = (2000 as i32);
__init[2][3][3] = (0 as i32);
__init[3][0][0] = (0 as i32);
__init[3][0][1] = (0 as i32);
__init[3][0][2] = (0 as i32);
__init[3][0][3] = (0 as i32);
__init[3][1][0] = (1575 as i32);
__init[3][1][1] = (1575 as i32);
__init[3][1][2] = (1575 as i32);
__init[3][1][3] = (0 as i32);
__init[3][2][0] = (1575 as i32);
__init[3][2][1] = (1575 as i32);
__init[3][2][2] = (1575 as i32);
__init[3][2][3] = (0 as i32);
__init[3][3][0] = (1575 as i32);
__init[3][3][1] = (1575 as i32);
__init[3][3][2] = (1575 as i32);
__init[3][3][3] = (0 as i32);
__init[4][0][0] = (0 as i32);
__init[4][0][1] = (0 as i32);
__init[4][0][2] = (0 as i32);
__init[4][0][3] = (0 as i32);
__init[4][1][0] = (1400 as i32);
__init[4][1][1] = (1400 as i32);
__init[4][1][2] = (1400 as i32);
__init[4][1][3] = (0 as i32);
__init[4][2][0] = (1400 as i32);
__init[4][2][1] = (1400 as i32);
__init[4][2][2] = (1400 as i32);
__init[4][2][3] = (0 as i32);
__init[4][3][0] = (1400 as i32);
__init[4][3][1] = (1400 as i32);
__init[4][3][2] = (1400 as i32);
__init[4][3][3] = (0 as i32);
__init[5][0][0] = (0 as i32);
__init[5][0][1] = (0 as i32);
__init[5][0][2] = (0 as i32);
__init[5][0][3] = (0 as i32);
__init[5][1][0] = (1200 as i32);
__init[5][1][1] = (1200 as i32);
__init[5][1][2] = (1200 as i32);
__init[5][1][3] = (0 as i32);
__init[5][2][0] = (1200 as i32);
__init[5][2][1] = (1200 as i32);
__init[5][2][2] = (1200 as i32);
__init[5][2][3] = (0 as i32);
__init[5][3][0] = (1200 as i32);
__init[5][3][1] = (1200 as i32);
__init[5][3][2] = (1200 as i32);
__init[5][3][3] = (0 as i32);
__init[6][0][0] = (0 as i32);
__init[6][0][1] = (0 as i32);
__init[6][0][2] = (0 as i32);
__init[6][0][3] = (0 as i32);
__init[6][1][0] = (1050 as i32);
__init[6][1][1] = (1050 as i32);
__init[6][1][2] = (1050 as i32);
__init[6][1][3] = (0 as i32);
__init[6][2][0] = (1050 as i32);
__init[6][2][1] = (1050 as i32);
__init[6][2][2] = (1050 as i32);
__init[6][2][3] = (0 as i32);
__init[6][3][0] = (1050 as i32);
__init[6][3][1] = (1050 as i32);
__init[6][3][2] = (1050 as i32);
__init[6][3][3] = (0 as i32);
__init } };
    pub static pbr_vth2_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (918 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1161 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1443 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (824 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (988 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1231 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (667 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (839 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1035 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth3_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (980 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1224 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1482 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (878 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1051 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1278 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (722 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (894 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1075 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth4_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1043 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1278 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1522 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (933 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1082 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1294 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (753 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (925 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1090 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth5_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1098 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1341 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1561 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (988 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1137 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1333 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (800 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (973 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1129 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth6_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1137 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1380 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1584 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (1027 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1176 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1349 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (831 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (996 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1137 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth7_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1184 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1420 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1600 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (1059 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1208 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1365 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (918 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (1051 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1153 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth8_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1239 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1482 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1639 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (1114 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1263 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1380 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (988 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (1114 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1192 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth9_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1278 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1522 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1663 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (1192 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1302 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1420 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (1051 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (1184 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1224 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth10_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1380 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1600 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1686 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (1286 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1404 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1459 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (1145 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (1255 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1278 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth11_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1482 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1686 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1725 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (1357 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1498 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1498 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (1208 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (1318 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1341 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth12_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1584 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1765 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1780 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (1514 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1600 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1529 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (1427 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (1467 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1404 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth13_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1663 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1843 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1867 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (1671 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1702 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1569 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (1561 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (1616 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1475 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth14_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (1780 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (1922 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (1945 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (1827 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (1835 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1631 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (1741 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (1788 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1537 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth15_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (2000 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (2000 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (2000 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (2000 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (2000 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (1686 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (2000 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (2000 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (1600 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static mut wsa_pa_gain_text: [*const u8; 19] = unsafe { { let mut __init: [*const u8; 19] = core::mem::zeroed();
__init[0] = ((b"G_21_DB\0".as_ptr()) as *const u8);
__init[1] = ((b"G_19P5_DBG_18_DB\0".as_ptr()) as *const u8);
__init[2] = ((b"G_16P5_DB\0".as_ptr()) as *const u8);
__init[3] = ((b"G_15_DB\0".as_ptr()) as *const u8);
__init[4] = ((b"G_13P5_DB\0".as_ptr()) as *const u8);
__init[5] = ((b"G_12_DB\0".as_ptr()) as *const u8);
__init[6] = ((b"G_10P5_DB\0".as_ptr()) as *const u8);
__init[7] = ((b"G_9_DB\0".as_ptr()) as *const u8);
__init[8] = ((b"G_7P5_DB\0".as_ptr()) as *const u8);
__init[9] = ((b"G_6_DB\0".as_ptr()) as *const u8);
__init[10] = ((b"G_4P5_DB\0".as_ptr()) as *const u8);
__init[11] = ((b"G_3_DB\0".as_ptr()) as *const u8);
__init[12] = ((b"G_1P5_DB\0".as_ptr()) as *const u8);
__init[13] = ((b"G_0_DB\0".as_ptr()) as *const u8);
__init[14] = ((b"G_M1P5_DB\0".as_ptr()) as *const u8);
__init[15] = ((b"G_M3_DB\0".as_ptr()) as *const u8);
__init[16] = ((b"G_M4P5_DBG_M6_DB\0".as_ptr()) as *const u8);
__init[17] = ((b"G_M7P5_DB\0".as_ptr()) as *const u8);
__init[18] = ((b"G_M9_DB\0".as_ptr()) as *const u8);
__init } };
    pub static wsa_pa_gain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((19 as u64)) as u32);
__init.texts = (((&raw mut (wsa_pa_gain_text))) as *const *const u8);
__init } };
    pub static mut wsa884x_codec_info_ops: snd_info_entry_ops = unsafe { { let mut __init: snd_info_entry_ops = core::mem::zeroed();
__init.read = Some(wsa884x_codec_version_read);
__init } };
    pub static mut wsa884x_variant_ops: snd_info_entry_ops = unsafe { { let mut __init: snd_info_entry_ops = core::mem::zeroed();
__init.read = Some(wsa884x_variant_read);
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
__init.max = (1 as i32);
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
__init.max = (1 as i32);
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
    pub static wsa884x_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 8]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 8]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"WSA PA Gain\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(wsa_pa_gain_get);
(*__p)[0].put = Some(wsa_pa_gain_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (wsa_pa_gain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"WSA Temp\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(wsa_get_temp);
(*__p)[1].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"WSA Get DevNum\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(wsa884x_get_dev_num);
(*__p)[2].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"WSA MODE\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(wsa_dev_mode_get);
(*__p)[3].put = Some(wsa_dev_mode_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"COMP Switch\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(wsa884x_get_compander);
(*__p)[4].put = Some(wsa884x_set_compander);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"VISENSE Switch\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(wsa884x_get_visense);
(*__p)[5].put = Some(wsa884x_set_visense);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_4))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"PBR Switch\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(wsa884x_get_pbr);
(*__p)[6].put = Some(wsa884x_set_pbr);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_5))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"CPS Switch\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(wsa884x_get_cps);
(*__p)[7].put = Some(wsa884x_set_cps);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_6))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static wsa884x_dapm_widgets: [snd_soc_dapm_widget; 3] = unsafe { { let mut __init: [snd_soc_dapm_widget; 3] = core::mem::zeroed();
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
__init[1].event = Some(wsa884x_enable_swr_dac_port);
__init[1].event_flags = (((15 as i32)) as u16);
__init[2].id = (((14 as i32)) as u32);
__init[2].name = ((b"SPKR\0".as_ptr()) as *const u8);
__init[2].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[2].num_kcontrols = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[2].event = Some(wsa884x_spkr_event);
__init[2].event_flags = (((6 as i32)) as u16);
__init } };
    pub static wsa884x_audio_map: [snd_soc_dapm_route; 2] = unsafe { { let mut __init: [snd_soc_dapm_route; 2] = core::mem::zeroed();
__init[0].sink = ((b"SWR DAC_Port\0".as_ptr()) as *const u8);
__init[0].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[0].source = ((b"IN\0".as_ptr()) as *const u8);
__init[1].sink = ((b"SPKR\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"SWR DAC_Port\0".as_ptr()) as *const u8);
__init } };
    pub static soc_codec_dev_wsa884x_wsa: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = ((b"\0".as_ptr()) as *const u8);
__init.probe = Some(wsa884x_codec_probe);
__init.remove = Some(wsa884x_codec_remove);
__init.controls = (((((&raw const (wsa884x_snd_controls))) as *const [snd_kcontrol_new; 8])) as *const snd_kcontrol_new);
__init.num_controls = (((8 as u64)) as u32);
__init.dapm_widgets = (((&raw const (wsa884x_dapm_widgets))) as *const snd_soc_dapm_widget);
__init.num_dapm_widgets = (((3 as u64)) as u32);
__init.dapm_routes = (((&raw const (wsa884x_audio_map))) as *const snd_soc_dapm_route);
__init.num_dapm_routes = (((2 as u64)) as u32);
__init.suspend = Some(wsa884x_soc_codec_suspend);
__init.resume = Some(wsa884x_soc_codec_resume);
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
    pub static wsa884x_proc_ops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(wsa884x_proc_read);
__init } };
    pub static wsa884x_swr_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend_late = Some(wsa884x_swr_suspend);
__init.resume_early = Some(wsa884x_swr_resume);
__init } };
    pub static wsa884x_swr_id: [swr_device_id; 3] = unsafe { { let mut __init: [swr_device_id; 3] = core::mem::zeroed();
__init[0].name[0] = 119u8;
__init[0].name[1] = 115u8;
__init[0].name[2] = 97u8;
__init[0].name[3] = 56u8;
__init[0].name[4] = 56u8;
__init[0].name[5] = 52u8;
__init[0].name[6] = 120u8;
__init[0].driver_data = (0 as u64);
__init[1].name[0] = 119u8;
__init[1].name[1] = 115u8;
__init[1].name[2] = 97u8;
__init[1].name[3] = 56u8;
__init[1].name[4] = 56u8;
__init[1].name[5] = 52u8;
__init[1].name[6] = 120u8;
__init[1].name[7] = 95u8;
__init[1].name[8] = 50u8;
__init[1].driver_data = (0 as u64);
__init } };
    pub static wsa884x_swr_dt_match: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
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
__init[0].compatible[10] = 52u8;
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
__init[1].compatible[10] = 52u8;
__init[1].compatible[11] = 120u8;
__init[1].compatible[12] = 95u8;
__init[1].compatible[13] = 50u8;
__init } };
    pub static mut wsa884x_swr_driver: swr_driver = unsafe { { let mut __init: swr_driver = core::mem::zeroed();
__init.driver.name = ((b"wsa884x\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (wsa884x_swr_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (wsa884x_swr_dt_match))) as *const of_device_id);
__init.probe = Some(wsa884x_swr_probe);
__init.remove = Some(wsa884x_swr_remove);
__init.id_table = (((&raw const (wsa884x_swr_id))) as *const swr_device_id);
__init } };
}
use __globals::reg_init;
use __globals::reg_init_2S;
use __globals::reg_init_uvlo;
use __globals::wsa884x_irqs;
use __globals::wsa884x_regmap_irq_chip;
use __globals::codec_debug_write_ops;
use __globals::codec_debug_read_ops;
use __globals::codec_debug_dump_ops;
use __globals::isense_gain_data;
use __globals::vsense_gain_data;
use __globals::pa_aux_no_comp;
use __globals::pbr_vth1_data;
use __globals::pbr_vth2_data;
use __globals::pbr_vth3_data;
use __globals::pbr_vth4_data;
use __globals::pbr_vth5_data;
use __globals::pbr_vth6_data;
use __globals::pbr_vth7_data;
use __globals::pbr_vth8_data;
use __globals::pbr_vth9_data;
use __globals::pbr_vth10_data;
use __globals::pbr_vth11_data;
use __globals::pbr_vth12_data;
use __globals::pbr_vth13_data;
use __globals::pbr_vth14_data;
use __globals::pbr_vth15_data;
use __globals::wsa_pa_gain_text;
use __globals::wsa_pa_gain_enum;
use __globals::wsa884x_codec_info_ops;
use __globals::wsa884x_variant_ops;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::__kforge_cl_4;
use __globals::__kforge_cl_5;
use __globals::__kforge_cl_6;
use __globals::wsa884x_snd_controls;
use __globals::__kforge_cl_7;
use __globals::swr_dac_port;
use __globals::wsa884x_dapm_widgets;
use __globals::wsa884x_audio_map;
use __globals::soc_codec_dev_wsa884x_wsa;
use __globals::wsa_dai;
use __globals::wsa884x_proc_ops;
use __globals::wsa884x_swr_pm_ops;
use __globals::wsa884x_swr_id;
use __globals::wsa884x_swr_dt_match;
use __globals::wsa884x_swr_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, wsa884x_swr_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, wsa884x_swr_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wsa884x_codec_info_create_codec_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wsa884x_codec_info_create_codec_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wsa884x_codec_get_dev_num: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wsa884x_codec_get_dev_num ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wsa884x_set_channel_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wsa884x_set_channel_map ; .previous");

// source line 220
unsafe extern "C" fn wsa884x_handle_post_irq(mut data: *mut core::ffi::c_void) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((data) as *mut wsa884x_priv);
    let mut sts1: u32 = (0 as u32);
    let mut sts2: u32 = (0 as u32);
    let mut retry: i32 = (2 as i32);
    if (!(!(wsa884x).is_null())) {
        return (0 as i32);
    }
    if (!(((*(wsa884x)).pa_mute) != 0)) {
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                (*(wsa884x)).pa_mute = (0 as i32);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    regmap_update_bits((*(wsa884x)).regmap, (((13360 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                }
                usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
                regmap_read((*(wsa884x)).regmap, (((13699 as i32)) as u32), (((&raw mut (sts1))) as *mut u32));
                regmap_read((*(wsa884x)).regmap, (((13700 as i32)) as u32), (((&raw mut (sts2))) as *mut u32));
                (*((*(wsa884x)).swr_slave)).slave_irq_pending = ((if (((sts1) != 0) || ((sts2) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
                (0 as i32);
                if (*((*(wsa884x)).swr_slave)).slave_irq_pending {
                    (0 as i32);
                    regmap_update_bits((*(wsa884x)).regmap, (((13360 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                    (*(wsa884x)).pa_mute = (1 as i32);
                    if ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
                        usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
                    }
                } else {
                    break '__kf_loop_1;
                }
            }
            if !((retry) != 0) { break '__kf_loop_1; }
        }
    }
    return (1 as i32);
}

// source line 262
unsafe extern "C" fn codec_debug_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 268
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

// source line 292
unsafe extern "C" fn is_swr_slave_reg_readable(mut reg: i32) -> bool {
    let mut ret: i32 = (1 as i32);
    if ((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((reg) > ((70 as i32)))) && (((reg) < ((74 as i32)))))) || (((((reg) > ((74 as i32)))) && (((reg) < ((80 as i32)))))))) || (((((reg) > ((85 as i32)))) && (((reg) < ((96 as i32)))))))) || (((((reg) > ((96 as i32)))) && (((reg) < ((112 as i32)))))))) || (((((reg) > ((112 as i32)))) && (((reg) < ((192 as i32)))))))) || (((((reg) > ((193 as i32)))) && (((reg) < ((200 as i32)))))))) || (((((reg) > ((200 as i32)))) && (((reg) < ((208 as i32)))))))) || (((((reg) > ((208 as i32)))) && (((reg) < ((224 as i32)))))))) || (((((reg) > ((224 as i32)))) && (((reg) < ((240 as i32)))))))) || (((((reg) > ((240 as i32)))) && (((reg) < ((256 as i32)))))))) || (((((reg) > ((261 as i32)))) && (((reg) < ((288 as i32)))))))) || (((((reg) > ((517 as i32)))) && (((reg) < ((544 as i32)))))))) || (((((reg) > ((773 as i32)))) && (((reg) < ((800 as i32)))))))) || (((((reg) > ((1029 as i32)))) && (((reg) < ((1056 as i32)))))))) || (((((reg) > ((1285 as i32)))) && (((reg) < ((1312 as i32)))))))) || (((((reg) > ((1541 as i32)))) && (((reg) < ((1568 as i32)))))))) || (((((reg) > ((295 as i32)))) && (((reg) < ((304 as i32)))))))) || (((((reg) > ((551 as i32)))) && (((reg) < ((560 as i32)))))))) || (((((reg) > ((807 as i32)))) && (((reg) < ((816 as i32)))))))) || (((((reg) > ((1063 as i32)))) && (((reg) < ((1072 as i32)))))))) || (((((reg) > ((1319 as i32)))) && (((reg) < ((1328 as i32)))))))) || (((((reg) > ((1575 as i32)))) && (((reg) < ((1584 as i32)))))))) || (((((reg) > ((311 as i32)))) && (((reg) < ((512 as i32)))))))) || (((((reg) > ((567 as i32)))) && (((reg) < ((768 as i32)))))))) || (((((reg) > ((823 as i32)))) && (((reg) < ((1024 as i32)))))))) || (((((reg) > ((1079 as i32)))) && (((reg) < ((1280 as i32)))))))) || (((((reg) > ((1335 as i32)))) && (((reg) < ((1536 as i32)))))))) || (((((reg) > ((1591 as i32)))) && (((reg) < ((3840 as i32)))))))) || (((((reg) > ((3845 as i32)))) && (((reg) < ((3872 as i32)))))))) || (((((reg) > ((3877 as i32)))) && (((reg) < ((3888 as i32)))))))) || (((((reg) > ((3893 as i32)))) && (((reg) < ((8192 as i32))))))) {
        ret = (0 as i32);
    }
    return (ret) != 0;
}

// source line 332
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
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_slave_reg_show\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: fail to fill the buffer\n\0".as_ptr()) as *const u8), ((b"swr_slave_reg_show\0".as_ptr()) as *const u8)) };
}
 };
                    total = ((((14 as i32)).wrapping_neg()) as i64);
                    break '__lbl_copy_err;
                }
                if ((((((total).wrapping_add(((len) as i64)))) as u64)) >= (((count).wrapping_sub((((1 as i32)) as u64))))) {
                    break '__kf_loop_1;
                }
                if (copy_to_user((((ubuf).wrapping_offset((total) as isize)) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swr_slave_reg_show\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: fail to copy reg dump\n\0".as_ptr()) as *const u8), ((b"swr_slave_reg_show\0".as_ptr()) as *const u8)) };
}
 };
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

// source line 370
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

// source line 388
unsafe extern "C" fn codec_debug_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wsa884x = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    snprintf((((&raw mut (lbuf))) as *mut u8), (8u64), ((b"0x%x\n\0".as_ptr()) as *const u8), (((*(wsa884x)).read_data) & ((((255 as i32)) as u32))));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (lbuf))) as *mut u8)) as *const core::ffi::c_void), strnlen((((((&raw mut (lbuf))) as *mut u8)) as *const u8), (((7 as i32)) as u64)));
}

// source line 416
unsafe extern "C" fn codec_debug_peek_write(mut file: *mut file, mut ubuf: *const u8, mut cnt: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut rc: i32 = (0 as i32);
    let mut param: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    if (((((((!((cnt) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wsa884x = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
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
    swr_read(pdev, (*(pdev)).dev_num, (((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u16), (((((&raw mut (*(wsa884x)).read_data)) as *mut u32)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    if ((rc) == ((0 as i32))) {
        rc = ((cnt) as i32);
    } else {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"codec_debug_peek_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: rc = %d\n\0".as_ptr()) as *const u8), ((b"codec_debug_peek_write\0".as_ptr()) as *const u8), rc) };
}
 };
    }
    return ((rc) as i64);
}

// source line 459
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
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"codec_debug_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: rc = %d\n\0".as_ptr()) as *const u8), ((b"codec_debug_write\0".as_ptr()) as *const u8), rc) };
}
 };
    }
    return ((rc) as i64);
}

// source line 512
unsafe extern "C" fn wsa884x_regcache_sync(mut wsa884x: *mut wsa884x_priv) {
    mutex_lock((((&raw mut (*(wsa884x)).res_lock)) as *mut mutex));
    regcache_mark_dirty((*(wsa884x)).regmap);
    regcache_sync((*(wsa884x)).regmap);
    mutex_unlock((((&raw mut (*(wsa884x)).res_lock)) as *mut mutex));
}

// source line 520
unsafe extern "C" fn wsa884x_saf2war_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_saf2war_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_saf2war_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 527
unsafe extern "C" fn wsa884x_war2saf_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_war2saf_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_war2saf_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 534
unsafe extern "C" fn wsa884x_otp_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_otp_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_otp_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 541
unsafe extern "C" fn wsa884x_ocp_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_ocp_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_ocp_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 548
unsafe extern "C" fn wsa884x_clip_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_clip_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_clip_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 555
unsafe extern "C" fn wsa884x_pdm_wd_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut wsa884x: *mut wsa884x_priv = ((data) as *mut wsa884x_priv);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    if (!(!(wsa884x).is_null())) {
        return (0 as u32);
    }
    component = (*(wsa884x)).component;
    snd_soc_component_update_bits(component, (((13451 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    snd_soc_component_update_bits(component, (((13451 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_pdm_wd_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_pdm_wd_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 573
unsafe extern "C" fn wsa884x_clk_wd_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_clk_wd_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_clk_wd_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 580
unsafe extern "C" fn wsa884x_ext_int_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_ext_int_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_ext_int_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 587
unsafe extern "C" fn wsa884x_uvlo_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_uvlo_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_uvlo_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 594
unsafe extern "C" fn wsa884x_pa_on_err_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut pa_fsm_sta: u8 = (0 as u8);
    let mut pa_fsm_err: u8 = (0 as u8);
    let mut wsa884x: *mut wsa884x_priv = ((data) as *mut wsa884x_priv);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    if (!(!(wsa884x).is_null())) {
        return (0 as u32);
    }
    component = (*(wsa884x)).component;
    if (!(!(component).is_null())) {
        return (0 as u32);
    }
    snd_soc_component_update_bits(component, (((13360 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    pa_fsm_sta = ((((snd_soc_component_read(component, (((13366 as i32)) as u32))) & ((((31 as i32)) as u32)))) as u8);
    if (pa_fsm_sta) != 0 {
        pa_fsm_err = ((snd_soc_component_read(component, (((13368 as i32)) as u32))) as u8);
    }
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_pa_on_err_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wsa884x_pa_on_err_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    snd_soc_component_update_bits(component, (((13361 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
    snd_soc_component_update_bits(component, (((13361 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13361 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
    return (((1 as i32)) as u32);
}

// source line 628
unsafe extern "C" fn wsa884x_set_gain_parameters(mut component: *mut snd_soc_component) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut igain: u8 = 0 as u8;
    let mut vgain: u8 = 0 as u8;
    match (((*(wsa884x)).bat_cfg) as i128) {
        1 | 4 => '__kf_sw_1: {
            match (((((*(wsa884x)).system_gain) as i32)) as i128) {
                0 => '__kf_sw_2: {
                    (*(wsa884x)).comp_offset = (0 as i32);
                    (*(wsa884x)).min_gain = (14 as i32);
                    (*(wsa884x)).pa_aux_gain = (7 as i32);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    (*(wsa884x)).comp_offset = (1 as i32);
                    (*(wsa884x)).min_gain = (15 as i32);
                    (*(wsa884x)).pa_aux_gain = (6 as i32);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    (*(wsa884x)).comp_offset = (2 as i32);
                    (*(wsa884x)).min_gain = (16 as i32);
                    (*(wsa884x)).pa_aux_gain = (5 as i32);
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    (*(wsa884x)).comp_offset = (3 as i32);
                    (*(wsa884x)).min_gain = (17 as i32);
                    (*(wsa884x)).pa_aux_gain = (4 as i32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    (*(wsa884x)).comp_offset = (4 as i32);
                    (*(wsa884x)).min_gain = (18 as i32);
                    (*(wsa884x)).pa_aux_gain = (3 as i32);
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        3 | 6 => '__kf_sw_1: {
            (*(wsa884x)).comp_offset = (0 as i32);
            (*(wsa884x)).min_gain = (9 as i32);
            (*(wsa884x)).pa_aux_gain = (8 as i32);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            (*(wsa884x)).comp_offset = (0 as i32);
            (*(wsa884x)).min_gain = (6 as i32);
            (*(wsa884x)).pa_aux_gain = (9 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(wsa884x)).comp_offset = (0 as i32);
            (*(wsa884x)).min_gain = (14 as i32);
            (*(wsa884x)).pa_aux_gain = (7 as i32);
            break '__kf_sw_1;
        },
    }
    igain = (*((((((((&raw const (isense_gain_data))) as *mut [u8; 4])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *const u8)).wrapping_offset(((*(wsa884x)).rload) as isize));
    vgain = (*((((&raw const (vsense_gain_data))) as *const u8)).wrapping_offset(((*(wsa884x)).system_gain) as isize));
    snd_soc_component_update_bits(component, (((12321 as i32)) as u32), (((224 as i32)) as u32), ((((((igain) as i32)) << (((5 as i32)) as u32))) as u32));
    snd_soc_component_update_bits(component, (((12320 as i32)) as u32), (((224 as i32)) as u32), ((((((vgain) as i32)) << (((5 as i32)) as u32))) as u32));
    snd_soc_component_update_bits(component, (((13497 as i32)) as u32), (((31 as i32)) as u32), (((*(wsa884x)).min_gain) as u32));
    if (*(wsa884x)).comp_enable {
        snd_soc_component_update_bits(component, (((13488 as i32)) as u32), (((7 as i32)) as u32), (((*(wsa884x)).comp_offset) as u32));
        snd_soc_component_update_bits(component, (((13489 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    } else {
        (*(wsa884x)).pa_aux_gain = (((*((((&raw const (pa_aux_no_comp))) as *const u8)).wrapping_offset(((*(wsa884x)).pa_gain) as isize))) as i32);
        snd_soc_component_update_bits(component, (((13489 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        snd_soc_component_update_bits(component, (((13489 as i32)) as u32), (((62 as i32)) as u32), (((((((*(wsa884x)).pa_gain) as i32)) << (((1 as i32)) as u32))) as u32));
    }
    return (0 as i32);
}

// source line 710
unsafe extern "C" fn wsa884x_set_pbr_parameters(mut component: *mut snd_soc_component) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut vth1_reg_val: i32 = 0 as i32;
    let mut vth2_reg_val: i32 = 0 as i32;
    let mut vth3_reg_val: i32 = 0 as i32;
    let mut vth4_reg_val: i32 = 0 as i32;
    let mut vth5_reg_val: i32 = 0 as i32;
    let mut vth6_reg_val: i32 = 0 as i32;
    let mut vth7_reg_val: i32 = 0 as i32;
    let mut vth8_reg_val: i32 = 0 as i32;
    let mut vth9_reg_val: i32 = 0 as i32;
    let mut vth10_reg_val: i32 = 0 as i32;
    let mut vth11_reg_val: i32 = 0 as i32;
    let mut vth12_reg_val: i32 = 0 as i32;
    let mut vth13_reg_val: i32 = 0 as i32;
    let mut vth14_reg_val: i32 = 0 as i32;
    let mut vth15_reg_val: i32 = 0 as i32;
    let mut vth1_val: i32 = (*((((((((((((&raw const (pbr_vth1_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth2_val: i32 = (*((((((((((((&raw const (pbr_vth2_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth3_val: i32 = (*((((((((((((&raw const (pbr_vth3_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth4_val: i32 = (*((((((((((((&raw const (pbr_vth4_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth5_val: i32 = (*((((((((((((&raw const (pbr_vth5_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth6_val: i32 = (*((((((((((((&raw const (pbr_vth6_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth7_val: i32 = (*((((((((((((&raw const (pbr_vth7_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth8_val: i32 = (*((((((((((((&raw const (pbr_vth8_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth9_val: i32 = (*((((((((((((&raw const (pbr_vth9_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth10_val: i32 = (*((((((((((((&raw const (pbr_vth10_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth11_val: i32 = (*((((((((((((&raw const (pbr_vth11_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth12_val: i32 = (*((((((((((((&raw const (pbr_vth12_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth13_val: i32 = (*((((((((((((&raw const (pbr_vth13_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth14_val: i32 = (*((((((((((((&raw const (pbr_vth14_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    let mut vth15_val: i32 = (*((((((((((((&raw const (pbr_vth15_data))) as *mut [[i32; 4]; 7])).wrapping_offset(((*(wsa884x)).system_gain) as isize))) as *mut [i32; 4])).wrapping_offset(((*(wsa884x)).bat_cfg) as isize))) as *const i32)).wrapping_offset(((*(wsa884x)).rload) as isize));
    vth1_reg_val = (if ((vth1_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth1_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth2_reg_val = (if ((vth2_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth2_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth3_reg_val = (if ((vth3_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth3_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth4_reg_val = (if ((vth4_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth4_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth5_reg_val = (if ((vth5_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth5_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth6_reg_val = (if ((vth6_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth6_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth7_reg_val = (if ((vth7_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth7_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth8_reg_val = (if ((vth8_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth8_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth9_reg_val = (if ((vth9_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth9_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth10_reg_val = (if ((vth10_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth10_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth11_reg_val = (if ((vth11_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth11_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth12_reg_val = (if ((vth12_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth12_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth13_reg_val = (if ((vth13_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth13_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth14_reg_val = (if ((vth14_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth14_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    vth15_reg_val = (if ((vth15_val) != ((0 as i32))) { (({ let __a: i32 = ((((vth15_val).wrapping_sub((150 as i32)))).wrapping_mul((255 as i32))); let __b: i32 = (2000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))) } else { (0 as i32) });
    snd_soc_component_write(component, (((13537 as i32)) as u32), ((vth1_reg_val) as u32));
    snd_soc_component_write(component, (((13538 as i32)) as u32), ((vth2_reg_val) as u32));
    snd_soc_component_write(component, (((13539 as i32)) as u32), ((vth3_reg_val) as u32));
    snd_soc_component_write(component, (((13540 as i32)) as u32), ((vth4_reg_val) as u32));
    snd_soc_component_write(component, (((13541 as i32)) as u32), ((vth5_reg_val) as u32));
    snd_soc_component_write(component, (((13542 as i32)) as u32), ((vth6_reg_val) as u32));
    snd_soc_component_write(component, (((13543 as i32)) as u32), ((vth7_reg_val) as u32));
    snd_soc_component_write(component, (((13544 as i32)) as u32), ((vth8_reg_val) as u32));
    snd_soc_component_write(component, (((13545 as i32)) as u32), ((vth9_reg_val) as u32));
    snd_soc_component_write(component, (((13546 as i32)) as u32), ((vth10_reg_val) as u32));
    snd_soc_component_write(component, (((13547 as i32)) as u32), ((vth11_reg_val) as u32));
    snd_soc_component_write(component, (((13548 as i32)) as u32), ((vth12_reg_val) as u32));
    snd_soc_component_write(component, (((13549 as i32)) as u32), ((vth13_reg_val) as u32));
    snd_soc_component_write(component, (((13550 as i32)) as u32), ((vth14_reg_val) as u32));
    snd_soc_component_write(component, (((13551 as i32)) as u32), ((vth15_reg_val) as u32));
    return (0 as i32);
}

// source line 781
unsafe extern "C" fn wsa_noise_gate_write(mut component: *mut snd_soc_component, mut imode: i32) {
    match ((imode) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13362 as i32)) as u32), (((56 as i32)) as u32), (((48 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13362 as i32)) as u32), (((56 as i32)) as u32), (((32 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13362 as i32)) as u32), (((56 as i32)) as u32), (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13362 as i32)) as u32), (((56 as i32)) as u32), (((8 as i32)) as u32));
            break '__kf_sw_1;
        },
    }
}

// source line 804
unsafe extern "C" fn wsa_dev_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa884x)).dev_mode) as i64);
    {  };
    return (0 as i32);
}

// source line 819
unsafe extern "C" fn wsa_dev_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut dev_mode: i32 = 0 as i32;
    let mut wsa_dev_index: i32 = 0 as i32;
    if (((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) >= ((0 as i64)))) && ((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) < ((((2 as i32)) as i64))))) {
        dev_mode = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    } else {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    wsa_dev_index = { let __a: i32 = (((((*(wsa884x)).dev_index) as i32)).wrapping_sub((1 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    if ((((dev_mode).wrapping_add(((wsa_dev_index).wrapping_mul((2 as i32)))))) < ((4 as i32))) {
        (*(wsa884x)).dev_mode = dev_mode;
        (*(wsa884x)).system_gain = (((*((((&raw mut (*(wsa884x)).sys_gains)) as *mut u32)).wrapping_offset((((dev_mode).wrapping_add(((wsa_dev_index).wrapping_mul((2 as i32)))))) as isize))) as u8);
    } else {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 859
unsafe extern "C" fn wsa_pa_gain_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa884x)).pa_gain) as i64);
    {  };
    return (0 as i32);
}

// source line 874
unsafe extern "C" fn wsa_pa_gain_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    {  };
    (*(wsa884x)).pa_gain = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u8);
    return (0 as i32);
}

// source line 889
unsafe extern "C" fn wsa_get_temp(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut temp: i32 = (0 as i32);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        temp = (*(wsa884x)).curr_temp;
    } else {
        wsa884x_get_temperature(component, (((&raw mut (temp))) as *mut i32));
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((temp) as i64);
    return (0 as i32);
}

// source line 907
unsafe extern "C" fn wsa884x_codec_version_read(mut entry: *mut snd_info_entry, mut file_private_data: *mut core::ffi::c_void, mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: i64) -> i64 {
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    let mut buffer: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: i32 = (0 as i32);
    wsa884x = (((*(entry)).private_data) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_codec_version_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wsa884x priv is null\n\0".as_ptr()) as *const u8), ((b"wsa884x_codec_version_read\0".as_ptr()) as *const u8)) };
}
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match (((*(wsa884x)).version) as i128) {
        0 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WSA884X_1_0\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"VER_UNDEFINED\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, (((&raw mut (pos))) as *mut i64), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 937
unsafe extern "C" fn wsa884x_variant_read(mut entry: *mut snd_info_entry, mut file_private_data: *mut core::ffi::c_void, mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: i64) -> i64 {
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    let mut buffer: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: i32 = (0 as i32);
    wsa884x = (((*(entry)).private_data) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_variant_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wsa884x priv is null\n\0".as_ptr()) as *const u8), ((b"wsa884x_variant_read\0".as_ptr()) as *const u8)) };
}
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match (((*(wsa884x)).variant) as i128) {
        0 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WSA8840\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WSA8845\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WSA8845H\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"UNDEFINED\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, (((&raw mut (pos))) as *mut i64), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wsa884x_codec_info_create_codec_entry(mut codec_root: *mut snd_info_entry, mut component: *mut snd_soc_component) -> i32 {
    let mut version_entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut variant_entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    let mut name: [u8; 80] = core::mem::zeroed::<[u8; 80]>();
    if (((!(!(codec_root).is_null()))) || ((!(!(component).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    wsa884x = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    if !((*(wsa884x)).entry).is_null() {
        {  };
        return (0 as i32);
    }
    card = (*(component)).card;
    snprintf((((&raw mut (name))) as *mut u8), (80u64), ((b"%s.%llx\0".as_ptr()) as *const u8), ((b"wsa884x\0".as_ptr()) as *mut u8), (*((*(wsa884x)).swr_slave)).addr);
    (*(wsa884x)).entry = snd_info_create_module_entry((*(codec_root)).module, (((((&raw mut (name))) as *mut u8)) as *const u8), codec_root);
    if (!(!((*(wsa884x)).entry).is_null())) {
        {  };
        return ((12 as i32)).wrapping_neg();
    }
    (*((*(wsa884x)).entry)).mode = (((16749 as i32)) as u16);
    if ((snd_info_register((*(wsa884x)).entry)) < ((0 as i32))) {
        snd_info_free_entry((*(wsa884x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    version_entry = snd_info_create_card_entry((*(card)).snd_card, ((b"version\0".as_ptr()) as *const u8), (*(wsa884x)).entry);
    if (!(!(version_entry).is_null())) {
        {  };
        snd_info_free_entry((*(wsa884x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(version_entry)).private_data = ((wsa884x) as *mut core::ffi::c_void);
    (*(version_entry)).size = (((32 as i32)) as i64);
    (*(version_entry)).content = (((1 as i32)) as u16);
    ((*(version_entry)).c).ops = (((((&raw mut (wsa884x_codec_info_ops))) as *mut snd_info_entry_ops)) as *const snd_info_entry_ops);
    if ((snd_info_register(version_entry)) < ((0 as i32))) {
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(wsa884x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(wsa884x)).version_entry = version_entry;
    variant_entry = snd_info_create_card_entry((*(card)).snd_card, ((b"variant\0".as_ptr()) as *const u8), (*(wsa884x)).entry);
    if (!(!(variant_entry).is_null())) {
        {  };
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(wsa884x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(variant_entry)).private_data = ((wsa884x) as *mut core::ffi::c_void);
    (*(variant_entry)).size = (((32 as i32)) as i64);
    (*(variant_entry)).content = (((1 as i32)) as u16);
    ((*(variant_entry)).c).ops = (((((&raw mut (wsa884x_variant_ops))) as *mut snd_info_entry_ops)) as *const snd_info_entry_ops);
    if ((snd_info_register(variant_entry)) < ((0 as i32))) {
        snd_info_free_entry(variant_entry);
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(wsa884x)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(wsa884x)).variant_entry = variant_entry;
    return (0 as i32);
}

// source line 1080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wsa884x_codec_get_dev_num(mut component: *mut snd_soc_component) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wsa884x = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_codec_get_dev_num\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wsa884x component is NULL\n\0".as_ptr()) as *const u8), ((b"wsa884x_codec_get_dev_num\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(wsa884x)).swr_slave)).dev_num) as i32);
}

// source line 1097
unsafe extern "C" fn wsa884x_get_dev_num(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wsa884x = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_get_dev_num\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wsa884x component is NULL\n\0".as_ptr()) as *const u8), ((b"wsa884x_get_dev_num\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((*(wsa884x)).swr_slave)).dev_num) as i64);
    return (0 as i32);
}

// source line 1117
unsafe extern "C" fn wsa884x_get_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa884x)).comp_enable) as i64);
    return (0 as i32);
}

// source line 1132
unsafe extern "C" fn wsa884x_validate_dt_configuration_params(mut component: *mut snd_soc_component, mut irload: u8, mut ibat_cfg_dts: u8, mut isystem_gain: u8) -> bool {
    let mut bat_cfg_reg: u8 = 0 as u8;
    let mut is_invalid_flag: bool = ((1 as i32)) != 0;
    bat_cfg_reg = ((snd_soc_component_read(component, (((13569 as i32)) as u32))) as u8);
    { {
}
_dev_info((((*(component)).dev) as *const device), ((b"VPHX EN Status: %d\0".as_ptr()) as *const u8), ((bat_cfg_reg) as i32));
 };
    if ((((((((ibat_cfg_dts) as i32)) == ((4 as i32)))) || (((((ibat_cfg_dts) as i32)) == ((5 as i32)))))) || (((((ibat_cfg_dts) as i32)) == ((6 as i32))))) {
        ibat_cfg_dts = (0 as u8);
    }
    if (((((((((((0 as i32)) <= (((irload) as i32)))) && (((((irload) as i32)) < ((4 as i32)))))) && ((((((0 as i32)) <= (((isystem_gain) as i32)))) && (((((isystem_gain) as i32)) < ((19 as i32)))))))) && ((((((0 as i32)) <= (((ibat_cfg_dts) as i32)))) && (((((ibat_cfg_dts) as i32)) < ((7 as i32)))))))) && (((((ibat_cfg_dts) as i32)) == (((bat_cfg_reg) as i32))))) {
        is_invalid_flag = ((0 as i32)) != 0;
    }
    return is_invalid_flag;
}

// source line 1153
unsafe extern "C" fn wsa884x_set_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    (*(wsa884x)).comp_enable = (value) != 0;
    return (0 as i32);
}

// source line 1167
unsafe extern "C" fn wsa884x_get_visense(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa884x)).visense_enable) as i64);
    return (0 as i32);
}

// source line 1178
unsafe extern "C" fn wsa884x_set_visense(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    (*(wsa884x)).visense_enable = (value) != 0;
    return (0 as i32);
}

// source line 1192
unsafe extern "C" fn wsa884x_get_pbr(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa884x)).pbr_enable) as i64);
    return (0 as i32);
}

// source line 1203
unsafe extern "C" fn wsa884x_set_pbr(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    (*(wsa884x)).pbr_enable = (value) != 0;
    return (0 as i32);
}

// source line 1217
unsafe extern "C" fn wsa884x_get_cps(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa884x)).cps_enable) as i64);
    return (0 as i32);
}

// source line 1228
unsafe extern "C" fn wsa884x_set_cps(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    (*(wsa884x)).cps_enable = (value) != 0;
    return (0 as i32);
}

// source line 1273
unsafe extern "C" fn wsa884x_set_port(mut component: *mut snd_soc_component, mut port_idx: i32, mut port_id: *mut u8, mut num_ch: *mut u8, mut ch_mask: *mut u8, mut ch_rate: *mut u32, mut port_type: *mut u8) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    (*(port_id)) = ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).port_id;
    (*(num_ch)) = ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).num_ch;
    (*(ch_mask)) = ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).ch_mask;
    (*(ch_rate)) = ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).ch_rate;
    (*(port_type)) = ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((port_idx) as isize))).port_type;
    return (0 as i32);
}

// source line 1287
unsafe extern "C" fn wsa884x_enable_swr_dac_port(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut port_id: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut num_ch: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ch_mask: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ch_rate: [u32; 6] = core::mem::zeroed::<[u32; 6]>();
    let mut port_type: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut num_port: u8 = (0 as u8);
    {  };
    if ((wsa884x) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wsa884x_set_port(component, (0 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
            if (((*(wsa884x)).dev_mode) == ((1 as i32))) {
                (*((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize)) = (((4800000 as i32)) as u32);
            }
            { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
            if (*(wsa884x)).comp_enable {
                wsa884x_set_port(component, (1 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                set_bit((0 as i64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            if (*(wsa884x)).pbr_enable {
                wsa884x_set_port(component, (3 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                set_bit((((2 as i32)) as i64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            if (*(wsa884x)).visense_enable {
                wsa884x_set_port(component, (4 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                set_bit((((1 as i32)) as i64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            if (*(wsa884x)).cps_enable {
                wsa884x_set_port(component, (5 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                set_bit((((3 as i32)) as i64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            swr_connect_port((*(wsa884x)).swr_slave, (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), num_port, (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            set_bit((0 as i64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wsa884x_set_port(component, (0 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
            { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
            if ((((((*(wsa884x)).comp_enable) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wsa884x_set_port(component, (1 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                clear_bit((0 as i64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            if ((((((*(wsa884x)).pbr_enable) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wsa884x_set_port(component, (3 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                clear_bit((((2 as i32)) as i64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            if ((((((*(wsa884x)).visense_enable) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wsa884x_set_port(component, (4 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                clear_bit((((1 as i32)) as i64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            if ((((((*(wsa884x)).cps_enable) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wsa884x_set_port(component, (5 as i32), (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset((num_port) as isize))) as *mut u32), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset((num_port) as isize))) as *mut u8));
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
                clear_bit((((3 as i32)) as i64), (((((&raw mut (*(wsa884x)).port_status_mask)) as *mut u64)) as *mut u64));
            }
            swr_disconnect_port((*(wsa884x)).swr_slave, (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), num_port, (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (swr_set_device_group((*(wsa884x)).swr_slave, (0 as u8))) != 0 {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_enable_swr_dac_port\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: set num ch failed\n\0".as_ptr()) as *const u8), ((b"wsa884x_enable_swr_dac_port\0".as_ptr()) as *const u8));
 };
                }
            }
            swr_slvdev_datapath_control((*(wsa884x)).swr_slave, (*((*(wsa884x)).swr_slave)).dev_num, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1415
unsafe extern "C" fn wsa884x_spkr_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    {  };
    match ((event) as i128) {
        2 => '__kf_sw_1: {
            swr_slvdev_datapath_control((*(wsa884x)).swr_slave, (*((*(wsa884x)).swr_slave)).dev_num, ((1 as i32)) != 0);
            wsa884x_set_gain_parameters(component);
            if (((*(wsa884x)).dev_mode) == ((0 as i32))) {
                snd_soc_component_update_bits(component, (((13488 as i32)) as u32), (((240 as i32)) as u32), (((240 as i32)) as u32));
            } else {
                snd_soc_component_update_bits(component, (((13488 as i32)) as u32), (((240 as i32)) as u32), (((48 as i32)) as u32));
                snd_soc_component_update_bits(component, (((13338 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                snd_soc_component_update_bits(component, (((12362 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
            }
            if (*(wsa884x)).pbr_enable {
                snd_soc_component_update_bits(component, (((12433 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
                match (((*(wsa884x)).bat_cfg) as i128) {
                    1 => '__kf_sw_2: {
                        snd_soc_component_update_bits(component, (((12433 as i32)) as u32), (((124 as i32)) as u32), (((84 as i32)) as u32));
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        snd_soc_component_update_bits(component, (((12433 as i32)) as u32), (((124 as i32)) as u32), (((68 as i32)) as u32));
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        snd_soc_component_update_bits(component, (((12433 as i32)) as u32), (((124 as i32)) as u32), (((52 as i32)) as u32));
                        break '__kf_sw_2;
                    },
                    _ => {}
                }
            } else {
                snd_soc_component_update_bits(component, (((12433 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
                if (((((*(wsa884x)).system_gain) as i32)) >= ((6 as i32))) {
                    snd_soc_component_update_bits(component, (((12433 as i32)) as u32), (((124 as i32)) as u32), (((84 as i32)) as u32));
                } else {
                    snd_soc_component_update_bits(component, (((12433 as i32)) as u32), (((124 as i32)) as u32), (((36 as i32)) as u32));
                }
            }
            swr_remove_from_group((*(wsa884x)).swr_slave, (*((*(wsa884x)).swr_slave)).dev_num);
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(((*(wsa884x)).pa_mute) != 0)))) {
                snd_soc_component_update_bits(component, (((13360 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13360 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((13451 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            clear_bit((0 as i64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *mut u64));
            clear_bit((((2 as i32)) as i64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *mut u64));
            (*(wsa884x)).pa_mute = (0 as i32);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wsa884x_set_channel_map(mut component: *mut snd_soc_component, mut port: *mut u8, mut num_port: u8, mut ch_mask: *mut u32, mut ch_rate: *mut u32, mut port_type: *mut u8) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut i: i32 = 0 as i32;
    if (((((((!(!(port).is_null()))) || ((!(!(ch_mask).is_null()))))) || ((!(!(ch_rate).is_null()))))) || (((((num_port) as i32)) > ((6 as i32))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_set_channel_map\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid port=%pK, ch_mask=%pK, ch_rate=%pK\n\0".as_ptr()) as *const u8), ((b"wsa884x_set_channel_map\0".as_ptr()) as *const u8), port, ch_mask, ch_rate);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_port) as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).port_id = (*(port).wrapping_offset((i) as isize));
            ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).ch_mask = (((*(ch_mask).wrapping_offset((i) as isize))) as u8);
            ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).ch_rate = (*(ch_rate).wrapping_offset((i) as isize));
            ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).num_ch = ((__sw_hweight8((*(ch_mask).wrapping_offset((i) as isize)))) as u8);
            if !(port_type).is_null() {
                ((*((((&raw mut (*(wsa884x)).port)) as *mut swr_port)).wrapping_offset((i) as isize))).port_type = (*(port_type).wrapping_offset((i) as isize));
            }
        }
    }
    return (0 as i32);
}

// source line 1538
unsafe extern "C" fn wsa884x_codec_init(mut component: *mut snd_soc_component) {
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut i: i32 = 0 as i32;
    if (!(!(wsa884x).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((35 as u64)))) { break '__kf_loop_1; }
            snd_soc_component_update_bits(component, ((((*((((&raw const (reg_init))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).reg) as u32), ((((*((((&raw const (reg_init))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).mask) as u32), ((((*((((&raw const (reg_init))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).val) as u32));
        }
    }
    if (((*(wsa884x)).bat_cfg) == ((((2 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((10 as u64)))) { break '__kf_loop_2; }
                snd_soc_component_update_bits(component, ((((*((((&raw const (reg_init_2S))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).reg) as u32), ((((*((((&raw const (reg_init_2S))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).mask) as u32), ((((*((((&raw const (reg_init_2S))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).val) as u32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_3; }
            snd_soc_component_update_bits(component, ((((*((((&raw const (reg_init_uvlo))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).reg) as u32), ((((*((((&raw const (reg_init_uvlo))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).mask) as u32), ((((*((((&raw const (reg_init_uvlo))) as *const wsa_reg_mask_val)).wrapping_offset((i) as isize))).val) as u32));
        }
    }
    wsa_noise_gate_write(component, (*(wsa884x)).noise_gate_mode);
}

// source line 1565
unsafe extern "C" fn wsa884x_temp_reg_read(mut component: *mut snd_soc_component, mut wsa_temp_reg: *mut wsa_temp_register) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_temp_reg_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wsa884x is NULL\n\0".as_ptr()) as *const u8), ((b"wsa884x_temp_reg_read\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(wsa884x)).res_lock)) as *mut mutex));
    snd_soc_component_update_bits(component, (((13373 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13373 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13373 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13373 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13373 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13373 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13392 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    (*(wsa_temp_reg)).dmeas_msb = ((snd_soc_component_read(component, (((13394 as i32)) as u32))) as u8);
    (*(wsa_temp_reg)).dmeas_lsb = ((snd_soc_component_read(component, (((13395 as i32)) as u32))) as u8);
    snd_soc_component_update_bits(component, (((13392 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    (*(wsa_temp_reg)).d1_msb = ((snd_soc_component_read(component, (((14465 as i32)) as u32))) as u8);
    (*(wsa_temp_reg)).d1_lsb = ((snd_soc_component_read(component, (((14466 as i32)) as u32))) as u8);
    (*(wsa_temp_reg)).d2_msb = ((snd_soc_component_read(component, (((14467 as i32)) as u32))) as u8);
    (*(wsa_temp_reg)).d2_lsb = ((snd_soc_component_read(component, (((14468 as i32)) as u32))) as u8);
    snd_soc_component_update_bits(component, (((13373 as i32)) as u32), (((231 as i32)) as u32), (0 as u32));
    mutex_unlock((((&raw mut (*(wsa884x)).res_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1614
unsafe extern "C" fn wsa884x_get_temperature(mut component: *mut snd_soc_component, mut temp: *mut i32) -> i32 {
    let mut reg: wsa_temp_register = core::mem::zeroed::<wsa_temp_register>();
    let mut dmeas: i32 = 0 as i32;
    let mut d1: i32 = 0 as i32;
    let mut d2: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut temp_val: i32 = (0 as i32);
    let mut t1: i32 = ((10 as i32)).wrapping_neg();
    let mut t2: i32 = (150 as i32);
    let mut retry: u8 = (((3 as i32)) as u8);
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            ret = wsa884x_temp_reg_read(component, (((&raw mut (reg))) as *mut wsa_temp_register));
            if (ret) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_get_temperature\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: temp read failed: %d, current temp: %d\n\0".as_ptr()) as *const u8), ((b"wsa884x_get_temperature\0".as_ptr()) as *const u8), ret, (*(wsa884x)).curr_temp) };
}
 };
                if !(temp).is_null() {
                    (*(temp)) = (*(wsa884x)).curr_temp;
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_get_temperature\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"%s: Temperature registers[%d %d %d %d] are out of range\n\0".as_ptr()) as *const u8), ((b"wsa884x_get_temperature\0".as_ptr()) as *const u8), (((reg).d1_msb) as i32), (((reg).d1_lsb) as i32), (((reg).d2_msb) as i32), (((reg).d2_lsb) as i32)) };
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
    (*(wsa884x)).curr_temp = temp_val;
    if !(temp).is_null() {
        (*(temp)) = temp_val;
    }
    (0 as i32);
    return ret;
}

// source line 1683
unsafe extern "C" fn wsa884x_codec_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut w_name: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    let mut dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut variant: i32 = (0 as i32);
    let mut version: i32 = (0 as i32);
    let mut dapm: *mut snd_soc_dapm_context = snd_soc_component_to_dapm(component);
    if (!(!(wsa884x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(component)).name_prefix).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    snd_soc_component_init_regmap(component, (*(wsa884x)).regmap);
    dev = (*(wsa884x)).swr_slave;
    (*(wsa884x)).component = component;
    variant = ((((snd_soc_component_read(component, (((14464 as i32)) as u32))) & ((((15 as i32)) as u32)))) as i32);
    (*(wsa884x)).variant = variant;
    version = ((((snd_soc_component_read(component, (((13313 as i32)) as u32))) & ((((255 as i32)) as u32)))) as i32);
    (*(wsa884x)).version = version;
    (*(wsa884x)).comp_offset = (2 as i32);
    wsa884x_codec_init(component);
    (*(wsa884x)).global_pa_cnt = (0 as i32);
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), ((*((*(wsa884x)).dai_driver)).playback).stream_name, (40 as u64));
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

// source line 1738
unsafe extern "C" fn wsa884x_codec_remove(mut component: *mut snd_soc_component) {
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        return;
    }
    snd_soc_component_exit_regmap(component);
    return;
}

// source line 1750
unsafe extern "C" fn wsa884x_soc_codec_suspend(mut component: *mut snd_soc_component) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        return (0 as i32);
    }
    (*(wsa884x)).dapm_bias_off = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 1761
unsafe extern "C" fn wsa884x_soc_codec_resume(mut component: *mut snd_soc_component) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        return (0 as i32);
    }
    (*(wsa884x)).dapm_bias_off = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 1786
unsafe extern "C" fn wsa884x_gpio_ctrl(mut wsa884x: *mut wsa884x_priv, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if enable {
        ret = msm_cdc_pinctrl_select_active_state((*(wsa884x)).wsa_rst_np);
    } else {
        ret = msm_cdc_pinctrl_select_sleep_state((*(wsa884x)).wsa_rst_np);
    }
    if ((ret) != ((0 as i32))) {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_gpio_ctrl\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(wsa884x)).dev) as *const device), ((b"%s: Failed to turn state %d; ret=%d\n\0".as_ptr()) as *const u8), ((b"wsa884x_gpio_ctrl\0".as_ptr()) as *const u8), ((enable) as i32), ret);
 };
        }
    }
    return ret;
}

// source line 1804
unsafe extern "C" fn wsa884x_swr_up(mut wsa884x: *mut wsa884x_priv) -> i32 {
    let mut ret: i32 = wsa884x_gpio_ctrl(wsa884x, ((1 as i32)) != 0);
    if (ret) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_swr_up\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(wsa884x)).dev) as *const device), ((b"%s: Failed to enable gpio\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_up\0".as_ptr()) as *const u8));
 };
        }
    }
    return ret;
}

// source line 1815
unsafe extern "C" fn wsa884x_swr_down(mut wsa884x: *mut wsa884x_priv) -> i32 {
    let mut ret: i32 = wsa884x_gpio_ctrl(wsa884x, ((0 as i32)) != 0);
    if (ret) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_swr_down\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(wsa884x)).dev) as *const device), ((b"%s: Failed to disable gpio\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_down\0".as_ptr()) as *const u8));
 };
        }
    }
    return ret;
}

// source line 1826
unsafe extern "C" fn wsa884x_swr_reset(mut wsa884x: *mut wsa884x_priv) -> i32 {
    let mut retry: u8 = (((5 as i32)) as u8);
    let mut devnum: u8 = (0 as u8);
    let mut pdev: *mut swr_device = (*(wsa884x)).swr_slave;
    '__kf_loop_1: while (((swr_get_logical_dev_num(pdev, (*(pdev)).addr, (((&raw mut (devnum))) as *mut u8))) != 0) && (((({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) as i32)) != 0)) {
        usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
    }
    (*(pdev)).dev_num = devnum;
    wsa884x_regcache_sync(wsa884x);
    return (0 as i32);
}

// source line 1843
unsafe extern "C" fn wsa884x_event_notify(mut nb: *mut notifier_block, mut val: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut event: u16 = ((((val) & ((((65535 as i32)) as u64)))) as u16);
    let mut wsa884x: *mut wsa884x_priv = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wsa884x_priv) };
    if (!(!(wsa884x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((((event) as i32)) as i128) {
        4 => '__kf_sw_1: {
            wsa884x_swr_down(wsa884x);
            usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
            wsa884x_swr_up(wsa884x);
            usleep_range((((20000 as i32)) as u64), (((20010 as i32)) as u64));
            wsa884x_swr_reset(wsa884x);
            { {
}
_dev_err((((*(wsa884x)).dev) as *const device), ((b"%s: BOLERO_SLV_EVT_SSR_UP Called\0".as_ptr()) as *const u8), ((b"wsa884x_event_notify\0".as_ptr()) as *const u8));
 };
            swr_init_port_params((*(wsa884x)).swr_slave, (((6 as i32)) as u32), (((&raw mut (*(wsa884x)).swr_wsa_port_params)) as *mut swr_dev_frame_config));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits((*(wsa884x)).component, (((13451 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                snd_soc_component_update_bits((*(wsa884x)).component, (((13360 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                set_bit((((2 as i32)) as i64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *mut u64));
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

// source line 1888
unsafe extern "C" fn wsa884x_parse_port_params(mut dev: *mut device, mut prop: *mut u8) -> i32 {
    let mut dt_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut map_size: u32 = 0 as u32;
    let mut max_uc: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cnt: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut map: *mut [[swr_port_params; 6]; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[swr_port_params; 6]; 4]);
    let mut map_uc: *mut [swr_dev_frame_config; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [swr_dev_frame_config; 4]);
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_port_map: {
        '__lbl_err_pdata_fail: {
            ret = (0 as i32);
            cnt = (0 as u32);
            wsa884x = ((dev_get_drvdata(((dev) as *const device))) as *mut wsa884x_priv);
            map = (((&raw mut (*(wsa884x)).wsa_port_params)) as *mut [[swr_port_params; 6]; 4]);
            map_uc = (((&raw mut (*(wsa884x)).swr_wsa_port_params)) as *mut [swr_dev_frame_config; 4]);
            if (!(!(of_find_property((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), (((((&raw mut (map_size))) as *mut u32)) as *mut i32))).is_null())) {
                { {
}
_dev_err(((dev) as *const device), ((b"missing port mapping prop %s\n\0".as_ptr()) as *const u8), prop);
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_err_port_map;
            }
            max_uc = (({ let __a: u64 = ((map_size) as u64); let __b: u64 = (48 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
            if ((max_uc) != ((((4 as i32)) as u32))) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: port params not provided for all usecases\n\0".as_ptr()) as *const u8), ((b"wsa884x_parse_port_params\0".as_ptr()) as *const u8));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_err_port_map;
            }
            dt_array = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((map_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((map_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
            if (!(!(dt_array).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err_port_map;
            }
            ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), dt_array, (((((((12 as i32)) as u32)).wrapping_mul(max_uc))) as u64));
            if (ret) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Failed to read port mapping from prop %s\n\0".as_ptr()) as *const u8), ((b"wsa884x_parse_port_params\0".as_ptr()) as *const u8), prop);
 };
                break '__lbl_err_pdata_fail;
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (max_uc))) { break '__kf_loop_1; }
                    {
                        j = (0 as u32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((((6 as i32)) as u32)))) { break '__kf_loop_2; }
                            cnt = ((((((i).wrapping_mul((((6 as i32)) as u32)))).wrapping_add(j))).wrapping_mul((((2 as i32)) as u32)));
                            ((*(((((((map) as *mut [swr_port_params; 6])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset((j) as isize))).offset1 = (*(dt_array).wrapping_offset((cnt) as isize));
                            ((*(((((((map) as *mut [swr_port_params; 6])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset((j) as isize))).lane_ctrl = (*(dt_array).wrapping_offset((((cnt).wrapping_add((((1 as i32)) as u32)))) as isize));
                        }
                    }
                    ((*(((map_uc) as *mut swr_dev_frame_config)).wrapping_offset((i) as isize))).pp = ((((((((((map) as *mut [swr_port_params; 6])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset(((0 as i32)) as isize))) as *mut swr_port_params);
                }
            }
            kfree(((dt_array) as *const core::ffi::c_void));
            return (0 as i32);
        } // label: err_pdata_fail
        kfree(((dt_array) as *const core::ffi::c_void));
    } // label: err_port_map
    return ret;
    0 as i32
}

// source line 1947
unsafe extern "C" fn wsa884x_enable_supplies(mut dev: *mut device, mut r#priv: *mut wsa884x_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    msm_cdc_get_power_supplies(dev, (((&raw mut (*(r#priv)).regulator)) as *mut *mut cdc_regulator), (((&raw mut (*(r#priv)).num_supplies)) as *mut i32));
    if (((!(!((*(r#priv)).regulator).is_null()))) || ((((*(r#priv)).num_supplies) <= ((0 as i32))))) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: no power supplies defined\n\0".as_ptr()) as *const u8), ((b"wsa884x_enable_supplies\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = msm_cdc_init_supplies(dev, (((&raw mut (*(r#priv)).supplies)) as *mut *mut regulator_bulk_data), (*(r#priv)).regulator, (*(r#priv)).num_supplies);
    if (!(!((*(r#priv)).supplies).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: Cannot init wsa supplies\n\0".as_ptr()) as *const u8), ((b"wsa884x_enable_supplies\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = msm_cdc_enable_static_supplies(dev, (*(r#priv)).supplies, (*(r#priv)).regulator, (*(r#priv)).num_supplies);
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: wsa static supply enable failed!\n\0".as_ptr()) as *const u8), ((b"wsa884x_enable_supplies\0".as_ptr()) as *const u8));
 };
    }
    return ret;
}

// source line 1993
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
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((1 as i32)); i = __nv; __nv }; }
            if !(((((i) >= ((0 as i32)))) && (((i) <= (endReg))))) { break '__kf_loop_1; }
            if ((((pos).wrapping_add(((regdump_wr_len) as u64)))) >= (count)) {
                break '__kf_loop_1;
            }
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

// source line 2048
unsafe extern "C" fn wsa884x_proc_read(mut filep: *mut file, mut buf: *mut u8, mut size: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i64 = (0 as i64);
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    if (((((((((!((size) != 0))) || ((!(!(filep).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(buf).is_null()))))) || ((((*(ppos))) < ((0 as i64))))) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    wsa884x = ((pde_data(((file_inode(((filep) as *const file))) as *const inode))) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    ret = ((regdump_read((*(wsa884x)).regmap, (12288 as i32), (14591 as i32), buf, size, ppos)) as i64);
    return ret;
}

// source line 2068
unsafe extern "C" fn wsa884x_swr_probe(mut pdev: *mut swr_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut wsa884x: *mut wsa884x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa884x_priv);
    let mut devnum: u8 = 0 as u8;
    let mut pin_state_current: bool = false;
    let mut plat_data: *mut wsa_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa_ctrl_platform_data);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut noise_gate_mode: u32 = 0 as u32;
    let mut buffer: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut dev_index: i32 = 0 as i32;
    let mut wsa884x_sub_regmap_irq_chip: *mut regmap_irq_chip = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap_irq_chip);
    let mut wo0_val: u8 = 0 as u8;
    let mut sys_gain_size: i32 = 0 as i32;
    let mut sys_gain_length: i32 = 0 as i32;
    let mut wsa_dev_index: i32 = 0 as i32;
    let mut proc_entry_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wsa884x_proc_regdump_file: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        '__lbl_err_supply: {
            '__lbl_dev_err: {
                '__lbl_err_irq: {
                    '__lbl_err_mem: {
                        ret = (0 as i32);
                        devnum = (0 as u8);
                        pin_state_current = ((0 as i32)) != 0;
                        plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa_ctrl_platform_data);
                        dev_index = (0 as i32);
                        wsa884x_sub_regmap_irq_chip = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap_irq_chip);
                        wsa884x_proc_regdump_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
                        wsa884x = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (704u64), (3264 as u32))) as *mut wsa884x_priv);
                        if (!(!(wsa884x).is_null())) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        wsa884x_sub_regmap_irq_chip = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (168u64), (3264 as u32))) as *mut regmap_irq_chip);
                        if (!(!(wsa884x_sub_regmap_irq_chip).is_null())) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        memcpy(((wsa884x_sub_regmap_irq_chip) as *mut core::ffi::c_void), (((((&raw mut (wsa884x_regmap_irq_chip))) as *mut regmap_irq_chip)) as *const core::ffi::c_void), (168u64));
                        ret = wsa884x_enable_supplies((((&raw mut (*(pdev)).dev)) as *mut device), wsa884x);
                        if (ret) != 0 {
                            ret = ((517 as i32)).wrapping_neg();
                            break '__lbl_err;
                        }
                        (*(wsa884x)).wsa_rst_np = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,spkr-sd-n-node\0".as_ptr()) as *const u8), (0 as i32));
                        if (!(!((*(wsa884x)).wsa_rst_np).is_null())) {
                            {  };
                            break '__lbl_err_supply;
                        }
                        swr_set_dev_data(pdev, ((wsa884x) as *mut core::ffi::c_void));
                        (*(wsa884x)).swr_slave = pdev;
                        (*(wsa884x)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                        pin_state_current = (msm_cdc_pinctrl_get_state((*(wsa884x)).wsa_rst_np)) != 0;
                        wsa884x_gpio_ctrl(wsa884x, ((1 as i32)) != 0);
                        usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
                        ret = swr_get_logical_dev_num(pdev, (*(pdev)).addr, (((&raw mut (devnum))) as *mut u8));
                        if (ret) != 0 {
                            {  };
                            ret = ((517 as i32)).wrapping_neg();
                            break '__lbl_err_supply;
                        }
                        (*(pdev)).dev_num = devnum;
                        (*(wsa884x)).regmap = __devm_regmap_init_swr(pdev, (((((&raw mut (wsa884x_regmap_config))) as *mut regmap_config)) as *const regmap_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
                        if __kforge_is_err((((*(wsa884x)).regmap) as *const core::ffi::c_void)) {
                            ret = ((__kforge_ptr_err((((*(wsa884x)).regmap) as *const core::ffi::c_void))) as i32);
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: regmap_init failed %d\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8), ret);
 };
                            break '__lbl_dev_err;
                        }
                        devm_regmap_qti_debugfs_register((((&raw mut (*(pdev)).dev)) as *mut device), (*(wsa884x)).regmap);
                        proc_entry_name = devm_kasprintf((((&raw mut (*(pdev)).dev)) as *mut device), (3264 as u32), ((b"wsa884x_reginfo_%d\0".as_ptr()) as *const u8), ((devnum) as i32));
                        (*(wsa884x)).wsa884x_proc_entry = proc_mkdir(((proc_entry_name) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
                        if !((*(wsa884x)).wsa884x_proc_entry).is_null() {
                            wsa884x_proc_regdump_file = proc_create_data(((b"wsa884x_regdump\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(wsa884x)).wsa884x_proc_entry, (((&raw const (wsa884x_proc_ops))) as *const proc_ops), ((wsa884x) as *mut core::ffi::c_void));
                            if (!(!(wsa884x_proc_regdump_file).is_null())) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: error creating proc read interface\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                                proc_remove((*(wsa884x)).wsa884x_proc_entry);
                                (*(wsa884x)).wsa884x_proc_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
                            }
                        }
                        (*(wsa884x_sub_regmap_irq_chip)).irq_drv_data = ((wsa884x) as *mut core::ffi::c_void);
                        ((*(wsa884x)).irq_info).wcd_regmap_irq_chip = wsa884x_sub_regmap_irq_chip;
                        ((*(wsa884x)).irq_info).codec_name = ((b"WSA884X\0".as_ptr()) as *mut u8);
                        ((*(wsa884x)).irq_info).regmap = (*(wsa884x)).regmap;
                        ((*(wsa884x)).irq_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                        ret = wcd_irq_init((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (((&raw mut (*(wsa884x)).virq)) as *mut *mut irq_domain));
                        if (ret) != 0 {
                            { {
}
_dev_err((((*(wsa884x)).dev) as *const device), ((b"%s: IRQ init failed: %d\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8), ret);
 };
                            break '__lbl_dev_err;
                        }
                        (*((*(wsa884x)).swr_slave)).slave_irq = (*(wsa884x)).virq;
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (0 as i32), ((b"WSA SAF2WAR\0".as_ptr()) as *const u8), Some(wsa884x_saf2war_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (1 as i32), ((b"WSA WAR2SAF\0".as_ptr()) as *const u8), Some(wsa884x_war2saf_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (2 as i32), ((b"WSA OTP\0".as_ptr()) as *const u8), Some(wsa884x_otp_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (3 as i32), ((b"WSA OCP\0".as_ptr()) as *const u8), Some(wsa884x_ocp_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (4 as i32), ((b"WSA CLIP\0".as_ptr()) as *const u8), Some(wsa884x_clip_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (4 as i32));
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (5 as i32), ((b"WSA PDM WD\0".as_ptr()) as *const u8), Some(wsa884x_pdm_wd_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (6 as i32), ((b"WSA CLK WD\0".as_ptr()) as *const u8), Some(wsa884x_clk_wd_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (7 as i32), ((b"WSA EXT INT\0".as_ptr()) as *const u8), Some(wsa884x_ext_int_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        wcd_disable_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (7 as i32));
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (8 as i32), ((b"WSA UVLO\0".as_ptr()) as *const u8), Some(wsa884x_uvlo_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        wcd_request_irq((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (9 as i32), ((b"WSA PA ERR\0".as_ptr()) as *const u8), Some(wsa884x_pa_on_err_handle_irq), ((wsa884x) as *mut core::ffi::c_void));
                        (*(wsa884x)).driver = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (392u64), (3264 as u32))) as *mut snd_soc_component_driver);
                        if (!(!((*(wsa884x)).driver).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_irq;
                        }
                        memcpy((((*(wsa884x)).driver) as *mut core::ffi::c_void), (((((&raw const (soc_codec_dev_wsa884x_wsa))) as *const snd_soc_component_driver)) as *const core::ffi::c_void), (392u64));
                        (*(wsa884x)).dai_driver = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (208u64), (3264 as u32))) as *mut snd_soc_dai_driver);
                        if (!(!((*(wsa884x)).dai_driver).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_mem;
                        }
                        memcpy((((*(wsa884x)).dai_driver) as *mut core::ffi::c_void), (((((&raw mut (wsa_dai))) as *mut snd_soc_dai_driver)) as *const core::ffi::c_void), (208u64));
                        dev_index = (((((((*(pdev)).addr) & ((((15 as i32)) as u64)))) as u8)) as i32);
                        { let __old = dev_index; let __nv = __old.wrapping_add((1 as i32)); dev_index = __nv; __nv };
                        if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wsa884x_2\0".as_ptr()) as *const u8))) != 0 {
                            { let __old = dev_index; let __nv = __old.wrapping_add((2 as i32)); dev_index = __nv; __nv };
                        }
                        snprintf((((&raw mut (buffer))) as *mut u8), (40u64), ((b"wsa-codec.%d\0".as_ptr()) as *const u8), dev_index);
                        (*((*(wsa884x)).driver)).name = ((kstrndup((((((&raw mut (buffer))) as *mut u8)) as *const u8), strlen((((((&raw mut (buffer))) as *mut u8)) as *const u8)), (3264 as u32))) as *const u8);
                        snprintf((((&raw mut (buffer))) as *mut u8), (40u64), ((b"wsa_rx%d\0".as_ptr()) as *const u8), dev_index);
                        (*((*(wsa884x)).dai_driver)).name = ((kstrndup((((((&raw mut (buffer))) as *mut u8)) as *const u8), strlen((((((&raw mut (buffer))) as *mut u8)) as *const u8)), (3264 as u32))) as *const u8);
                        snprintf((((&raw mut (buffer))) as *mut u8), (40u64), ((b"WSA884X_AIF%d Playback\0".as_ptr()) as *const u8), dev_index);
                        ((*((*(wsa884x)).dai_driver)).playback).stream_name = ((kstrndup((((((&raw mut (buffer))) as *mut u8)) as *const u8), strlen((((((&raw mut (buffer))) as *mut u8)) as *const u8)), (3264 as u32))) as *const u8);
                        ret = snd_soc_register_component((((&raw mut (*(pdev)).dev)) as *mut device), (((*(wsa884x)).driver) as *const snd_soc_component_driver), (*(wsa884x)).dai_driver, (1 as i32));
                        component = snd_soc_component_lookup((((&raw mut (*(pdev)).dev)) as *mut device), (*((*(wsa884x)).driver)).name);
                        if (!(!(component).is_null())) {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_err_mem;
                        }
                        (*(wsa884x)).parent_np = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,bolero-handle\0".as_ptr()) as *const u8), (0 as i32));
                        if (!(!((*(wsa884x)).parent_np).is_null())) {
                            (*(wsa884x)).parent_np = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,lpass-cdc-handle\0".as_ptr()) as *const u8), (0 as i32));
                        }
                        if !((*(wsa884x)).parent_np).is_null() {
                            (*(wsa884x)).parent_dev = of_find_device_by_node((*(wsa884x)).parent_np);
                            if !((*(wsa884x)).parent_dev).is_null() {
                                plat_data = ((dev_get_platdata((((((&raw mut (*((*(wsa884x)).parent_dev)).dev)) as *mut device)) as *const device))) as *mut wsa_ctrl_platform_data);
                                if !(plat_data).is_null() {
                                    ((*(wsa884x)).parent_nblock).notifier_call = Some(wsa884x_event_notify);
                                    if ((*(plat_data)).register_notifier).is_some() {
                                        (((*(plat_data)).register_notifier).unwrap_unchecked())((*(plat_data)).handle, (((&raw mut (*(wsa884x)).parent_nblock)) as *mut notifier_block), ((1 as i32)) != 0);
                                    }
                                    (*(wsa884x)).register_notifier = (*(plat_data)).register_notifier;
                                    (*(wsa884x)).handle = (*(plat_data)).handle;
                                } else {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: plat data not found\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                                }
                            } else {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: parent dev not found\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                            }
                        } else {
                            { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: parent node not found\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                        }
                        (*(wsa884x)).dev_mode = (0 as i32);
                        (*(wsa884x)).dev_index = ((dev_index) as u8);
                        wsa_dev_index = { let __a: i32 = (((((*(wsa884x)).dev_index) as i32)).wrapping_sub((1 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
                        (*(wsa884x)).macro_np = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wsa-macro-handle\0".as_ptr()) as *const u8), (0 as i32));
                        if !((*(wsa884x)).macro_np).is_null() {
                            (*(wsa884x)).macro_dev = of_find_device_by_node((*(wsa884x)).macro_np);
                            if !((*(wsa884x)).macro_dev).is_null() {
                                ret = of_property_read_u32_index(((((*((*(wsa884x)).macro_dev)).dev).of_node) as *const device_node), ((b"qcom,wsa-rloads\0".as_ptr()) as *const u8), ((wsa_dev_index) as u32), (((&raw mut (*(wsa884x)).rload)) as *mut u32));
                                if (ret) != 0 {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Failed to read wsa rloads\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_err_mem;
                                }
                                ret = of_property_read_u32_index(((((*((*(wsa884x)).macro_dev)).dev).of_node) as *const device_node), ((b"qcom,wsa-bat-cfgs\0".as_ptr()) as *const u8), ((wsa_dev_index) as u32), (((&raw mut (*(wsa884x)).bat_cfg)) as *mut u32));
                                if (ret) != 0 {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Failed to read wsa bat cfgs\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_err_mem;
                                }
                                ret = of_property_read_u32(((((*((*(wsa884x)).macro_dev)).dev).of_node) as *const device_node), ((b"qcom,noise-gate-mode\0".as_ptr()) as *const u8), (((&raw mut (noise_gate_mode))) as *mut u32));
                                if (ret) != 0 {
                                    { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Failed to read wsa noise gate mode\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                                    (*(wsa884x)).noise_gate_mode = (0 as i32);
                                } else {
                                    if (((((0 as u32)) <= (noise_gate_mode))) && (((noise_gate_mode) <= ((((3 as i32)) as u32))))) {
                                        (*(wsa884x)).noise_gate_mode = ((noise_gate_mode) as i32);
                                    } else {
                                        (*(wsa884x)).noise_gate_mode = (0 as i32);
                                    }
                                }
                                if (!(!(of_find_property(((((*((*(wsa884x)).macro_dev)).dev).of_node) as *const device_node), ((b"qcom,wsa-system-gains\0".as_ptr()) as *const u8), (((&raw mut (sys_gain_size))) as *mut i32))).is_null())) {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: missing wsa-system-gains\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_err_mem;
                                }
                                sys_gain_length = (({ let __a: u64 = ((sys_gain_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                                ret = of_property_read_u32_array(((((*((*(wsa884x)).macro_dev)).dev).of_node) as *const device_node), ((b"qcom,wsa-system-gains\0".as_ptr()) as *const u8), (((&raw mut (*(wsa884x)).sys_gains)) as *mut u32), ((sys_gain_length) as u64));
                                if (ret) != 0 {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Failed to read wsa system gains\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_err_mem;
                                }
                                (*(wsa884x)).system_gain = (((*((((&raw mut (*(wsa884x)).sys_gains)) as *mut u32)).wrapping_offset(((((*(wsa884x)).dev_mode).wrapping_add(((wsa_dev_index).wrapping_mul((2 as i32)))))) as isize))) as u8);
                            } else {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: parent dev not found\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                                break '__lbl_err_mem;
                            }
                        } else {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: parent node not found\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8));
 };
                            break '__lbl_err_mem;
                        }
                        {  };
                        ret = ((wsa884x_validate_dt_configuration_params(component, (((*(wsa884x)).rload) as u8), (((*(wsa884x)).bat_cfg) as u8), (*(wsa884x)).system_gain)) as i32);
                        if (ret) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: invalid dt parameter: Bat_cfg: 0x%x rload: 0x%x, sys_gain: 0x%x\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_probe\0".as_ptr()) as *const u8), (*(wsa884x)).bat_cfg, (*(wsa884x)).rload, (((*(wsa884x)).system_gain) as i32));
 };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_err_mem;
                        }
                        if (((*(wsa884x)).variant) == ((12 as i32))) {
                            (*(wsa884x)).comp_enable = ((0 as i32)) != 0;
                        } else {
                            (*(wsa884x)).comp_enable = ((1 as i32)) != 0;
                        }
                        wsa884x_set_gain_parameters(component);
                        wsa884x_set_pbr_parameters(component);
                        wo0_val = (((((((192 as i32)) | ((((*(wsa884x)).pa_aux_gain) << (((2 as i32)) as u32))))) | ((((!(((*(wsa884x)).dev_mode) != 0))) as i32)))) as u8);
                        snd_soc_component_write(component, (((13572 as i32)) as u32), ((wo0_val) as u32));
                        snd_soc_component_write(component, (((13573 as i32)) as u32), (0 as u32));
                        if (((((*(wsa884x)).rload) == ((0 as u32)))) || ((((*(wsa884x)).rload) == ((((1 as i32)) as u32))))) {
                            snd_soc_component_update_bits(component, (((12364 as i32)) as u32), (((112 as i32)) as u32), (((112 as i32)) as u32));
                        }
                        if (((*(wsa884x)).dev_mode) == ((0 as i32))) {
                            snd_soc_component_update_bits(component, (((13488 as i32)) as u32), (((240 as i32)) as u32), (((240 as i32)) as u32));
                        } else {
                            snd_soc_component_update_bits(component, (((13488 as i32)) as u32), (((240 as i32)) as u32), (((48 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((13338 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((12362 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
                        }
                        if (((((*(wsa884x)).bat_cfg) != ((((1 as i32)) as u32)))) && ((((*(wsa884x)).bat_cfg) != ((((4 as i32)) as u32))))) {
                            snd_soc_component_update_bits(component, (((12352 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                        }
                        ret = wsa884x_parse_port_params((((&raw mut (*(pdev)).dev)) as *mut device), ((b"qcom,swr-wsa-port-params\0".as_ptr()) as *mut u8));
                        if (ret) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Failed to read port params\n\0".as_ptr()) as *const u8));
 };
                            break '__lbl_err;
                        }
                        swr_init_port_params((*(wsa884x)).swr_slave, (((6 as i32)) as u32), (((&raw mut (*(wsa884x)).swr_wsa_port_params)) as *mut swr_dev_frame_config));
                        {
                            __mutex_init((((&raw mut (*(wsa884x)).res_lock)) as *mut mutex), ((b"&wsa884x->res_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        if (!(!((*(wsa884x)).debugfs_dent).is_null())) {
                            (*(wsa884x)).debugfs_dent = debugfs_create_dir(dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
                            if (!(__kforge_is_err((((*(wsa884x)).debugfs_dent) as *const core::ffi::c_void)))) {
                                (*(wsa884x)).debugfs_peek = debugfs_create_file_full(((b"swrslave_peek\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(wsa884x)).debugfs_dent, ((pdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_read_ops))) as *const file_operations));
                                (*(wsa884x)).debugfs_poke = debugfs_create_file_full(((b"swrslave_poke\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(wsa884x)).debugfs_dent, ((pdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_write_ops))) as *const file_operations));
                                (*(wsa884x)).debugfs_reg_dump = debugfs_create_file_full(((b"swrslave_reg_dump\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(wsa884x)).debugfs_dent, ((pdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_dump_ops))) as *const file_operations));
                            }
                        }
                        return (0 as i32);
                    } // label: err_mem
                    snd_soc_unregister_component_by_driver((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
                    if !((*(wsa884x)).dai_driver).is_null() {
                        kfree((((*((*(wsa884x)).dai_driver)).name) as *const core::ffi::c_void));
                        kfree(((((*((*(wsa884x)).dai_driver)).playback).stream_name) as *const core::ffi::c_void));
                        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(wsa884x)).dai_driver) as *const core::ffi::c_void));
                        (*(wsa884x)).dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
                    }
                    if !((*(wsa884x)).driver).is_null() {
                        kfree((((*((*(wsa884x)).driver)).name) as *const core::ffi::c_void));
                        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(wsa884x)).driver) as *const core::ffi::c_void));
                        (*(wsa884x)).driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component_driver);
                    }
                } // label: err_irq
                wcd_irq_exit((((&raw mut (*(wsa884x)).irq_info)) as *mut wcd_irq_info), (*(wsa884x)).virq);
            } // label: dev_err
            if ((((pin_state_current) as i32)) == ((0 as i32))) {
                wsa884x_gpio_ctrl(wsa884x, ((0 as i32)) != 0);
            }
            swr_remove_device(pdev);
        } // label: err_supply
        msm_cdc_release_supplies((((&raw mut (*(pdev)).dev)) as *mut device), (*(wsa884x)).supplies, (*(wsa884x)).regulator, (*(wsa884x)).num_supplies);
    } // label: err
    swr_set_dev_data(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2480
unsafe extern "C" fn wsa884x_swr_remove(mut pdev: *mut swr_device) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: wsa884x is NULL\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_remove\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(wsa884x)).wsa884x_proc_entry).is_null() {
        proc_remove((*(wsa884x)).wsa884x_proc_entry);
    }
    if ((*(wsa884x)).register_notifier).is_some() {
        (((*(wsa884x)).register_notifier).unwrap_unchecked())((*(wsa884x)).handle, (((&raw mut (*(wsa884x)).parent_nblock)) as *mut notifier_block), ((0 as i32)) != 0);
    }
    debugfs_remove((*(wsa884x)).debugfs_dent);
    (*(wsa884x)).debugfs_dent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    mutex_destroy((((&raw mut (*(wsa884x)).res_lock)) as *mut mutex));
    snd_soc_unregister_component_by_driver((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
    if !((*(wsa884x)).dai_driver).is_null() {
        kfree((((*((*(wsa884x)).dai_driver)).name) as *const core::ffi::c_void));
        kfree(((((*((*(wsa884x)).dai_driver)).playback).stream_name) as *const core::ffi::c_void));
        kfree((((*(wsa884x)).dai_driver) as *const core::ffi::c_void));
    }
    if !((*(wsa884x)).driver).is_null() {
        kfree((((*((*(wsa884x)).driver)).name) as *const core::ffi::c_void));
        kfree((((*(wsa884x)).driver) as *const core::ffi::c_void));
    }
    msm_cdc_release_supplies((((&raw mut (*(pdev)).dev)) as *mut device), (*(wsa884x)).supplies, (*(wsa884x)).regulator, (*(wsa884x)).num_supplies);
    swr_set_dev_data(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 2519
unsafe extern "C" fn wsa884x_swr_suspend(mut dev: *mut device) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((swr_get_dev_data(((to_swr_device(dev)) as *const swr_device))) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa884x_swr_suspend\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: wsa884x private data is NULL\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_suspend\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    if ((((((*(wsa884x)).dapm_bias_off) as i32)) != 0) || (((!((*(wsa884x)).component).is_null()) && (((snd_soc_dapm_get_bias_level(snd_soc_component_to_dapm((*(wsa884x)).component))) == ((0 as u32))))))) {
        msm_cdc_set_supplies_lpm_mode(dev, (*(wsa884x)).supplies, (*(wsa884x)).regulator, (*(wsa884x)).num_supplies, ((1 as i32)) != 0);
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *mut u64));
    }
    return (0 as i32);
}

// source line 2541
unsafe extern "C" fn wsa884x_swr_resume(mut dev: *mut device) -> i32 {
    let mut wsa884x: *mut wsa884x_priv = ((swr_get_dev_data(((to_swr_device(dev)) as *const swr_device))) as *mut wsa884x_priv);
    if (!(!(wsa884x).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: wsa884x private data is NULL\n\0".as_ptr()) as *const u8), ((b"wsa884x_swr_resume\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_cdc_set_supplies_lpm_mode(dev, (*(wsa884x)).supplies, (*(wsa884x)).regulator, (*(wsa884x)).num_supplies, ((0 as i32)) != 0);
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(wsa884x)).status_mask)) as *mut u64)) as *mut u64));
    }
    {  };
    return (0 as i32);
}

// source line 2594
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn wsa884x_swr_init() -> i32 {
    return swr_driver_register((((&raw mut (wsa884x_swr_driver))) as *mut swr_driver));
}

// source line 2599
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn wsa884x_swr_exit() {
    swr_driver_unregister((((&raw mut (wsa884x_swr_driver))) as *mut swr_driver));
}

