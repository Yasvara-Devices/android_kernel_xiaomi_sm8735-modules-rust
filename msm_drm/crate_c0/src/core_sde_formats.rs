// ===========================================================================
// LAYER 1: Module Core Logic — sde_formats
// Source: qcom/opensource/display-drivers/msm/sde/sde_formats.c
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
    pub static sde_format_map: [sde_format; 48] = unsafe { { let mut __init: [sde_format; 48] = core::mem::zeroed();
__init[0].base.pixel_format = (875713089 as u32);
__init[0].fetch_planes = (0 as u32);
__init[0].alpha_enable = (((1 as i32)) as u8);
__init[0].element[0] = (((1 as i32)) as u8);
__init[0].element[1] = (0 as u8);
__init[0].element[2] = (((2 as i32)) as u8);
__init[0].element[3] = (((3 as i32)) as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (((3 as i32)) as u8);
__init[0].chroma_sample = (0 as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((4 as i32)) as u8);
__init[0].bpp = (((4 as i32)) as u8);
__init[0].fetch_mode = (0 as u32);
__init[0].flag[0] = (0 as u64);
__init[0].num_planes = (((1 as i32)) as u8);
__init[0].tile_height = (((1 as i32)) as u16);
__init[1].base.pixel_format = (875708993 as u32);
__init[1].fetch_planes = (0 as u32);
__init[1].alpha_enable = (((1 as i32)) as u8);
__init[1].element[0] = (((2 as i32)) as u8);
__init[1].element[1] = (0 as u8);
__init[1].element[2] = (((1 as i32)) as u8);
__init[1].element[3] = (((3 as i32)) as u8);
__init[1].bits[0] = (((3 as i32)) as u8);
__init[1].bits[1] = (((3 as i32)) as u8);
__init[1].bits[2] = (((3 as i32)) as u8);
__init[1].bits[3] = (((3 as i32)) as u8);
__init[1].chroma_sample = (0 as u32);
__init[1].unpack_align_msb = (0 as u8);
__init[1].unpack_tight = (((1 as i32)) as u8);
__init[1].unpack_count = (((4 as i32)) as u8);
__init[1].bpp = (((4 as i32)) as u8);
__init[1].fetch_mode = (0 as u32);
__init[1].flag[0] = (0 as u64);
__init[1].num_planes = (((1 as i32)) as u8);
__init[1].tile_height = (((1 as i32)) as u16);
__init[2].base.pixel_format = (875709016 as u32);
__init[2].fetch_planes = (0 as u32);
__init[2].alpha_enable = (((1 as i32)) as u8);
__init[2].element[0] = (((2 as i32)) as u8);
__init[2].element[1] = (0 as u8);
__init[2].element[2] = (((1 as i32)) as u8);
__init[2].element[3] = (((3 as i32)) as u8);
__init[2].bits[0] = (((3 as i32)) as u8);
__init[2].bits[1] = (((3 as i32)) as u8);
__init[2].bits[2] = (((3 as i32)) as u8);
__init[2].bits[3] = (((3 as i32)) as u8);
__init[2].chroma_sample = (0 as u32);
__init[2].unpack_align_msb = (0 as u8);
__init[2].unpack_tight = (((1 as i32)) as u8);
__init[2].unpack_count = (((4 as i32)) as u8);
__init[2].bpp = (((4 as i32)) as u8);
__init[2].fetch_mode = (0 as u32);
__init[2].flag[0] = (0 as u64);
__init[2].num_planes = (((1 as i32)) as u8);
__init[2].tile_height = (((1 as i32)) as u16);
__init[3].base.pixel_format = (875708754 as u32);
__init[3].fetch_planes = (0 as u32);
__init[3].alpha_enable = (((1 as i32)) as u8);
__init[3].element[0] = (((3 as i32)) as u8);
__init[3].element[1] = (((1 as i32)) as u8);
__init[3].element[2] = (0 as u8);
__init[3].element[3] = (((2 as i32)) as u8);
__init[3].bits[0] = (((3 as i32)) as u8);
__init[3].bits[1] = (((3 as i32)) as u8);
__init[3].bits[2] = (((3 as i32)) as u8);
__init[3].bits[3] = (((3 as i32)) as u8);
__init[3].chroma_sample = (0 as u32);
__init[3].unpack_align_msb = (0 as u8);
__init[3].unpack_tight = (((1 as i32)) as u8);
__init[3].unpack_count = (((4 as i32)) as u8);
__init[3].bpp = (((4 as i32)) as u8);
__init[3].fetch_mode = (0 as u32);
__init[3].flag[0] = (0 as u64);
__init[3].num_planes = (((1 as i32)) as u8);
__init[3].tile_height = (((1 as i32)) as u16);
__init[4].base.pixel_format = (875708738 as u32);
__init[4].fetch_planes = (0 as u32);
__init[4].alpha_enable = (((1 as i32)) as u8);
__init[4].element[0] = (((3 as i32)) as u8);
__init[4].element[1] = (((2 as i32)) as u8);
__init[4].element[2] = (0 as u8);
__init[4].element[3] = (((1 as i32)) as u8);
__init[4].bits[0] = (((3 as i32)) as u8);
__init[4].bits[1] = (((3 as i32)) as u8);
__init[4].bits[2] = (((3 as i32)) as u8);
__init[4].bits[3] = (((3 as i32)) as u8);
__init[4].chroma_sample = (0 as u32);
__init[4].unpack_align_msb = (0 as u8);
__init[4].unpack_tight = (((1 as i32)) as u8);
__init[4].unpack_count = (((4 as i32)) as u8);
__init[4].bpp = (((4 as i32)) as u8);
__init[4].fetch_mode = (0 as u32);
__init[4].flag[0] = (0 as u64);
__init[4].num_planes = (((1 as i32)) as u8);
__init[4].tile_height = (((1 as i32)) as u16);
__init[5].base.pixel_format = (875714626 as u32);
__init[5].fetch_planes = (0 as u32);
__init[5].alpha_enable = (0 as u8);
__init[5].element[0] = (((3 as i32)) as u8);
__init[5].element[1] = (((2 as i32)) as u8);
__init[5].element[2] = (0 as u8);
__init[5].element[3] = (((1 as i32)) as u8);
__init[5].bits[0] = (((3 as i32)) as u8);
__init[5].bits[1] = (((3 as i32)) as u8);
__init[5].bits[2] = (((3 as i32)) as u8);
__init[5].bits[3] = (((3 as i32)) as u8);
__init[5].chroma_sample = (0 as u32);
__init[5].unpack_align_msb = (0 as u8);
__init[5].unpack_tight = (((1 as i32)) as u8);
__init[5].unpack_count = (((4 as i32)) as u8);
__init[5].bpp = (((4 as i32)) as u8);
__init[5].fetch_mode = (0 as u32);
__init[5].flag[0] = (0 as u64);
__init[5].num_planes = (((1 as i32)) as u8);
__init[5].tile_height = (((1 as i32)) as u16);
__init[6].base.pixel_format = (875713112 as u32);
__init[6].fetch_planes = (0 as u32);
__init[6].alpha_enable = (0 as u8);
__init[6].element[0] = (((1 as i32)) as u8);
__init[6].element[1] = (0 as u8);
__init[6].element[2] = (((2 as i32)) as u8);
__init[6].element[3] = (((3 as i32)) as u8);
__init[6].bits[0] = (((3 as i32)) as u8);
__init[6].bits[1] = (((3 as i32)) as u8);
__init[6].bits[2] = (((3 as i32)) as u8);
__init[6].bits[3] = (((3 as i32)) as u8);
__init[6].chroma_sample = (0 as u32);
__init[6].unpack_align_msb = (0 as u8);
__init[6].unpack_tight = (((1 as i32)) as u8);
__init[6].unpack_count = (((4 as i32)) as u8);
__init[6].bpp = (((4 as i32)) as u8);
__init[6].fetch_mode = (0 as u32);
__init[6].flag[0] = (0 as u64);
__init[6].num_planes = (((1 as i32)) as u8);
__init[6].tile_height = (((1 as i32)) as u16);
__init[7].base.pixel_format = (875714642 as u32);
__init[7].fetch_planes = (0 as u32);
__init[7].alpha_enable = (0 as u8);
__init[7].element[0] = (((3 as i32)) as u8);
__init[7].element[1] = (((1 as i32)) as u8);
__init[7].element[2] = (0 as u8);
__init[7].element[3] = (((2 as i32)) as u8);
__init[7].bits[0] = (((3 as i32)) as u8);
__init[7].bits[1] = (((3 as i32)) as u8);
__init[7].bits[2] = (((3 as i32)) as u8);
__init[7].bits[3] = (((3 as i32)) as u8);
__init[7].chroma_sample = (0 as u32);
__init[7].unpack_align_msb = (0 as u8);
__init[7].unpack_tight = (((1 as i32)) as u8);
__init[7].unpack_count = (((4 as i32)) as u8);
__init[7].bpp = (((4 as i32)) as u8);
__init[7].fetch_mode = (0 as u32);
__init[7].flag[0] = (0 as u64);
__init[7].num_planes = (((1 as i32)) as u8);
__init[7].tile_height = (((1 as i32)) as u16);
__init[8].base.pixel_format = (875710290 as u32);
__init[8].fetch_planes = (0 as u32);
__init[8].alpha_enable = (0 as u8);
__init[8].element[0] = (((1 as i32)) as u8);
__init[8].element[1] = (0 as u8);
__init[8].element[2] = (((2 as i32)) as u8);
__init[8].element[3] = (0 as u8);
__init[8].bits[0] = (((3 as i32)) as u8);
__init[8].bits[1] = (((3 as i32)) as u8);
__init[8].bits[2] = (((3 as i32)) as u8);
__init[8].bits[3] = (0 as u8);
__init[8].chroma_sample = (0 as u32);
__init[8].unpack_align_msb = (0 as u8);
__init[8].unpack_tight = (((1 as i32)) as u8);
__init[8].unpack_count = (((3 as i32)) as u8);
__init[8].bpp = (((3 as i32)) as u8);
__init[8].fetch_mode = (0 as u32);
__init[8].flag[0] = (0 as u64);
__init[8].num_planes = (((1 as i32)) as u8);
__init[8].tile_height = (((1 as i32)) as u16);
__init[9].base.pixel_format = (875710274 as u32);
__init[9].fetch_planes = (0 as u32);
__init[9].alpha_enable = (0 as u8);
__init[9].element[0] = (((2 as i32)) as u8);
__init[9].element[1] = (0 as u8);
__init[9].element[2] = (((1 as i32)) as u8);
__init[9].element[3] = (0 as u8);
__init[9].bits[0] = (((3 as i32)) as u8);
__init[9].bits[1] = (((3 as i32)) as u8);
__init[9].bits[2] = (((3 as i32)) as u8);
__init[9].bits[3] = (0 as u8);
__init[9].chroma_sample = (0 as u32);
__init[9].unpack_align_msb = (0 as u8);
__init[9].unpack_tight = (((1 as i32)) as u8);
__init[9].unpack_count = (((3 as i32)) as u8);
__init[9].bpp = (((3 as i32)) as u8);
__init[9].fetch_mode = (0 as u32);
__init[9].flag[0] = (0 as u64);
__init[9].num_planes = (((1 as i32)) as u8);
__init[9].tile_height = (((1 as i32)) as u16);
__init[10].base.pixel_format = (909199186 as u32);
__init[10].fetch_planes = (0 as u32);
__init[10].alpha_enable = (0 as u8);
__init[10].element[0] = (((2 as i32)) as u8);
__init[10].element[1] = (0 as u8);
__init[10].element[2] = (((1 as i32)) as u8);
__init[10].element[3] = (0 as u8);
__init[10].bits[0] = (((2 as i32)) as u8);
__init[10].bits[1] = (((1 as i32)) as u8);
__init[10].bits[2] = (((1 as i32)) as u8);
__init[10].bits[3] = (0 as u8);
__init[10].chroma_sample = (0 as u32);
__init[10].unpack_align_msb = (0 as u8);
__init[10].unpack_tight = (((1 as i32)) as u8);
__init[10].unpack_count = (((3 as i32)) as u8);
__init[10].bpp = (((2 as i32)) as u8);
__init[10].fetch_mode = (0 as u32);
__init[10].flag[0] = (0 as u64);
__init[10].num_planes = (((1 as i32)) as u8);
__init[10].tile_height = (((1 as i32)) as u16);
__init[11].base.pixel_format = (909199170 as u32);
__init[11].fetch_planes = (0 as u32);
__init[11].alpha_enable = (0 as u8);
__init[11].element[0] = (((1 as i32)) as u8);
__init[11].element[1] = (0 as u8);
__init[11].element[2] = (((2 as i32)) as u8);
__init[11].element[3] = (0 as u8);
__init[11].bits[0] = (((2 as i32)) as u8);
__init[11].bits[1] = (((1 as i32)) as u8);
__init[11].bits[2] = (((1 as i32)) as u8);
__init[11].bits[3] = (0 as u8);
__init[11].chroma_sample = (0 as u32);
__init[11].unpack_align_msb = (0 as u8);
__init[11].unpack_tight = (((1 as i32)) as u8);
__init[11].unpack_count = (((3 as i32)) as u8);
__init[11].bpp = (((2 as i32)) as u8);
__init[11].fetch_mode = (0 as u32);
__init[11].flag[0] = (0 as u64);
__init[11].num_planes = (((1 as i32)) as u8);
__init[11].tile_height = (((1 as i32)) as u16);
__init[12].base.pixel_format = (892424769 as u32);
__init[12].fetch_planes = (0 as u32);
__init[12].alpha_enable = (((1 as i32)) as u8);
__init[12].element[0] = (((3 as i32)) as u8);
__init[12].element[1] = (((2 as i32)) as u8);
__init[12].element[2] = (0 as u8);
__init[12].element[3] = (((1 as i32)) as u8);
__init[12].bits[0] = (((1 as i32)) as u8);
__init[12].bits[1] = (((1 as i32)) as u8);
__init[12].bits[2] = (((1 as i32)) as u8);
__init[12].bits[3] = (0 as u8);
__init[12].chroma_sample = (0 as u32);
__init[12].unpack_align_msb = (0 as u8);
__init[12].unpack_tight = (((1 as i32)) as u8);
__init[12].unpack_count = (((4 as i32)) as u8);
__init[12].bpp = (((2 as i32)) as u8);
__init[12].fetch_mode = (0 as u32);
__init[12].flag[0] = (0 as u64);
__init[12].num_planes = (((1 as i32)) as u8);
__init[12].tile_height = (((1 as i32)) as u16);
__init[13].base.pixel_format = (892420673 as u32);
__init[13].fetch_planes = (0 as u32);
__init[13].alpha_enable = (((1 as i32)) as u8);
__init[13].element[0] = (((3 as i32)) as u8);
__init[13].element[1] = (((1 as i32)) as u8);
__init[13].element[2] = (0 as u8);
__init[13].element[3] = (((2 as i32)) as u8);
__init[13].bits[0] = (((1 as i32)) as u8);
__init[13].bits[1] = (((1 as i32)) as u8);
__init[13].bits[2] = (((1 as i32)) as u8);
__init[13].bits[3] = (0 as u8);
__init[13].chroma_sample = (0 as u32);
__init[13].unpack_align_msb = (0 as u8);
__init[13].unpack_tight = (((1 as i32)) as u8);
__init[13].unpack_count = (((4 as i32)) as u8);
__init[13].bpp = (((2 as i32)) as u8);
__init[13].fetch_mode = (0 as u32);
__init[13].flag[0] = (0 as u64);
__init[13].num_planes = (((1 as i32)) as u8);
__init[13].tile_height = (((1 as i32)) as u16);
__init[14].base.pixel_format = (892420434 as u32);
__init[14].fetch_planes = (0 as u32);
__init[14].alpha_enable = (((1 as i32)) as u8);
__init[14].element[0] = (((2 as i32)) as u8);
__init[14].element[1] = (0 as u8);
__init[14].element[2] = (((1 as i32)) as u8);
__init[14].element[3] = (((3 as i32)) as u8);
__init[14].bits[0] = (((1 as i32)) as u8);
__init[14].bits[1] = (((1 as i32)) as u8);
__init[14].bits[2] = (((1 as i32)) as u8);
__init[14].bits[3] = (0 as u8);
__init[14].chroma_sample = (0 as u32);
__init[14].unpack_align_msb = (0 as u8);
__init[14].unpack_tight = (((1 as i32)) as u8);
__init[14].unpack_count = (((4 as i32)) as u8);
__init[14].bpp = (((2 as i32)) as u8);
__init[14].fetch_mode = (0 as u32);
__init[14].flag[0] = (0 as u64);
__init[14].num_planes = (((1 as i32)) as u8);
__init[14].tile_height = (((1 as i32)) as u16);
__init[15].base.pixel_format = (892420418 as u32);
__init[15].fetch_planes = (0 as u32);
__init[15].alpha_enable = (((1 as i32)) as u8);
__init[15].element[0] = (((1 as i32)) as u8);
__init[15].element[1] = (0 as u8);
__init[15].element[2] = (((2 as i32)) as u8);
__init[15].element[3] = (((3 as i32)) as u8);
__init[15].bits[0] = (((1 as i32)) as u8);
__init[15].bits[1] = (((1 as i32)) as u8);
__init[15].bits[2] = (((1 as i32)) as u8);
__init[15].bits[3] = (0 as u8);
__init[15].chroma_sample = (0 as u32);
__init[15].unpack_align_msb = (0 as u8);
__init[15].unpack_tight = (((1 as i32)) as u8);
__init[15].unpack_count = (((4 as i32)) as u8);
__init[15].bpp = (((2 as i32)) as u8);
__init[15].fetch_mode = (0 as u32);
__init[15].flag[0] = (0 as u64);
__init[15].num_planes = (((1 as i32)) as u8);
__init[15].tile_height = (((1 as i32)) as u16);
__init[16].base.pixel_format = (892424792 as u32);
__init[16].fetch_planes = (0 as u32);
__init[16].alpha_enable = (0 as u8);
__init[16].element[0] = (((3 as i32)) as u8);
__init[16].element[1] = (((2 as i32)) as u8);
__init[16].element[2] = (0 as u8);
__init[16].element[3] = (((1 as i32)) as u8);
__init[16].bits[0] = (((1 as i32)) as u8);
__init[16].bits[1] = (((1 as i32)) as u8);
__init[16].bits[2] = (((1 as i32)) as u8);
__init[16].bits[3] = (0 as u8);
__init[16].chroma_sample = (0 as u32);
__init[16].unpack_align_msb = (0 as u8);
__init[16].unpack_tight = (((1 as i32)) as u8);
__init[16].unpack_count = (((4 as i32)) as u8);
__init[16].bpp = (((2 as i32)) as u8);
__init[16].fetch_mode = (0 as u32);
__init[16].flag[0] = (0 as u64);
__init[16].num_planes = (((1 as i32)) as u8);
__init[16].tile_height = (((1 as i32)) as u16);
__init[17].base.pixel_format = (892420696 as u32);
__init[17].fetch_planes = (0 as u32);
__init[17].alpha_enable = (0 as u8);
__init[17].element[0] = (((3 as i32)) as u8);
__init[17].element[1] = (((1 as i32)) as u8);
__init[17].element[2] = (0 as u8);
__init[17].element[3] = (((2 as i32)) as u8);
__init[17].bits[0] = (((1 as i32)) as u8);
__init[17].bits[1] = (((1 as i32)) as u8);
__init[17].bits[2] = (((1 as i32)) as u8);
__init[17].bits[3] = (0 as u8);
__init[17].chroma_sample = (0 as u32);
__init[17].unpack_align_msb = (0 as u8);
__init[17].unpack_tight = (((1 as i32)) as u8);
__init[17].unpack_count = (((4 as i32)) as u8);
__init[17].bpp = (((2 as i32)) as u8);
__init[17].fetch_mode = (0 as u32);
__init[17].flag[0] = (0 as u64);
__init[17].num_planes = (((1 as i32)) as u8);
__init[17].tile_height = (((1 as i32)) as u16);
__init[18].base.pixel_format = (892426322 as u32);
__init[18].fetch_planes = (0 as u32);
__init[18].alpha_enable = (0 as u8);
__init[18].element[0] = (((2 as i32)) as u8);
__init[18].element[1] = (0 as u8);
__init[18].element[2] = (((1 as i32)) as u8);
__init[18].element[3] = (((3 as i32)) as u8);
__init[18].bits[0] = (((1 as i32)) as u8);
__init[18].bits[1] = (((1 as i32)) as u8);
__init[18].bits[2] = (((1 as i32)) as u8);
__init[18].bits[3] = (0 as u8);
__init[18].chroma_sample = (0 as u32);
__init[18].unpack_align_msb = (0 as u8);
__init[18].unpack_tight = (((1 as i32)) as u8);
__init[18].unpack_count = (((4 as i32)) as u8);
__init[18].bpp = (((2 as i32)) as u8);
__init[18].fetch_mode = (0 as u32);
__init[18].flag[0] = (0 as u64);
__init[18].num_planes = (((1 as i32)) as u8);
__init[18].tile_height = (((1 as i32)) as u16);
__init[19].base.pixel_format = (892426306 as u32);
__init[19].fetch_planes = (0 as u32);
__init[19].alpha_enable = (0 as u8);
__init[19].element[0] = (((1 as i32)) as u8);
__init[19].element[1] = (0 as u8);
__init[19].element[2] = (((2 as i32)) as u8);
__init[19].element[3] = (((3 as i32)) as u8);
__init[19].bits[0] = (((1 as i32)) as u8);
__init[19].bits[1] = (((1 as i32)) as u8);
__init[19].bits[2] = (((1 as i32)) as u8);
__init[19].bits[3] = (0 as u8);
__init[19].chroma_sample = (0 as u32);
__init[19].unpack_align_msb = (0 as u8);
__init[19].unpack_tight = (((1 as i32)) as u8);
__init[19].unpack_count = (((4 as i32)) as u8);
__init[19].bpp = (((2 as i32)) as u8);
__init[19].fetch_mode = (0 as u32);
__init[19].flag[0] = (0 as u64);
__init[19].num_planes = (((1 as i32)) as u8);
__init[19].tile_height = (((1 as i32)) as u16);
__init[20].base.pixel_format = (842093121 as u32);
__init[20].fetch_planes = (0 as u32);
__init[20].alpha_enable = (((1 as i32)) as u8);
__init[20].element[0] = (((3 as i32)) as u8);
__init[20].element[1] = (((2 as i32)) as u8);
__init[20].element[2] = (0 as u8);
__init[20].element[3] = (((1 as i32)) as u8);
__init[20].bits[0] = (0 as u8);
__init[20].bits[1] = (0 as u8);
__init[20].bits[2] = (0 as u8);
__init[20].bits[3] = (((1 as i32)) as u8);
__init[20].chroma_sample = (0 as u32);
__init[20].unpack_align_msb = (0 as u8);
__init[20].unpack_tight = (((1 as i32)) as u8);
__init[20].unpack_count = (((4 as i32)) as u8);
__init[20].bpp = (((2 as i32)) as u8);
__init[20].fetch_mode = (0 as u32);
__init[20].flag[0] = (0 as u64);
__init[20].num_planes = (((1 as i32)) as u8);
__init[20].tile_height = (((1 as i32)) as u16);
__init[21].base.pixel_format = (842089025 as u32);
__init[21].fetch_planes = (0 as u32);
__init[21].alpha_enable = (((1 as i32)) as u8);
__init[21].element[0] = (((3 as i32)) as u8);
__init[21].element[1] = (((1 as i32)) as u8);
__init[21].element[2] = (0 as u8);
__init[21].element[3] = (((2 as i32)) as u8);
__init[21].bits[0] = (0 as u8);
__init[21].bits[1] = (0 as u8);
__init[21].bits[2] = (0 as u8);
__init[21].bits[3] = (((1 as i32)) as u8);
__init[21].chroma_sample = (0 as u32);
__init[21].unpack_align_msb = (0 as u8);
__init[21].unpack_tight = (((1 as i32)) as u8);
__init[21].unpack_count = (((4 as i32)) as u8);
__init[21].bpp = (((2 as i32)) as u8);
__init[21].fetch_mode = (0 as u32);
__init[21].flag[0] = (0 as u64);
__init[21].num_planes = (((1 as i32)) as u8);
__init[21].tile_height = (((1 as i32)) as u16);
__init[22].base.pixel_format = (842088786 as u32);
__init[22].fetch_planes = (0 as u32);
__init[22].alpha_enable = (((1 as i32)) as u8);
__init[22].element[0] = (((2 as i32)) as u8);
__init[22].element[1] = (0 as u8);
__init[22].element[2] = (((1 as i32)) as u8);
__init[22].element[3] = (((3 as i32)) as u8);
__init[22].bits[0] = (0 as u8);
__init[22].bits[1] = (0 as u8);
__init[22].bits[2] = (0 as u8);
__init[22].bits[3] = (((1 as i32)) as u8);
__init[22].chroma_sample = (0 as u32);
__init[22].unpack_align_msb = (0 as u8);
__init[22].unpack_tight = (((1 as i32)) as u8);
__init[22].unpack_count = (((4 as i32)) as u8);
__init[22].bpp = (((2 as i32)) as u8);
__init[22].fetch_mode = (0 as u32);
__init[22].flag[0] = (0 as u64);
__init[22].num_planes = (((1 as i32)) as u8);
__init[22].tile_height = (((1 as i32)) as u16);
__init[23].base.pixel_format = (842088770 as u32);
__init[23].fetch_planes = (0 as u32);
__init[23].alpha_enable = (((1 as i32)) as u8);
__init[23].element[0] = (((1 as i32)) as u8);
__init[23].element[1] = (0 as u8);
__init[23].element[2] = (((2 as i32)) as u8);
__init[23].element[3] = (((3 as i32)) as u8);
__init[23].bits[0] = (0 as u8);
__init[23].bits[1] = (0 as u8);
__init[23].bits[2] = (0 as u8);
__init[23].bits[3] = (((1 as i32)) as u8);
__init[23].chroma_sample = (0 as u32);
__init[23].unpack_align_msb = (0 as u8);
__init[23].unpack_tight = (((1 as i32)) as u8);
__init[23].unpack_count = (((4 as i32)) as u8);
__init[23].bpp = (((2 as i32)) as u8);
__init[23].fetch_mode = (0 as u32);
__init[23].flag[0] = (0 as u64);
__init[23].num_planes = (((1 as i32)) as u8);
__init[23].tile_height = (((1 as i32)) as u16);
__init[24].base.pixel_format = (842093144 as u32);
__init[24].fetch_planes = (0 as u32);
__init[24].alpha_enable = (0 as u8);
__init[24].element[0] = (((3 as i32)) as u8);
__init[24].element[1] = (((2 as i32)) as u8);
__init[24].element[2] = (0 as u8);
__init[24].element[3] = (((1 as i32)) as u8);
__init[24].bits[0] = (0 as u8);
__init[24].bits[1] = (0 as u8);
__init[24].bits[2] = (0 as u8);
__init[24].bits[3] = (((1 as i32)) as u8);
__init[24].chroma_sample = (0 as u32);
__init[24].unpack_align_msb = (0 as u8);
__init[24].unpack_tight = (((1 as i32)) as u8);
__init[24].unpack_count = (((4 as i32)) as u8);
__init[24].bpp = (((2 as i32)) as u8);
__init[24].fetch_mode = (0 as u32);
__init[24].flag[0] = (0 as u64);
__init[24].num_planes = (((1 as i32)) as u8);
__init[24].tile_height = (((1 as i32)) as u16);
__init[25].base.pixel_format = (842089048 as u32);
__init[25].fetch_planes = (0 as u32);
__init[25].alpha_enable = (0 as u8);
__init[25].element[0] = (((3 as i32)) as u8);
__init[25].element[1] = (((1 as i32)) as u8);
__init[25].element[2] = (0 as u8);
__init[25].element[3] = (((2 as i32)) as u8);
__init[25].bits[0] = (0 as u8);
__init[25].bits[1] = (0 as u8);
__init[25].bits[2] = (0 as u8);
__init[25].bits[3] = (((1 as i32)) as u8);
__init[25].chroma_sample = (0 as u32);
__init[25].unpack_align_msb = (0 as u8);
__init[25].unpack_tight = (((1 as i32)) as u8);
__init[25].unpack_count = (((4 as i32)) as u8);
__init[25].bpp = (((2 as i32)) as u8);
__init[25].fetch_mode = (0 as u32);
__init[25].flag[0] = (0 as u64);
__init[25].num_planes = (((1 as i32)) as u8);
__init[25].tile_height = (((1 as i32)) as u16);
__init[26].base.pixel_format = (842094674 as u32);
__init[26].fetch_planes = (0 as u32);
__init[26].alpha_enable = (0 as u8);
__init[26].element[0] = (((2 as i32)) as u8);
__init[26].element[1] = (0 as u8);
__init[26].element[2] = (((1 as i32)) as u8);
__init[26].element[3] = (((3 as i32)) as u8);
__init[26].bits[0] = (0 as u8);
__init[26].bits[1] = (0 as u8);
__init[26].bits[2] = (0 as u8);
__init[26].bits[3] = (((1 as i32)) as u8);
__init[26].chroma_sample = (0 as u32);
__init[26].unpack_align_msb = (0 as u8);
__init[26].unpack_tight = (((1 as i32)) as u8);
__init[26].unpack_count = (((4 as i32)) as u8);
__init[26].bpp = (((2 as i32)) as u8);
__init[26].fetch_mode = (0 as u32);
__init[26].flag[0] = (0 as u64);
__init[26].num_planes = (((1 as i32)) as u8);
__init[26].tile_height = (((1 as i32)) as u16);
__init[27].base.pixel_format = (842094658 as u32);
__init[27].fetch_planes = (0 as u32);
__init[27].alpha_enable = (0 as u8);
__init[27].element[0] = (((1 as i32)) as u8);
__init[27].element[1] = (0 as u8);
__init[27].element[2] = (((2 as i32)) as u8);
__init[27].element[3] = (((3 as i32)) as u8);
__init[27].bits[0] = (0 as u8);
__init[27].bits[1] = (0 as u8);
__init[27].bits[2] = (0 as u8);
__init[27].bits[3] = (((1 as i32)) as u8);
__init[27].chroma_sample = (0 as u32);
__init[27].unpack_align_msb = (0 as u8);
__init[27].unpack_tight = (((1 as i32)) as u8);
__init[27].unpack_count = (((4 as i32)) as u8);
__init[27].bpp = (((2 as i32)) as u8);
__init[27].fetch_mode = (0 as u32);
__init[27].flag[0] = (0 as u64);
__init[27].num_planes = (((1 as i32)) as u8);
__init[27].tile_height = (((1 as i32)) as u16);
__init[28].base.pixel_format = (808665410 as u32);
__init[28].fetch_planes = (0 as u32);
__init[28].alpha_enable = (((1 as i32)) as u8);
__init[28].element[0] = (((3 as i32)) as u8);
__init[28].element[1] = (((2 as i32)) as u8);
__init[28].element[2] = (0 as u8);
__init[28].element[3] = (((1 as i32)) as u8);
__init[28].bits[0] = (((3 as i32)) as u8);
__init[28].bits[1] = (((3 as i32)) as u8);
__init[28].bits[2] = (((3 as i32)) as u8);
__init[28].bits[3] = (((3 as i32)) as u8);
__init[28].chroma_sample = (0 as u32);
__init[28].unpack_align_msb = (0 as u8);
__init[28].unpack_tight = (((1 as i32)) as u8);
__init[28].unpack_count = (((4 as i32)) as u8);
__init[28].bpp = (((4 as i32)) as u8);
__init[28].fetch_mode = (0 as u32);
__init[28].flag[0] = (2 as u64);
__init[28].num_planes = (((1 as i32)) as u8);
__init[28].tile_height = (((1 as i32)) as u16);
__init[29].base.pixel_format = (808665426 as u32);
__init[29].fetch_planes = (0 as u32);
__init[29].alpha_enable = (((1 as i32)) as u8);
__init[29].element[0] = (((3 as i32)) as u8);
__init[29].element[1] = (((1 as i32)) as u8);
__init[29].element[2] = (0 as u8);
__init[29].element[3] = (((2 as i32)) as u8);
__init[29].bits[0] = (((3 as i32)) as u8);
__init[29].bits[1] = (((3 as i32)) as u8);
__init[29].bits[2] = (((3 as i32)) as u8);
__init[29].bits[3] = (((3 as i32)) as u8);
__init[29].chroma_sample = (0 as u32);
__init[29].unpack_align_msb = (0 as u8);
__init[29].unpack_tight = (((1 as i32)) as u8);
__init[29].unpack_count = (((4 as i32)) as u8);
__init[29].bpp = (((4 as i32)) as u8);
__init[29].fetch_mode = (0 as u32);
__init[29].flag[0] = (2 as u64);
__init[29].num_planes = (((1 as i32)) as u8);
__init[29].tile_height = (((1 as i32)) as u16);
__init[30].base.pixel_format = (808665665 as u32);
__init[30].fetch_planes = (0 as u32);
__init[30].alpha_enable = (((1 as i32)) as u8);
__init[30].element[0] = (((2 as i32)) as u8);
__init[30].element[1] = (0 as u8);
__init[30].element[2] = (((1 as i32)) as u8);
__init[30].element[3] = (((3 as i32)) as u8);
__init[30].bits[0] = (((3 as i32)) as u8);
__init[30].bits[1] = (((3 as i32)) as u8);
__init[30].bits[2] = (((3 as i32)) as u8);
__init[30].bits[3] = (((3 as i32)) as u8);
__init[30].chroma_sample = (0 as u32);
__init[30].unpack_align_msb = (0 as u8);
__init[30].unpack_tight = (((1 as i32)) as u8);
__init[30].unpack_count = (((4 as i32)) as u8);
__init[30].bpp = (((4 as i32)) as u8);
__init[30].fetch_mode = (0 as u32);
__init[30].flag[0] = (2 as u64);
__init[30].num_planes = (((1 as i32)) as u8);
__init[30].tile_height = (((1 as i32)) as u16);
__init[31].base.pixel_format = (808669761 as u32);
__init[31].fetch_planes = (0 as u32);
__init[31].alpha_enable = (((1 as i32)) as u8);
__init[31].element[0] = (((1 as i32)) as u8);
__init[31].element[1] = (0 as u8);
__init[31].element[2] = (((2 as i32)) as u8);
__init[31].element[3] = (((3 as i32)) as u8);
__init[31].bits[0] = (((3 as i32)) as u8);
__init[31].bits[1] = (((3 as i32)) as u8);
__init[31].bits[2] = (((3 as i32)) as u8);
__init[31].bits[3] = (((3 as i32)) as u8);
__init[31].chroma_sample = (0 as u32);
__init[31].unpack_align_msb = (0 as u8);
__init[31].unpack_tight = (((1 as i32)) as u8);
__init[31].unpack_count = (((4 as i32)) as u8);
__init[31].bpp = (((4 as i32)) as u8);
__init[31].fetch_mode = (0 as u32);
__init[31].flag[0] = (2 as u64);
__init[31].num_planes = (((1 as i32)) as u8);
__init[31].tile_height = (((1 as i32)) as u16);
__init[32].base.pixel_format = (808669784 as u32);
__init[32].fetch_planes = (0 as u32);
__init[32].alpha_enable = (0 as u8);
__init[32].element[0] = (((1 as i32)) as u8);
__init[32].element[1] = (0 as u8);
__init[32].element[2] = (((2 as i32)) as u8);
__init[32].element[3] = (((3 as i32)) as u8);
__init[32].bits[0] = (((3 as i32)) as u8);
__init[32].bits[1] = (((3 as i32)) as u8);
__init[32].bits[2] = (((3 as i32)) as u8);
__init[32].bits[3] = (((3 as i32)) as u8);
__init[32].chroma_sample = (0 as u32);
__init[32].unpack_align_msb = (0 as u8);
__init[32].unpack_tight = (((1 as i32)) as u8);
__init[32].unpack_count = (((4 as i32)) as u8);
__init[32].bpp = (((4 as i32)) as u8);
__init[32].fetch_mode = (0 as u32);
__init[32].flag[0] = (2 as u64);
__init[32].num_planes = (((1 as i32)) as u8);
__init[32].tile_height = (((1 as i32)) as u16);
__init[33].base.pixel_format = (808671298 as u32);
__init[33].fetch_planes = (0 as u32);
__init[33].alpha_enable = (0 as u8);
__init[33].element[0] = (((3 as i32)) as u8);
__init[33].element[1] = (((2 as i32)) as u8);
__init[33].element[2] = (0 as u8);
__init[33].element[3] = (((1 as i32)) as u8);
__init[33].bits[0] = (((3 as i32)) as u8);
__init[33].bits[1] = (((3 as i32)) as u8);
__init[33].bits[2] = (((3 as i32)) as u8);
__init[33].bits[3] = (((3 as i32)) as u8);
__init[33].chroma_sample = (0 as u32);
__init[33].unpack_align_msb = (0 as u8);
__init[33].unpack_tight = (((1 as i32)) as u8);
__init[33].unpack_count = (((4 as i32)) as u8);
__init[33].bpp = (((4 as i32)) as u8);
__init[33].fetch_mode = (0 as u32);
__init[33].flag[0] = (2 as u64);
__init[33].num_planes = (((1 as i32)) as u8);
__init[33].tile_height = (((1 as i32)) as u16);
__init[34].base.pixel_format = (808665688 as u32);
__init[34].fetch_planes = (0 as u32);
__init[34].alpha_enable = (0 as u8);
__init[34].element[0] = (((2 as i32)) as u8);
__init[34].element[1] = (0 as u8);
__init[34].element[2] = (((1 as i32)) as u8);
__init[34].element[3] = (((3 as i32)) as u8);
__init[34].bits[0] = (((3 as i32)) as u8);
__init[34].bits[1] = (((3 as i32)) as u8);
__init[34].bits[2] = (((3 as i32)) as u8);
__init[34].bits[3] = (((3 as i32)) as u8);
__init[34].chroma_sample = (0 as u32);
__init[34].unpack_align_msb = (0 as u8);
__init[34].unpack_tight = (((1 as i32)) as u8);
__init[34].unpack_count = (((4 as i32)) as u8);
__init[34].bpp = (((4 as i32)) as u8);
__init[34].fetch_mode = (0 as u32);
__init[34].flag[0] = (2 as u64);
__init[34].num_planes = (((1 as i32)) as u8);
__init[34].tile_height = (((1 as i32)) as u16);
__init[35].base.pixel_format = (808671314 as u32);
__init[35].fetch_planes = (0 as u32);
__init[35].alpha_enable = (0 as u8);
__init[35].element[0] = (((3 as i32)) as u8);
__init[35].element[1] = (((1 as i32)) as u8);
__init[35].element[2] = (0 as u8);
__init[35].element[3] = (((2 as i32)) as u8);
__init[35].bits[0] = (((3 as i32)) as u8);
__init[35].bits[1] = (((3 as i32)) as u8);
__init[35].bits[2] = (((3 as i32)) as u8);
__init[35].bits[3] = (((3 as i32)) as u8);
__init[35].chroma_sample = (0 as u32);
__init[35].unpack_align_msb = (0 as u8);
__init[35].unpack_tight = (((1 as i32)) as u8);
__init[35].unpack_count = (((4 as i32)) as u8);
__init[35].bpp = (((4 as i32)) as u8);
__init[35].fetch_mode = (0 as u32);
__init[35].flag[0] = (2 as u64);
__init[35].num_planes = (((1 as i32)) as u8);
__init[35].tile_height = (((1 as i32)) as u16);
__init[36].base.pixel_format = (1211388481 as u32);
__init[36].fetch_planes = (0 as u32);
__init[36].alpha_enable = (((1 as i32)) as u8);
__init[36].element[0] = (((1 as i32)) as u8);
__init[36].element[1] = (0 as u8);
__init[36].element[2] = (((2 as i32)) as u8);
__init[36].element[3] = (((3 as i32)) as u8);
__init[36].bits[0] = (((3 as i32)) as u8);
__init[36].bits[1] = (((3 as i32)) as u8);
__init[36].bits[2] = (((3 as i32)) as u8);
__init[36].bits[3] = (((3 as i32)) as u8);
__init[36].chroma_sample = (0 as u32);
__init[36].unpack_align_msb = (0 as u8);
__init[36].unpack_tight = (((1 as i32)) as u8);
__init[36].unpack_count = (((4 as i32)) as u8);
__init[36].bpp = (((8 as i32)) as u8);
__init[36].fetch_mode = (0 as u32);
__init[36].flag[0] = (16 as u64);
__init[36].num_planes = (((1 as i32)) as u8);
__init[36].tile_height = (((1 as i32)) as u16);
__init[37].base.pixel_format = (1211384385 as u32);
__init[37].fetch_planes = (0 as u32);
__init[37].alpha_enable = (((1 as i32)) as u8);
__init[37].element[0] = (((2 as i32)) as u8);
__init[37].element[1] = (0 as u8);
__init[37].element[2] = (((1 as i32)) as u8);
__init[37].element[3] = (((3 as i32)) as u8);
__init[37].bits[0] = (((3 as i32)) as u8);
__init[37].bits[1] = (((3 as i32)) as u8);
__init[37].bits[2] = (((3 as i32)) as u8);
__init[37].bits[3] = (((3 as i32)) as u8);
__init[37].chroma_sample = (0 as u32);
__init[37].unpack_align_msb = (0 as u8);
__init[37].unpack_tight = (((1 as i32)) as u8);
__init[37].unpack_count = (((4 as i32)) as u8);
__init[37].bpp = (((8 as i32)) as u8);
__init[37].fetch_mode = (0 as u32);
__init[37].flag[0] = (16 as u64);
__init[37].num_planes = (((1 as i32)) as u8);
__init[37].tile_height = (((1 as i32)) as u16);
__init[38].base.pixel_format = (842094158 as u32);
__init[38].fetch_planes = (((2 as i32)) as u32);
__init[38].alpha_enable = (0 as u8);
__init[38].element[0] = (((1 as i32)) as u8);
__init[38].element[1] = (((2 as i32)) as u8);
__init[38].element[2] = (0 as u8);
__init[38].element[3] = (0 as u8);
__init[38].bits[0] = (((3 as i32)) as u8);
__init[38].bits[1] = (((3 as i32)) as u8);
__init[38].bits[2] = (((3 as i32)) as u8);
__init[38].bits[3] = (0 as u8);
__init[38].chroma_sample = (((3 as i32)) as u32);
__init[38].unpack_align_msb = (0 as u8);
__init[38].unpack_tight = (((1 as i32)) as u8);
__init[38].unpack_count = (((2 as i32)) as u8);
__init[38].bpp = (((2 as i32)) as u8);
__init[38].fetch_mode = (0 as u32);
__init[38].flag[0] = (1 as u64);
__init[38].num_planes = (((2 as i32)) as u8);
__init[38].tile_height = (((1 as i32)) as u16);
__init[39].base.pixel_format = (825382478 as u32);
__init[39].fetch_planes = (((2 as i32)) as u32);
__init[39].alpha_enable = (0 as u8);
__init[39].element[0] = (((2 as i32)) as u8);
__init[39].element[1] = (((1 as i32)) as u8);
__init[39].element[2] = (0 as u8);
__init[39].element[3] = (0 as u8);
__init[39].bits[0] = (((3 as i32)) as u8);
__init[39].bits[1] = (((3 as i32)) as u8);
__init[39].bits[2] = (((3 as i32)) as u8);
__init[39].bits[3] = (0 as u8);
__init[39].chroma_sample = (((3 as i32)) as u32);
__init[39].unpack_align_msb = (0 as u8);
__init[39].unpack_tight = (((1 as i32)) as u8);
__init[39].unpack_count = (((2 as i32)) as u8);
__init[39].bpp = (((2 as i32)) as u8);
__init[39].fetch_mode = (0 as u32);
__init[39].flag[0] = (1 as u64);
__init[39].num_planes = (((2 as i32)) as u8);
__init[39].tile_height = (((1 as i32)) as u16);
__init[40].base.pixel_format = (909203022 as u32);
__init[40].fetch_planes = (((2 as i32)) as u32);
__init[40].alpha_enable = (0 as u8);
__init[40].element[0] = (((1 as i32)) as u8);
__init[40].element[1] = (((2 as i32)) as u8);
__init[40].element[2] = (0 as u8);
__init[40].element[3] = (0 as u8);
__init[40].bits[0] = (((3 as i32)) as u8);
__init[40].bits[1] = (((3 as i32)) as u8);
__init[40].bits[2] = (((3 as i32)) as u8);
__init[40].bits[3] = (0 as u8);
__init[40].chroma_sample = (((1 as i32)) as u32);
__init[40].unpack_align_msb = (0 as u8);
__init[40].unpack_tight = (((1 as i32)) as u8);
__init[40].unpack_count = (((2 as i32)) as u8);
__init[40].bpp = (((2 as i32)) as u8);
__init[40].fetch_mode = (0 as u32);
__init[40].flag[0] = (1 as u64);
__init[40].num_planes = (((2 as i32)) as u8);
__init[40].tile_height = (((1 as i32)) as u16);
__init[41].base.pixel_format = (825644622 as u32);
__init[41].fetch_planes = (((2 as i32)) as u32);
__init[41].alpha_enable = (0 as u8);
__init[41].element[0] = (((2 as i32)) as u8);
__init[41].element[1] = (((1 as i32)) as u8);
__init[41].element[2] = (0 as u8);
__init[41].element[3] = (0 as u8);
__init[41].bits[0] = (((3 as i32)) as u8);
__init[41].bits[1] = (((3 as i32)) as u8);
__init[41].bits[2] = (((3 as i32)) as u8);
__init[41].bits[3] = (0 as u8);
__init[41].chroma_sample = (((1 as i32)) as u32);
__init[41].unpack_align_msb = (0 as u8);
__init[41].unpack_tight = (((1 as i32)) as u8);
__init[41].unpack_count = (((2 as i32)) as u8);
__init[41].bpp = (((2 as i32)) as u8);
__init[41].fetch_mode = (0 as u32);
__init[41].flag[0] = (1 as u64);
__init[41].num_planes = (((2 as i32)) as u8);
__init[41].tile_height = (((1 as i32)) as u16);
__init[42].base.pixel_format = (1498765654 as u32);
__init[42].fetch_planes = (0 as u32);
__init[42].alpha_enable = (0 as u8);
__init[42].element[0] = (((2 as i32)) as u8);
__init[42].element[1] = (0 as u8);
__init[42].element[2] = (((1 as i32)) as u8);
__init[42].element[3] = (0 as u8);
__init[42].bits[0] = (((3 as i32)) as u8);
__init[42].bits[1] = (((3 as i32)) as u8);
__init[42].bits[2] = (((3 as i32)) as u8);
__init[42].bits[3] = (0 as u8);
__init[42].chroma_sample = (((1 as i32)) as u32);
__init[42].unpack_align_msb = (0 as u8);
__init[42].unpack_tight = (((1 as i32)) as u8);
__init[42].unpack_count = (((4 as i32)) as u8);
__init[42].bpp = (((2 as i32)) as u8);
__init[42].fetch_mode = (0 as u32);
__init[42].flag[0] = (1 as u64);
__init[42].num_planes = (((2 as i32)) as u8);
__init[42].tile_height = (((1 as i32)) as u16);
__init[43].base.pixel_format = (1498831189 as u32);
__init[43].fetch_planes = (0 as u32);
__init[43].alpha_enable = (0 as u8);
__init[43].element[0] = (((1 as i32)) as u8);
__init[43].element[1] = (0 as u8);
__init[43].element[2] = (((2 as i32)) as u8);
__init[43].element[3] = (0 as u8);
__init[43].bits[0] = (((3 as i32)) as u8);
__init[43].bits[1] = (((3 as i32)) as u8);
__init[43].bits[2] = (((3 as i32)) as u8);
__init[43].bits[3] = (0 as u8);
__init[43].chroma_sample = (((1 as i32)) as u32);
__init[43].unpack_align_msb = (0 as u8);
__init[43].unpack_tight = (((1 as i32)) as u8);
__init[43].unpack_count = (((4 as i32)) as u8);
__init[43].bpp = (((2 as i32)) as u8);
__init[43].fetch_mode = (0 as u32);
__init[43].flag[0] = (1 as u64);
__init[43].num_planes = (((2 as i32)) as u8);
__init[43].tile_height = (((1 as i32)) as u16);
__init[44].base.pixel_format = (1448695129 as u32);
__init[44].fetch_planes = (0 as u32);
__init[44].alpha_enable = (0 as u8);
__init[44].element[0] = (0 as u8);
__init[44].element[1] = (((1 as i32)) as u8);
__init[44].element[2] = (0 as u8);
__init[44].element[3] = (((2 as i32)) as u8);
__init[44].bits[0] = (((3 as i32)) as u8);
__init[44].bits[1] = (((3 as i32)) as u8);
__init[44].bits[2] = (((3 as i32)) as u8);
__init[44].bits[3] = (0 as u8);
__init[44].chroma_sample = (((1 as i32)) as u32);
__init[44].unpack_align_msb = (0 as u8);
__init[44].unpack_tight = (((1 as i32)) as u8);
__init[44].unpack_count = (((4 as i32)) as u8);
__init[44].bpp = (((2 as i32)) as u8);
__init[44].fetch_mode = (0 as u32);
__init[44].flag[0] = (1 as u64);
__init[44].num_planes = (((2 as i32)) as u8);
__init[44].tile_height = (((1 as i32)) as u16);
__init[45].base.pixel_format = (1431918169 as u32);
__init[45].fetch_planes = (0 as u32);
__init[45].alpha_enable = (0 as u8);
__init[45].element[0] = (0 as u8);
__init[45].element[1] = (((2 as i32)) as u8);
__init[45].element[2] = (0 as u8);
__init[45].element[3] = (((1 as i32)) as u8);
__init[45].bits[0] = (((3 as i32)) as u8);
__init[45].bits[1] = (((3 as i32)) as u8);
__init[45].bits[2] = (((3 as i32)) as u8);
__init[45].bits[3] = (0 as u8);
__init[45].chroma_sample = (((1 as i32)) as u32);
__init[45].unpack_align_msb = (0 as u8);
__init[45].unpack_tight = (((1 as i32)) as u8);
__init[45].unpack_count = (((4 as i32)) as u8);
__init[45].bpp = (((2 as i32)) as u8);
__init[45].fetch_mode = (0 as u32);
__init[45].flag[0] = (1 as u64);
__init[45].num_planes = (((2 as i32)) as u8);
__init[45].tile_height = (((1 as i32)) as u16);
__init[46].base.pixel_format = (842093913 as u32);
__init[46].fetch_planes = (((1 as i32)) as u32);
__init[46].alpha_enable = (0 as u8);
__init[46].element[0] = (((2 as i32)) as u8);
__init[46].element[1] = (((1 as i32)) as u8);
__init[46].element[2] = (0 as u8);
__init[46].element[3] = (0 as u8);
__init[46].bits[0] = (((3 as i32)) as u8);
__init[46].bits[1] = (((3 as i32)) as u8);
__init[46].bits[2] = (((3 as i32)) as u8);
__init[46].bits[3] = (0 as u8);
__init[46].chroma_sample = (((3 as i32)) as u32);
__init[46].unpack_align_msb = (0 as u8);
__init[46].unpack_tight = (((1 as i32)) as u8);
__init[46].unpack_count = (((1 as i32)) as u8);
__init[46].bpp = (((1 as i32)) as u8);
__init[46].fetch_mode = (0 as u32);
__init[46].flag[0] = (1 as u64);
__init[46].num_planes = (((3 as i32)) as u8);
__init[46].tile_height = (((1 as i32)) as u16);
__init[47].base.pixel_format = (842094169 as u32);
__init[47].fetch_planes = (((1 as i32)) as u32);
__init[47].alpha_enable = (0 as u8);
__init[47].element[0] = (((1 as i32)) as u8);
__init[47].element[1] = (((2 as i32)) as u8);
__init[47].element[2] = (0 as u8);
__init[47].element[3] = (0 as u8);
__init[47].bits[0] = (((3 as i32)) as u8);
__init[47].bits[1] = (((3 as i32)) as u8);
__init[47].bits[2] = (((3 as i32)) as u8);
__init[47].bits[3] = (0 as u8);
__init[47].chroma_sample = (((3 as i32)) as u32);
__init[47].unpack_align_msb = (0 as u8);
__init[47].unpack_tight = (((1 as i32)) as u8);
__init[47].unpack_count = (((1 as i32)) as u8);
__init[47].bpp = (((1 as i32)) as u8);
__init[47].fetch_mode = (0 as u32);
__init[47].flag[0] = (1 as u64);
__init[47].num_planes = (((3 as i32)) as u8);
__init[47].tile_height = (((1 as i32)) as u16);
__init } };
    pub static sde_format_map_alpha_swap: [sde_format; 2] = unsafe { { let mut __init: [sde_format; 2] = core::mem::zeroed();
__init[0].base.pixel_format = (1211388481 as u32);
__init[0].fetch_planes = (0 as u32);
__init[0].alpha_enable = (((1 as i32)) as u8);
__init[0].element[0] = (((3 as i32)) as u8);
__init[0].element[1] = (((1 as i32)) as u8);
__init[0].element[2] = (0 as u8);
__init[0].element[3] = (((2 as i32)) as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (((3 as i32)) as u8);
__init[0].chroma_sample = (0 as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((4 as i32)) as u8);
__init[0].bpp = (((8 as i32)) as u8);
__init[0].fetch_mode = (0 as u32);
__init[0].flag[0] = (24 as u64);
__init[0].num_planes = (((1 as i32)) as u8);
__init[0].tile_height = (((1 as i32)) as u16);
__init[1].base.pixel_format = (1211384385 as u32);
__init[1].fetch_planes = (0 as u32);
__init[1].alpha_enable = (((1 as i32)) as u8);
__init[1].element[0] = (((3 as i32)) as u8);
__init[1].element[1] = (((2 as i32)) as u8);
__init[1].element[2] = (0 as u8);
__init[1].element[3] = (((1 as i32)) as u8);
__init[1].bits[0] = (((3 as i32)) as u8);
__init[1].bits[1] = (((3 as i32)) as u8);
__init[1].bits[2] = (((3 as i32)) as u8);
__init[1].bits[3] = (((3 as i32)) as u8);
__init[1].chroma_sample = (0 as u32);
__init[1].unpack_align_msb = (0 as u8);
__init[1].unpack_tight = (((1 as i32)) as u8);
__init[1].unpack_count = (((4 as i32)) as u8);
__init[1].bpp = (((8 as i32)) as u8);
__init[1].fetch_mode = (0 as u32);
__init[1].flag[0] = (24 as u64);
__init[1].num_planes = (((1 as i32)) as u8);
__init[1].tile_height = (((1 as i32)) as u16);
__init } };
    pub static sde_format_map_tile: [sde_format; 13] = unsafe { { let mut __init: [sde_format; 13] = core::mem::zeroed();
__init[0].base.pixel_format = (909199170 as u32);
__init[0].fetch_planes = (0 as u32);
__init[0].alpha_enable = (0 as u8);
__init[0].element[0] = (((2 as i32)) as u8);
__init[0].element[1] = (0 as u8);
__init[0].element[2] = (((1 as i32)) as u8);
__init[0].element[3] = (0 as u8);
__init[0].bits[0] = (((2 as i32)) as u8);
__init[0].bits[1] = (((1 as i32)) as u8);
__init[0].bits[2] = (((1 as i32)) as u8);
__init[0].bits[3] = (0 as u8);
__init[0].chroma_sample = (0 as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((3 as i32)) as u8);
__init[0].bpp = (((2 as i32)) as u8);
__init[0].fetch_mode = (((2 as i32)) as u32);
__init[0].flag[0] = (0 as u64);
__init[0].num_planes = (((1 as i32)) as u8);
__init[0].tile_height = (((4 as i32)) as u16);
__init[1].base.pixel_format = (875713089 as u32);
__init[1].fetch_planes = (0 as u32);
__init[1].alpha_enable = (((1 as i32)) as u8);
__init[1].element[0] = (((3 as i32)) as u8);
__init[1].element[1] = (((2 as i32)) as u8);
__init[1].element[2] = (0 as u8);
__init[1].element[3] = (((1 as i32)) as u8);
__init[1].bits[0] = (((3 as i32)) as u8);
__init[1].bits[1] = (((3 as i32)) as u8);
__init[1].bits[2] = (((3 as i32)) as u8);
__init[1].bits[3] = (((3 as i32)) as u8);
__init[1].chroma_sample = (0 as u32);
__init[1].unpack_align_msb = (0 as u8);
__init[1].unpack_tight = (((1 as i32)) as u8);
__init[1].unpack_count = (((4 as i32)) as u8);
__init[1].bpp = (((4 as i32)) as u8);
__init[1].fetch_mode = (((2 as i32)) as u32);
__init[1].flag[0] = (0 as u64);
__init[1].num_planes = (((1 as i32)) as u8);
__init[1].tile_height = (((4 as i32)) as u16);
__init[2].base.pixel_format = (875708993 as u32);
__init[2].fetch_planes = (0 as u32);
__init[2].alpha_enable = (((1 as i32)) as u8);
__init[2].element[0] = (((3 as i32)) as u8);
__init[2].element[1] = (((1 as i32)) as u8);
__init[2].element[2] = (0 as u8);
__init[2].element[3] = (((2 as i32)) as u8);
__init[2].bits[0] = (((3 as i32)) as u8);
__init[2].bits[1] = (((3 as i32)) as u8);
__init[2].bits[2] = (((3 as i32)) as u8);
__init[2].bits[3] = (((3 as i32)) as u8);
__init[2].chroma_sample = (0 as u32);
__init[2].unpack_align_msb = (0 as u8);
__init[2].unpack_tight = (((1 as i32)) as u8);
__init[2].unpack_count = (((4 as i32)) as u8);
__init[2].bpp = (((4 as i32)) as u8);
__init[2].fetch_mode = (((2 as i32)) as u32);
__init[2].flag[0] = (0 as u64);
__init[2].num_planes = (((1 as i32)) as u8);
__init[2].tile_height = (((4 as i32)) as u16);
__init[3].base.pixel_format = (875709016 as u32);
__init[3].fetch_planes = (0 as u32);
__init[3].alpha_enable = (0 as u8);
__init[3].element[0] = (((2 as i32)) as u8);
__init[3].element[1] = (0 as u8);
__init[3].element[2] = (((1 as i32)) as u8);
__init[3].element[3] = (((3 as i32)) as u8);
__init[3].bits[0] = (((3 as i32)) as u8);
__init[3].bits[1] = (((3 as i32)) as u8);
__init[3].bits[2] = (((3 as i32)) as u8);
__init[3].bits[3] = (((3 as i32)) as u8);
__init[3].chroma_sample = (0 as u32);
__init[3].unpack_align_msb = (0 as u8);
__init[3].unpack_tight = (((1 as i32)) as u8);
__init[3].unpack_count = (((4 as i32)) as u8);
__init[3].bpp = (((4 as i32)) as u8);
__init[3].fetch_mode = (((2 as i32)) as u32);
__init[3].flag[0] = (0 as u64);
__init[3].num_planes = (((1 as i32)) as u8);
__init[3].tile_height = (((4 as i32)) as u16);
__init[4].base.pixel_format = (875708754 as u32);
__init[4].fetch_planes = (0 as u32);
__init[4].alpha_enable = (((1 as i32)) as u8);
__init[4].element[0] = (((2 as i32)) as u8);
__init[4].element[1] = (0 as u8);
__init[4].element[2] = (((1 as i32)) as u8);
__init[4].element[3] = (((3 as i32)) as u8);
__init[4].bits[0] = (((3 as i32)) as u8);
__init[4].bits[1] = (((3 as i32)) as u8);
__init[4].bits[2] = (((3 as i32)) as u8);
__init[4].bits[3] = (((3 as i32)) as u8);
__init[4].chroma_sample = (0 as u32);
__init[4].unpack_align_msb = (0 as u8);
__init[4].unpack_tight = (((1 as i32)) as u8);
__init[4].unpack_count = (((4 as i32)) as u8);
__init[4].bpp = (((4 as i32)) as u8);
__init[4].fetch_mode = (((2 as i32)) as u32);
__init[4].flag[0] = (0 as u64);
__init[4].num_planes = (((1 as i32)) as u8);
__init[4].tile_height = (((4 as i32)) as u16);
__init[5].base.pixel_format = (875708738 as u32);
__init[5].fetch_planes = (0 as u32);
__init[5].alpha_enable = (((1 as i32)) as u8);
__init[5].element[0] = (((1 as i32)) as u8);
__init[5].element[1] = (0 as u8);
__init[5].element[2] = (((2 as i32)) as u8);
__init[5].element[3] = (((3 as i32)) as u8);
__init[5].bits[0] = (((3 as i32)) as u8);
__init[5].bits[1] = (((3 as i32)) as u8);
__init[5].bits[2] = (((3 as i32)) as u8);
__init[5].bits[3] = (((3 as i32)) as u8);
__init[5].chroma_sample = (0 as u32);
__init[5].unpack_align_msb = (0 as u8);
__init[5].unpack_tight = (((1 as i32)) as u8);
__init[5].unpack_count = (((4 as i32)) as u8);
__init[5].bpp = (((4 as i32)) as u8);
__init[5].fetch_mode = (((2 as i32)) as u32);
__init[5].flag[0] = (0 as u64);
__init[5].num_planes = (((1 as i32)) as u8);
__init[5].tile_height = (((4 as i32)) as u16);
__init[6].base.pixel_format = (875714626 as u32);
__init[6].fetch_planes = (0 as u32);
__init[6].alpha_enable = (0 as u8);
__init[6].element[0] = (((1 as i32)) as u8);
__init[6].element[1] = (0 as u8);
__init[6].element[2] = (((2 as i32)) as u8);
__init[6].element[3] = (((3 as i32)) as u8);
__init[6].bits[0] = (((3 as i32)) as u8);
__init[6].bits[1] = (((3 as i32)) as u8);
__init[6].bits[2] = (((3 as i32)) as u8);
__init[6].bits[3] = (((3 as i32)) as u8);
__init[6].chroma_sample = (0 as u32);
__init[6].unpack_align_msb = (0 as u8);
__init[6].unpack_tight = (((1 as i32)) as u8);
__init[6].unpack_count = (((4 as i32)) as u8);
__init[6].bpp = (((4 as i32)) as u8);
__init[6].fetch_mode = (((2 as i32)) as u32);
__init[6].flag[0] = (0 as u64);
__init[6].num_planes = (((1 as i32)) as u8);
__init[6].tile_height = (((4 as i32)) as u16);
__init[7].base.pixel_format = (875713112 as u32);
__init[7].fetch_planes = (0 as u32);
__init[7].alpha_enable = (0 as u8);
__init[7].element[0] = (((3 as i32)) as u8);
__init[7].element[1] = (((2 as i32)) as u8);
__init[7].element[2] = (0 as u8);
__init[7].element[3] = (((1 as i32)) as u8);
__init[7].bits[0] = (((3 as i32)) as u8);
__init[7].bits[1] = (((3 as i32)) as u8);
__init[7].bits[2] = (((3 as i32)) as u8);
__init[7].bits[3] = (((3 as i32)) as u8);
__init[7].chroma_sample = (0 as u32);
__init[7].unpack_align_msb = (0 as u8);
__init[7].unpack_tight = (((1 as i32)) as u8);
__init[7].unpack_count = (((4 as i32)) as u8);
__init[7].bpp = (((4 as i32)) as u8);
__init[7].fetch_mode = (((2 as i32)) as u32);
__init[7].flag[0] = (0 as u64);
__init[7].num_planes = (((1 as i32)) as u8);
__init[7].tile_height = (((4 as i32)) as u16);
__init[8].base.pixel_format = (875714642 as u32);
__init[8].fetch_planes = (0 as u32);
__init[8].alpha_enable = (0 as u8);
__init[8].element[0] = (((2 as i32)) as u8);
__init[8].element[1] = (0 as u8);
__init[8].element[2] = (((1 as i32)) as u8);
__init[8].element[3] = (((3 as i32)) as u8);
__init[8].bits[0] = (((3 as i32)) as u8);
__init[8].bits[1] = (((3 as i32)) as u8);
__init[8].bits[2] = (((3 as i32)) as u8);
__init[8].bits[3] = (((3 as i32)) as u8);
__init[8].chroma_sample = (0 as u32);
__init[8].unpack_align_msb = (0 as u8);
__init[8].unpack_tight = (((1 as i32)) as u8);
__init[8].unpack_count = (((4 as i32)) as u8);
__init[8].bpp = (((4 as i32)) as u8);
__init[8].fetch_mode = (((2 as i32)) as u32);
__init[8].flag[0] = (0 as u64);
__init[8].num_planes = (((1 as i32)) as u8);
__init[8].tile_height = (((4 as i32)) as u16);
__init[9].base.pixel_format = (808665665 as u32);
__init[9].fetch_planes = (0 as u32);
__init[9].alpha_enable = (((1 as i32)) as u8);
__init[9].element[0] = (((2 as i32)) as u8);
__init[9].element[1] = (0 as u8);
__init[9].element[2] = (((1 as i32)) as u8);
__init[9].element[3] = (((3 as i32)) as u8);
__init[9].bits[0] = (((3 as i32)) as u8);
__init[9].bits[1] = (((3 as i32)) as u8);
__init[9].bits[2] = (((3 as i32)) as u8);
__init[9].bits[3] = (((3 as i32)) as u8);
__init[9].chroma_sample = (0 as u32);
__init[9].unpack_align_msb = (0 as u8);
__init[9].unpack_tight = (((1 as i32)) as u8);
__init[9].unpack_count = (((4 as i32)) as u8);
__init[9].bpp = (((4 as i32)) as u8);
__init[9].fetch_mode = (((2 as i32)) as u32);
__init[9].flag[0] = (2 as u64);
__init[9].num_planes = (((1 as i32)) as u8);
__init[9].tile_height = (((4 as i32)) as u16);
__init[10].base.pixel_format = (808665688 as u32);
__init[10].fetch_planes = (0 as u32);
__init[10].alpha_enable = (((1 as i32)) as u8);
__init[10].element[0] = (((2 as i32)) as u8);
__init[10].element[1] = (0 as u8);
__init[10].element[2] = (((1 as i32)) as u8);
__init[10].element[3] = (((3 as i32)) as u8);
__init[10].bits[0] = (((3 as i32)) as u8);
__init[10].bits[1] = (((3 as i32)) as u8);
__init[10].bits[2] = (((3 as i32)) as u8);
__init[10].bits[3] = (((3 as i32)) as u8);
__init[10].chroma_sample = (0 as u32);
__init[10].unpack_align_msb = (0 as u8);
__init[10].unpack_tight = (((1 as i32)) as u8);
__init[10].unpack_count = (((4 as i32)) as u8);
__init[10].bpp = (((4 as i32)) as u8);
__init[10].fetch_mode = (((2 as i32)) as u32);
__init[10].flag[0] = (2 as u64);
__init[10].num_planes = (((1 as i32)) as u8);
__init[10].tile_height = (((4 as i32)) as u16);
__init[11].base.pixel_format = (842094158 as u32);
__init[11].fetch_planes = (((2 as i32)) as u32);
__init[11].alpha_enable = (0 as u8);
__init[11].element[0] = (((1 as i32)) as u8);
__init[11].element[1] = (((2 as i32)) as u8);
__init[11].element[2] = (0 as u8);
__init[11].element[3] = (0 as u8);
__init[11].bits[0] = (((3 as i32)) as u8);
__init[11].bits[1] = (((3 as i32)) as u8);
__init[11].bits[2] = (((3 as i32)) as u8);
__init[11].bits[3] = (0 as u8);
__init[11].chroma_sample = (((3 as i32)) as u32);
__init[11].unpack_align_msb = (0 as u8);
__init[11].unpack_tight = (((1 as i32)) as u8);
__init[11].unpack_count = (((2 as i32)) as u8);
__init[11].bpp = (((2 as i32)) as u8);
__init[11].fetch_mode = (((2 as i32)) as u32);
__init[11].flag[0] = (1 as u64);
__init[11].num_planes = (((2 as i32)) as u8);
__init[11].tile_height = (((8 as i32)) as u16);
__init[12].base.pixel_format = (825382478 as u32);
__init[12].fetch_planes = (((2 as i32)) as u32);
__init[12].alpha_enable = (0 as u8);
__init[12].element[0] = (((2 as i32)) as u8);
__init[12].element[1] = (((1 as i32)) as u8);
__init[12].element[2] = (0 as u8);
__init[12].element[3] = (0 as u8);
__init[12].bits[0] = (((3 as i32)) as u8);
__init[12].bits[1] = (((3 as i32)) as u8);
__init[12].bits[2] = (((3 as i32)) as u8);
__init[12].bits[3] = (0 as u8);
__init[12].chroma_sample = (((3 as i32)) as u32);
__init[12].unpack_align_msb = (0 as u8);
__init[12].unpack_tight = (((1 as i32)) as u8);
__init[12].unpack_count = (((2 as i32)) as u8);
__init[12].bpp = (((2 as i32)) as u8);
__init[12].fetch_mode = (((2 as i32)) as u32);
__init[12].flag[0] = (1 as u64);
__init[12].num_planes = (((2 as i32)) as u8);
__init[12].tile_height = (((8 as i32)) as u16);
__init } };
    pub static sde_format_map_p010_tile: [sde_format; 1] = unsafe { { let mut __init: [sde_format; 1] = core::mem::zeroed();
__init[0].base.pixel_format = (842094158 as u32);
__init[0].fetch_planes = (((2 as i32)) as u32);
__init[0].alpha_enable = (0 as u8);
__init[0].element[0] = (((1 as i32)) as u8);
__init[0].element[1] = (((2 as i32)) as u8);
__init[0].element[2] = (0 as u8);
__init[0].element[3] = (0 as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (0 as u8);
__init[0].chroma_sample = (((3 as i32)) as u32);
__init[0].unpack_align_msb = (((1 as i32)) as u8);
__init[0].unpack_tight = (0 as u8);
__init[0].unpack_count = (((2 as i32)) as u8);
__init[0].bpp = (((2 as i32)) as u8);
__init[0].fetch_mode = (((2 as i32)) as u32);
__init[0].flag[0] = (3 as u64);
__init[0].num_planes = (((2 as i32)) as u8);
__init[0].tile_height = (((8 as i32)) as u16);
__init } };
    pub static sde_format_map_tp10_tile: [sde_format; 1] = unsafe { { let mut __init: [sde_format; 1] = core::mem::zeroed();
__init[0].base.pixel_format = (842094158 as u32);
__init[0].fetch_planes = (((2 as i32)) as u32);
__init[0].alpha_enable = (0 as u8);
__init[0].element[0] = (((1 as i32)) as u8);
__init[0].element[1] = (((2 as i32)) as u8);
__init[0].element[2] = (0 as u8);
__init[0].element[3] = (0 as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (0 as u8);
__init[0].chroma_sample = (((3 as i32)) as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((2 as i32)) as u8);
__init[0].bpp = (((2 as i32)) as u8);
__init[0].fetch_mode = (((2 as i32)) as u32);
__init[0].flag[0] = (3 as u64);
__init[0].num_planes = (((2 as i32)) as u8);
__init[0].tile_height = (((8 as i32)) as u16);
__init } };
    pub static sde_format_map_ubwc: [sde_format; 7] = unsafe { { let mut __init: [sde_format; 7] = core::mem::zeroed();
__init[0].base.pixel_format = (909199170 as u32);
__init[0].fetch_planes = (0 as u32);
__init[0].alpha_enable = (0 as u8);
__init[0].element[0] = (((2 as i32)) as u8);
__init[0].element[1] = (0 as u8);
__init[0].element[2] = (((1 as i32)) as u8);
__init[0].element[3] = (0 as u8);
__init[0].bits[0] = (((2 as i32)) as u8);
__init[0].bits[1] = (((1 as i32)) as u8);
__init[0].bits[2] = (((1 as i32)) as u8);
__init[0].bits[3] = (0 as u8);
__init[0].chroma_sample = (0 as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((3 as i32)) as u8);
__init[0].bpp = (((2 as i32)) as u8);
__init[0].fetch_mode = (((2 as i32)) as u32);
__init[0].flag[0] = (4 as u64);
__init[0].num_planes = (((2 as i32)) as u8);
__init[0].tile_height = (((4 as i32)) as u16);
__init[1].base.pixel_format = (875708993 as u32);
__init[1].fetch_planes = (0 as u32);
__init[1].alpha_enable = (((1 as i32)) as u8);
__init[1].element[0] = (((2 as i32)) as u8);
__init[1].element[1] = (0 as u8);
__init[1].element[2] = (((1 as i32)) as u8);
__init[1].element[3] = (((3 as i32)) as u8);
__init[1].bits[0] = (((3 as i32)) as u8);
__init[1].bits[1] = (((3 as i32)) as u8);
__init[1].bits[2] = (((3 as i32)) as u8);
__init[1].bits[3] = (((3 as i32)) as u8);
__init[1].chroma_sample = (0 as u32);
__init[1].unpack_align_msb = (0 as u8);
__init[1].unpack_tight = (((1 as i32)) as u8);
__init[1].unpack_count = (((4 as i32)) as u8);
__init[1].bpp = (((4 as i32)) as u8);
__init[1].fetch_mode = (((2 as i32)) as u32);
__init[1].flag[0] = (4 as u64);
__init[1].num_planes = (((2 as i32)) as u8);
__init[1].tile_height = (((4 as i32)) as u16);
__init[2].base.pixel_format = (875709016 as u32);
__init[2].fetch_planes = (0 as u32);
__init[2].alpha_enable = (0 as u8);
__init[2].element[0] = (((2 as i32)) as u8);
__init[2].element[1] = (0 as u8);
__init[2].element[2] = (((1 as i32)) as u8);
__init[2].element[3] = (((3 as i32)) as u8);
__init[2].bits[0] = (((3 as i32)) as u8);
__init[2].bits[1] = (((3 as i32)) as u8);
__init[2].bits[2] = (((3 as i32)) as u8);
__init[2].bits[3] = (((3 as i32)) as u8);
__init[2].chroma_sample = (0 as u32);
__init[2].unpack_align_msb = (0 as u8);
__init[2].unpack_tight = (((1 as i32)) as u8);
__init[2].unpack_count = (((4 as i32)) as u8);
__init[2].bpp = (((4 as i32)) as u8);
__init[2].fetch_mode = (((2 as i32)) as u32);
__init[2].flag[0] = (4 as u64);
__init[2].num_planes = (((2 as i32)) as u8);
__init[2].tile_height = (((4 as i32)) as u16);
__init[3].base.pixel_format = (808665665 as u32);
__init[3].fetch_planes = (0 as u32);
__init[3].alpha_enable = (((1 as i32)) as u8);
__init[3].element[0] = (((2 as i32)) as u8);
__init[3].element[1] = (0 as u8);
__init[3].element[2] = (((1 as i32)) as u8);
__init[3].element[3] = (((3 as i32)) as u8);
__init[3].bits[0] = (((3 as i32)) as u8);
__init[3].bits[1] = (((3 as i32)) as u8);
__init[3].bits[2] = (((3 as i32)) as u8);
__init[3].bits[3] = (((3 as i32)) as u8);
__init[3].chroma_sample = (0 as u32);
__init[3].unpack_align_msb = (0 as u8);
__init[3].unpack_tight = (((1 as i32)) as u8);
__init[3].unpack_count = (((4 as i32)) as u8);
__init[3].bpp = (((4 as i32)) as u8);
__init[3].fetch_mode = (((2 as i32)) as u32);
__init[3].flag[0] = (6 as u64);
__init[3].num_planes = (((2 as i32)) as u8);
__init[3].tile_height = (((4 as i32)) as u16);
__init[4].base.pixel_format = (808665688 as u32);
__init[4].fetch_planes = (0 as u32);
__init[4].alpha_enable = (((1 as i32)) as u8);
__init[4].element[0] = (((2 as i32)) as u8);
__init[4].element[1] = (0 as u8);
__init[4].element[2] = (((1 as i32)) as u8);
__init[4].element[3] = (((3 as i32)) as u8);
__init[4].bits[0] = (((3 as i32)) as u8);
__init[4].bits[1] = (((3 as i32)) as u8);
__init[4].bits[2] = (((3 as i32)) as u8);
__init[4].bits[3] = (((3 as i32)) as u8);
__init[4].chroma_sample = (0 as u32);
__init[4].unpack_align_msb = (0 as u8);
__init[4].unpack_tight = (((1 as i32)) as u8);
__init[4].unpack_count = (((4 as i32)) as u8);
__init[4].bpp = (((4 as i32)) as u8);
__init[4].fetch_mode = (((2 as i32)) as u32);
__init[4].flag[0] = (6 as u64);
__init[4].num_planes = (((2 as i32)) as u8);
__init[4].tile_height = (((4 as i32)) as u16);
__init[5].base.pixel_format = (1211384385 as u32);
__init[5].fetch_planes = (0 as u32);
__init[5].alpha_enable = (((1 as i32)) as u8);
__init[5].element[0] = (((2 as i32)) as u8);
__init[5].element[1] = (0 as u8);
__init[5].element[2] = (((1 as i32)) as u8);
__init[5].element[3] = (((3 as i32)) as u8);
__init[5].bits[0] = (((3 as i32)) as u8);
__init[5].bits[1] = (((3 as i32)) as u8);
__init[5].bits[2] = (((3 as i32)) as u8);
__init[5].bits[3] = (((3 as i32)) as u8);
__init[5].chroma_sample = (0 as u32);
__init[5].unpack_align_msb = (0 as u8);
__init[5].unpack_tight = (((1 as i32)) as u8);
__init[5].unpack_count = (((4 as i32)) as u8);
__init[5].bpp = (((8 as i32)) as u8);
__init[5].fetch_mode = (((2 as i32)) as u32);
__init[5].flag[0] = (20 as u64);
__init[5].num_planes = (((2 as i32)) as u8);
__init[5].tile_height = (((4 as i32)) as u16);
__init[6].base.pixel_format = (842094158 as u32);
__init[6].fetch_planes = (((2 as i32)) as u32);
__init[6].alpha_enable = (0 as u8);
__init[6].element[0] = (((1 as i32)) as u8);
__init[6].element[1] = (((2 as i32)) as u8);
__init[6].element[2] = (0 as u8);
__init[6].element[3] = (0 as u8);
__init[6].bits[0] = (((3 as i32)) as u8);
__init[6].bits[1] = (((3 as i32)) as u8);
__init[6].bits[2] = (((3 as i32)) as u8);
__init[6].bits[3] = (0 as u8);
__init[6].chroma_sample = (((3 as i32)) as u32);
__init[6].unpack_align_msb = (0 as u8);
__init[6].unpack_tight = (((1 as i32)) as u8);
__init[6].unpack_count = (((2 as i32)) as u8);
__init[6].bpp = (((2 as i32)) as u8);
__init[6].fetch_mode = (((2 as i32)) as u32);
__init[6].flag[0] = (5 as u64);
__init[6].num_planes = (((4 as i32)) as u8);
__init[6].tile_height = (((8 as i32)) as u16);
__init } };
    pub static sde_format_map_LOSSY_8_5: [sde_format; 1] = unsafe { { let mut __init: [sde_format; 1] = core::mem::zeroed();
__init[0].base.pixel_format = (875708993 as u32);
__init[0].fetch_planes = (0 as u32);
__init[0].alpha_enable = (((1 as i32)) as u8);
__init[0].element[0] = (((2 as i32)) as u8);
__init[0].element[1] = (0 as u8);
__init[0].element[2] = (((1 as i32)) as u8);
__init[0].element[3] = (((3 as i32)) as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (((3 as i32)) as u8);
__init[0].chroma_sample = (0 as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((4 as i32)) as u8);
__init[0].bpp = (((4 as i32)) as u8);
__init[0].fetch_mode = (((2 as i32)) as u32);
__init[0].flag[0] = (36 as u64);
__init[0].num_planes = (((2 as i32)) as u8);
__init[0].tile_height = (((4 as i32)) as u16);
__init } };
    pub static sde_format_map_LOSSY_2_1: [sde_format; 1] = unsafe { { let mut __init: [sde_format; 1] = core::mem::zeroed();
__init[0].base.pixel_format = (875708993 as u32);
__init[0].fetch_planes = (0 as u32);
__init[0].alpha_enable = (((1 as i32)) as u8);
__init[0].element[0] = (((2 as i32)) as u8);
__init[0].element[1] = (0 as u8);
__init[0].element[2] = (((1 as i32)) as u8);
__init[0].element[3] = (((3 as i32)) as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (((3 as i32)) as u8);
__init[0].chroma_sample = (0 as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((4 as i32)) as u8);
__init[0].bpp = (((4 as i32)) as u8);
__init[0].fetch_mode = (((2 as i32)) as u32);
__init[0].flag[0] = (68 as u64);
__init[0].num_planes = (((2 as i32)) as u8);
__init[0].tile_height = (((4 as i32)) as u16);
__init } };
    pub static sde_format_map_p010: [sde_format; 1] = unsafe { { let mut __init: [sde_format; 1] = core::mem::zeroed();
__init[0].base.pixel_format = (842094158 as u32);
__init[0].fetch_planes = (((2 as i32)) as u32);
__init[0].alpha_enable = (0 as u8);
__init[0].element[0] = (((1 as i32)) as u8);
__init[0].element[1] = (((2 as i32)) as u8);
__init[0].element[2] = (0 as u8);
__init[0].element[3] = (0 as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (0 as u8);
__init[0].chroma_sample = (((3 as i32)) as u32);
__init[0].unpack_align_msb = (((1 as i32)) as u8);
__init[0].unpack_tight = (0 as u8);
__init[0].unpack_count = (((2 as i32)) as u8);
__init[0].bpp = (((2 as i32)) as u8);
__init[0].fetch_mode = (0 as u32);
__init[0].flag[0] = (3 as u64);
__init[0].num_planes = (((2 as i32)) as u8);
__init[0].tile_height = (((1 as i32)) as u16);
__init } };
    pub static sde_format_map_p010_ubwc: [sde_format; 1] = unsafe { { let mut __init: [sde_format; 1] = core::mem::zeroed();
__init[0].base.pixel_format = (842094158 as u32);
__init[0].fetch_planes = (((2 as i32)) as u32);
__init[0].alpha_enable = (0 as u8);
__init[0].element[0] = (((1 as i32)) as u8);
__init[0].element[1] = (((2 as i32)) as u8);
__init[0].element[2] = (0 as u8);
__init[0].element[3] = (0 as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (0 as u8);
__init[0].chroma_sample = (((3 as i32)) as u32);
__init[0].unpack_align_msb = (((1 as i32)) as u8);
__init[0].unpack_tight = (0 as u8);
__init[0].unpack_count = (((2 as i32)) as u8);
__init[0].bpp = (((2 as i32)) as u8);
__init[0].fetch_mode = (((2 as i32)) as u32);
__init[0].flag[0] = (7 as u64);
__init[0].num_planes = (((4 as i32)) as u8);
__init[0].tile_height = (((8 as i32)) as u16);
__init } };
    pub static sde_format_map_tp10_ubwc: [sde_format; 1] = unsafe { { let mut __init: [sde_format; 1] = core::mem::zeroed();
__init[0].base.pixel_format = (842094158 as u32);
__init[0].fetch_planes = (((2 as i32)) as u32);
__init[0].alpha_enable = (0 as u8);
__init[0].element[0] = (((1 as i32)) as u8);
__init[0].element[1] = (((2 as i32)) as u8);
__init[0].element[2] = (0 as u8);
__init[0].element[3] = (0 as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (0 as u8);
__init[0].chroma_sample = (((3 as i32)) as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((2 as i32)) as u8);
__init[0].bpp = (((2 as i32)) as u8);
__init[0].fetch_mode = (((2 as i32)) as u32);
__init[0].flag[0] = (7 as u64);
__init[0].num_planes = (((4 as i32)) as u8);
__init[0].tile_height = (((8 as i32)) as u16);
__init } };
    pub static sde_format_map_cac_r: [sde_format; 2] = unsafe { { let mut __init: [sde_format; 2] = core::mem::zeroed();
__init[0].base.pixel_format = (875708993 as u32);
__init[0].fetch_planes = (0 as u32);
__init[0].alpha_enable = (((1 as i32)) as u8);
__init[0].element[0] = (0 as u8);
__init[0].element[1] = (((3 as i32)) as u8);
__init[0].element[2] = (((3 as i32)) as u8);
__init[0].element[3] = (((3 as i32)) as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (((3 as i32)) as u8);
__init[0].chroma_sample = (0 as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((4 as i32)) as u8);
__init[0].bpp = (((4 as i32)) as u8);
__init[0].fetch_mode = (0 as u32);
__init[0].flag[0] = (128 as u64);
__init[0].num_planes = (((1 as i32)) as u8);
__init[0].tile_height = (((1 as i32)) as u16);
__init[1].base.pixel_format = (808665665 as u32);
__init[1].fetch_planes = (0 as u32);
__init[1].alpha_enable = (((1 as i32)) as u8);
__init[1].element[0] = (0 as u8);
__init[1].element[1] = (((3 as i32)) as u8);
__init[1].element[2] = (((3 as i32)) as u8);
__init[1].element[3] = (((3 as i32)) as u8);
__init[1].bits[0] = (((3 as i32)) as u8);
__init[1].bits[1] = (((3 as i32)) as u8);
__init[1].bits[2] = (((3 as i32)) as u8);
__init[1].bits[3] = (((3 as i32)) as u8);
__init[1].chroma_sample = (0 as u32);
__init[1].unpack_align_msb = (0 as u8);
__init[1].unpack_tight = (((1 as i32)) as u8);
__init[1].unpack_count = (((4 as i32)) as u8);
__init[1].bpp = (((4 as i32)) as u8);
__init[1].fetch_mode = (0 as u32);
__init[1].flag[0] = (130 as u64);
__init[1].num_planes = (((1 as i32)) as u8);
__init[1].tile_height = (((1 as i32)) as u16);
__init } };
    pub static sde_format_map_cac_g: [sde_format; 2] = unsafe { { let mut __init: [sde_format; 2] = core::mem::zeroed();
__init[0].base.pixel_format = (875708993 as u32);
__init[0].fetch_planes = (0 as u32);
__init[0].alpha_enable = (((1 as i32)) as u8);
__init[0].element[0] = (((3 as i32)) as u8);
__init[0].element[1] = (0 as u8);
__init[0].element[2] = (((3 as i32)) as u8);
__init[0].element[3] = (((3 as i32)) as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (((3 as i32)) as u8);
__init[0].chroma_sample = (0 as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((4 as i32)) as u8);
__init[0].bpp = (((4 as i32)) as u8);
__init[0].fetch_mode = (0 as u32);
__init[0].flag[0] = (128 as u64);
__init[0].num_planes = (((1 as i32)) as u8);
__init[0].tile_height = (((1 as i32)) as u16);
__init[1].base.pixel_format = (808665665 as u32);
__init[1].fetch_planes = (0 as u32);
__init[1].alpha_enable = (((1 as i32)) as u8);
__init[1].element[0] = (((3 as i32)) as u8);
__init[1].element[1] = (0 as u8);
__init[1].element[2] = (((3 as i32)) as u8);
__init[1].element[3] = (((3 as i32)) as u8);
__init[1].bits[0] = (((3 as i32)) as u8);
__init[1].bits[1] = (((3 as i32)) as u8);
__init[1].bits[2] = (((3 as i32)) as u8);
__init[1].bits[3] = (((3 as i32)) as u8);
__init[1].chroma_sample = (0 as u32);
__init[1].unpack_align_msb = (0 as u8);
__init[1].unpack_tight = (((1 as i32)) as u8);
__init[1].unpack_count = (((4 as i32)) as u8);
__init[1].bpp = (((4 as i32)) as u8);
__init[1].fetch_mode = (0 as u32);
__init[1].flag[0] = (130 as u64);
__init[1].num_planes = (((1 as i32)) as u8);
__init[1].tile_height = (((1 as i32)) as u16);
__init } };
    pub static sde_format_map_cac_b: [sde_format; 2] = unsafe { { let mut __init: [sde_format; 2] = core::mem::zeroed();
__init[0].base.pixel_format = (875708993 as u32);
__init[0].fetch_planes = (0 as u32);
__init[0].alpha_enable = (((1 as i32)) as u8);
__init[0].element[0] = (((3 as i32)) as u8);
__init[0].element[1] = (((3 as i32)) as u8);
__init[0].element[2] = (((1 as i32)) as u8);
__init[0].element[3] = (((3 as i32)) as u8);
__init[0].bits[0] = (((3 as i32)) as u8);
__init[0].bits[1] = (((3 as i32)) as u8);
__init[0].bits[2] = (((3 as i32)) as u8);
__init[0].bits[3] = (((3 as i32)) as u8);
__init[0].chroma_sample = (0 as u32);
__init[0].unpack_align_msb = (0 as u8);
__init[0].unpack_tight = (((1 as i32)) as u8);
__init[0].unpack_count = (((4 as i32)) as u8);
__init[0].bpp = (((4 as i32)) as u8);
__init[0].fetch_mode = (0 as u32);
__init[0].flag[0] = (128 as u64);
__init[0].num_planes = (((1 as i32)) as u8);
__init[0].tile_height = (((1 as i32)) as u16);
__init[1].base.pixel_format = (808665665 as u32);
__init[1].fetch_planes = (0 as u32);
__init[1].alpha_enable = (((1 as i32)) as u8);
__init[1].element[0] = (((3 as i32)) as u8);
__init[1].element[1] = (((3 as i32)) as u8);
__init[1].element[2] = (((1 as i32)) as u8);
__init[1].element[3] = (((3 as i32)) as u8);
__init[1].bits[0] = (((3 as i32)) as u8);
__init[1].bits[1] = (((3 as i32)) as u8);
__init[1].bits[2] = (((3 as i32)) as u8);
__init[1].bits[3] = (((3 as i32)) as u8);
__init[1].chroma_sample = (0 as u32);
__init[1].unpack_align_msb = (0 as u8);
__init[1].unpack_tight = (((1 as i32)) as u8);
__init[1].unpack_count = (((4 as i32)) as u8);
__init[1].bpp = (((4 as i32)) as u8);
__init[1].fetch_mode = (0 as u32);
__init[1].flag[0] = (130 as u64);
__init[1].num_planes = (((1 as i32)) as u8);
__init[1].tile_height = (((1 as i32)) as u16);
__init } };
}
use __globals::sde_format_map;
use __globals::sde_format_map_alpha_swap;
use __globals::sde_format_map_tile;
use __globals::sde_format_map_p010_tile;
use __globals::sde_format_map_tp10_tile;
use __globals::sde_format_map_ubwc;
use __globals::sde_format_map_LOSSY_8_5;
use __globals::sde_format_map_LOSSY_2_1;
use __globals::sde_format_map_p010;
use __globals::sde_format_map_p010_ubwc;
use __globals::sde_format_map_tp10_ubwc;
use __globals::sde_format_map_cac_r;
use __globals::sde_format_map_cac_g;
use __globals::sde_format_map_cac_b;

// source line 741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_format_is_tp10_ubwc(mut fmt: *const sde_format) -> bool {
    if ((((((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) && ((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))))) && ((((((*(fmt)).num_planes) as i32)) == ((4 as i32)))))) && (((((*(fmt)).unpack_tight) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 754
unsafe extern "C" fn _sde_get_v_h_subsample_rate(mut chroma_sample: u32, mut v_sample: *mut u32, mut h_sample: *mut u32) {
    if (((!(!(v_sample).is_null()))) || ((!(!(h_sample).is_null())))) {
        return;
    }
    match ((chroma_sample) as i128) {
        1 => '__kf_sw_1: {
            (*(v_sample)) = (((1 as i32)) as u32);
            (*(h_sample)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(v_sample)) = (((2 as i32)) as u32);
            (*(h_sample)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(v_sample)) = (((2 as i32)) as u32);
            (*(h_sample)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(v_sample)) = (((1 as i32)) as u32);
            (*(h_sample)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
}

// source line 782
unsafe extern "C" fn _sde_format_get_media_color_ubwc(mut fmt: *const sde_format) -> i32 {
    static sde_media_ubwc_map: [sde_media_color_map; 6] = unsafe { { let mut __init: [sde_media_color_map; 6] = core::mem::zeroed();
__init[0].format = (875708993 as u32);
__init[0].color = (((5 as i32)) as u32);
__init[1].format = (875709016 as u32);
__init[1].color = (((5 as i32)) as u32);
__init[2].format = (808665665 as u32);
__init[2].color = (((6 as i32)) as u32);
__init[3].format = (808665688 as u32);
__init[3].color = (((6 as i32)) as u32);
__init[4].format = (909199170 as u32);
__init[4].color = (((7 as i32)) as u32);
__init[5].format = (1211384385 as u32);
__init[5].color = (((12 as i32)) as u32);
__init } };
    let mut color_fmt: i32 = ((1 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    if ((((*(fmt)).base).pixel_format) == ((842094158 as u32))) {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
            if ((*(fmt)).unpack_tight) != 0 {
                color_fmt = (3 as i32);
            } else {
                color_fmt = (8 as i32);
            }
        } else {
            color_fmt = (2 as i32);
        }
        return color_fmt;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
        color_fmt = (13 as i32);
    } else {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
            color_fmt = (14 as i32);
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
                    if ((((*(fmt)).base).pixel_format) == (((*((((&raw const (sde_media_ubwc_map))) as *const sde_media_color_map)).wrapping_offset((i) as isize))).format)) {
                        color_fmt = ((((*((((&raw const (sde_media_ubwc_map))) as *const sde_media_color_map)).wrapping_offset((i) as isize))).color) as i32);
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    return color_fmt;
}

// source line 821
unsafe extern "C" fn _sde_format_get_plane_sizes_ubwc(mut fmt: *const sde_format, mut width: u32, mut height: u32, mut layout: *mut sde_hw_fmt_layout) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut color: i32 = 0 as i32;
    let mut meta: bool = false;
    let mut y_sclines: u32 = 0 as u32;
    let mut uv_sclines: u32 = 0 as u32;
    let mut y_meta_scanlines: u32 = 0 as u32;
    let mut uv_meta_scanlines: u32 = 0 as u32;
    let mut rgb_scanlines: u32 = 0 as u32;
    let mut rgb_meta_scanlines: u32 = 0 as u32;
    '__lbl_done: {
        meta = (((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0));
        memset(((layout) as *mut core::ffi::c_void), (0 as i32), (72u64));
        (*(layout)).format = fmt;
        (*(layout)).width = width;
        (*(layout)).height = height;
        (*(layout)).num_planes = (((*(fmt)).num_planes) as u32);
        color = _sde_format_get_media_color_ubwc(fmt);
        if ((color) < ((0 as i32))) {
            __drm_err(((b"UBWC format not supported for fmt: %4.4s\n\0".as_ptr()) as *const u8), (((((&raw const ((*(fmt)).base).pixel_format)) as *const u32)) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
            y_meta_scanlines = (0 as u32);
            uv_meta_scanlines = (0 as u32);
            (*(layout)).num_planes = (((2 as i32)) as u32);
            (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = MMM_COLOR_FMT_Y_STRIDE(((color) as u32), width);
            y_sclines = MMM_COLOR_FMT_Y_SCANLINES(((color) as u32), height);
            (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul(y_sclines))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = MMM_COLOR_FMT_UV_STRIDE(((color) as u32), width);
            uv_sclines = MMM_COLOR_FMT_UV_SCANLINES(((color) as u32), height);
            (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_mul(uv_sclines))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            if (!(meta)) {
                break '__lbl_done;
            }
            { let __lp = ((&raw mut (*(layout)).num_planes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u32)); *__lp = __nv; __nv };
            (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = MMM_COLOR_FMT_Y_META_STRIDE(((color) as u32), width);
            y_meta_scanlines = MMM_COLOR_FMT_Y_META_SCANLINES(((color) as u32), height);
            (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_mul(y_meta_scanlines))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = MMM_COLOR_FMT_UV_META_STRIDE(((color) as u32), width);
            uv_meta_scanlines = MMM_COLOR_FMT_UV_META_SCANLINES(((color) as u32), height);
            (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((((((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))).wrapping_mul(uv_meta_scanlines))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
        } else {
            (*(layout)).num_planes = (((1 as i32)) as u32);
            (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = MMM_COLOR_FMT_RGB_STRIDE(((color) as u32), width);
            rgb_scanlines = MMM_COLOR_FMT_RGB_SCANLINES(((color) as u32), height);
            (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul(rgb_scanlines))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            if (!(meta)) {
                break '__lbl_done;
            }
            { let __lp = ((&raw mut (*(layout)).num_planes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u32)); *__lp = __nv; __nv };
            (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = MMM_COLOR_FMT_RGB_META_STRIDE(((color) as u32), width);
            rgb_meta_scanlines = MMM_COLOR_FMT_RGB_META_SCANLINES(((color) as u32), height);
            (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_mul(rgb_meta_scanlines))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
        }
    } // label: done
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            { let __lp = ((&raw mut (*(layout)).total_size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    return (0 as i32);
    0 as i32
}

// source line 913
unsafe extern "C" fn _sde_format_get_plane_sizes_linear(mut fmt: *const sde_format, mut width: u32, mut height: u32, mut layout: *mut sde_hw_fmt_layout, mut pitches: *const u32) -> i32 {
    let mut i: i32 = 0 as i32;
    memset(((layout) as *mut core::ffi::c_void), (0 as i32), (72u64));
    (*(layout)).format = fmt;
    (*(layout)).width = width;
    (*(layout)).height = height;
    (*(layout)).num_planes = (((*(fmt)).num_planes) as u32);
    if (((*(fmt)).fetch_planes) == ((0 as u32))) {
        (*(layout)).num_planes = (((1 as i32)) as u32);
        (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((width).wrapping_mul(height))).wrapping_mul((((*((*(layout)).format)).bpp) as u32)));
        (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((width).wrapping_mul((((*((*(layout)).format)).bpp) as u32)));
    } else {
        let mut v_subsample: u32 = 0 as u32;
        let mut h_subsample: u32 = 0 as u32;
        let mut chroma_samp: u32 = 0 as u32;
        let mut bpp: u32 = (((1 as i32)) as u32);
        chroma_samp = (*(fmt)).chroma_sample;
        _sde_get_v_h_subsample_rate(chroma_samp, (((&raw mut (v_subsample))) as *mut u32), (((&raw mut (h_subsample))) as *mut u32));
        if ((({ let __a: u32 = width; let __b: u32 = h_subsample; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0) || (({ let __a: u32 = height; let __b: u32 = v_subsample; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            __drm_err(((b"mismatch in subsample vs dimensions\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*(fmt)).base).pixel_format) == ((842094158 as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            bpp = (((2 as i32)) as u32);
        }
        (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((width).wrapping_mul(bpp));
        (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = { let __a: u32 = (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)); let __b: u32 = h_subsample; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul(height));
        (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_mul({ let __a: u32 = height; let __b: u32 = v_subsample; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
        if (((*(fmt)).fetch_planes) == ((((2 as i32)) as u32))) {
            (*(layout)).num_planes = (((2 as i32)) as u32);
            { let __lp = ((((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((2 as i32)) as u32)); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((2 as i32)) as u32)); *__lp = __nv; __nv };
        } else {
            (*(layout)).num_planes = (((3 as i32)) as u32);
            (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((((i) as u32)) < ((*(layout)).num_planes))) && (((i) < ((4 as i32)))))) { break '__kf_loop_1; }
            if ((!(pitches).is_null()) && ((((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset((i) as isize))) < ((*(pitches).wrapping_offset((i) as isize)))))) {
                (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset((i) as isize)) = (*(pitches).wrapping_offset((i) as isize));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            { let __lp = ((&raw mut (*(layout)).total_size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_format_get_plane_sizes(mut fmt: *const sde_format, mut w: u32, mut h: u32, mut layout: *mut sde_hw_fmt_layout, mut pitches: *const u32) -> i32 {
    if (((!(!(layout).is_null()))) || ((!(!(fmt).is_null())))) {
        __drm_err(((b"invalid pointer\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((w) > ((((16383 as i32)) as u32)))) || (((h) > ((((16383 as i32)) as u32))))) {
        __drm_err(((b"image dimensions outside max range\n\0".as_ptr()) as *const u8));
        return ((34 as i32)).wrapping_neg();
    }
    if (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) || ((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)))))) {
        return _sde_format_get_plane_sizes_ubwc(fmt, w, h, layout);
    }
    return _sde_format_get_plane_sizes_linear(fmt, w, h, layout, pitches);
}

// source line 1008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_format_get_framebuffer_size(mut format: u32, mut width: u32, mut height: u32, mut pitches: *const u32, mut modifier: u64) -> u32 {
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut layout: sde_hw_fmt_layout = core::mem::zeroed::<sde_hw_fmt_layout>();
    fmt = sde_get_sde_format_ext(format, modifier);
    if (!(!(fmt).is_null())) {
        return (0 as u32);
    }
    if (!(!(pitches).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if (sde_format_get_plane_sizes(fmt, width, height, (((&raw mut (layout))) as *mut sde_hw_fmt_layout), pitches)) != 0 {
        (layout).total_size = (0 as u32);
    }
    return (layout).total_size;
}

// source line 1031
unsafe extern "C" fn _sde_format_populate_addrs_ubwc(mut aspace: *mut msm_gem_address_space, mut fb: *mut drm_framebuffer, mut layout: *mut sde_hw_fmt_layout) -> i32 {
    let mut base_addr: u32 = 0 as u32;
    let mut meta: bool = false;
    '__lbl_done: {
        if (((!(!(fb).is_null()))) || ((!(!(layout).is_null())))) {
            __drm_err(((b"invalid pointers\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if !(aspace).is_null() {
            base_addr = msm_framebuffer_iova(fb, aspace, (0 as i32));
        } else {
            base_addr = msm_framebuffer_phys(fb, (0 as i32));
        }
        if (!((base_addr) != 0)) {
            __drm_err(((b"failed to retrieve base addr\n\0".as_ptr()) as *const u8));
            return ((14 as i32)).wrapping_neg();
        }
        meta = (((((*((*(layout)).format)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
            (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((base_addr).wrapping_add((*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))));
            (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((((base_addr).wrapping_add((*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))).wrapping_add((*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
            if (!(meta)) {
                break '__lbl_done;
            }
            (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = base_addr;
            (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((((base_addr).wrapping_add((*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))));
        } else {
            (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((base_addr).wrapping_add((*((((&raw mut (*(layout)).plane_size)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))));
            (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
            if (!(meta)) {
                break '__lbl_done;
            }
            (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = base_addr;
            (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (0 as u32);
        }
    } // label: done
    return (0 as i32);
    0 as i32
}

// source line 1125
unsafe extern "C" fn _sde_format_populate_addrs_linear(mut aspace: *mut msm_gem_address_space, mut fb: *mut drm_framebuffer, mut layout: *mut sde_hw_fmt_layout) -> i32 {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(layout)).num_planes))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset((i) as isize))) > ((*((((&raw mut (*(fb)).pitches)) as *mut u32)).wrapping_offset((i) as isize)))) {
                __drm_err(((b"plane %u expected pitch %u, fb %u\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(layout)).plane_pitch)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (*(fb)).pitches)) as *mut u32)).wrapping_offset((i) as isize)));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(layout)).num_planes))) { break '__kf_loop_2; }
            if !(aspace).is_null() {
                (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset((i) as isize)) = msm_framebuffer_iova(fb, aspace, ((i) as i32));
            } else {
                (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset((i) as isize)) = msm_framebuffer_phys(fb, ((i) as i32));
            }
            if (!(((*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                __drm_err(((b"failed to retrieve base addr\n\0".as_ptr()) as *const u8));
                return ((14 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 1157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_format_populate_layout(mut aspace: *mut msm_gem_address_space, mut fb: *mut drm_framebuffer, mut layout: *mut sde_hw_fmt_layout) -> i32 {
    let mut plane_addr: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (((!(!(fb).is_null()))) || ((!(!(layout).is_null())))) {
        __drm_err(((b"invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(fb)).width) > ((((16383 as i32)) as u32)))) || ((((*(fb)).height) > ((((16383 as i32)) as u32))))) {
        __drm_err(((b"image dimensions outside max range\n\0".as_ptr()) as *const u8));
        return ((34 as i32)).wrapping_neg();
    }
    (*(layout)).format = (({ {
}
(((((((msm_framebuffer_format(fb)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) }) as *const sde_format);
    ret = sde_format_get_plane_sizes((*(layout)).format, (*(fb)).width, (*(fb)).height, layout, (((((&raw mut (*(fb)).pitches)) as *mut u32)) as *const u32));
    if (ret) != 0 {
        return ret;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (plane_addr))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(layout)).plane_addr)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    if (((((((*((*(layout)).format)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) || ((((((*((*(layout)).format)).fetch_mode) == ((((2 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(layout)).format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)))))) {
        ret = _sde_format_populate_addrs_ubwc(aspace, fb, layout);
    } else {
        ret = _sde_format_populate_addrs_linear(aspace, fb, layout);
    }
    if (((!((ret) != 0))) && ((!((memcmp((((((&raw mut (plane_addr))) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut (*(layout)).plane_addr)) as *mut u32)) as *const core::ffi::c_void), (16u64))) != 0)))) {
        ret = ((11 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 1204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_format_check_modified_format(mut kms: *const msm_kms, mut msm_fmt: *const msm_format, mut cmd: *const drm_mode_fb_cmd2, mut bos: *mut *mut drm_gem_object) -> i32 {
    let mut info: *const drm_format_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_format_info);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut layout: sde_hw_fmt_layout = core::mem::zeroed::<sde_hw_fmt_layout>();
    let mut bos_total_size: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((((!(!(msm_fmt).is_null()))) || ((!(!(cmd).is_null()))))) || ((!(!(bos).is_null())))) {
        __drm_err(((b"invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    fmt = (({ {
}
(((((((msm_fmt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) }) as *const sde_format);
    info = drm_format_info(((*(fmt)).base).pixel_format);
    if (!(!(info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = sde_format_get_plane_sizes(fmt, (*(cmd)).width, (*(cmd)).height, (((&raw mut (layout))) as *mut sde_hw_fmt_layout), (((&raw const (*(cmd)).pitches)) as *const u32));
    if (ret) != 0 {
        return ret;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(info)).num_planes) as i32)))) { break '__kf_loop_1; }
            if (!(!((*(bos).wrapping_offset((i) as isize))).is_null())) {
                __drm_err(((b"invalid handle for plane %d\n\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
            if ((((i) == ((0 as i32)))) || ((((*(bos).wrapping_offset((i) as isize))) != ((*(bos).wrapping_offset(((0 as i32)) as isize)))))) {
                { let __old = bos_total_size; let __nv = __old.wrapping_add((((*((*(bos).wrapping_offset((i) as isize)))).size) as u32)); bos_total_size = __nv; __nv };
            }
        }
    }
    if ((((bos_total_size) < ((layout).total_size))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)))) {
        __drm_err(((b"buffers total size too small %u expected %u cac_fmt:%d\n\0".as_ptr()) as *const u8), bos_total_size, (layout).total_size, (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) }));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_get_sde_format_ext(mut format: u32, mut modifier: u64) -> *const sde_format {
    let mut i: u32 = (0 as u32);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut map: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut map_size: i64 = (0 as i64);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane format modifier 0x%llX\n\0".as_ptr()) as *const u8), modifier);
        } else {
            (0 as i32);
        }
    }
    match ((modifier) as i128) {
        0 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map))) as *const sde_format);
            map_size = (((48 as u64)) as i64);
            break '__kf_sw_1;
        },
        360287970189639696 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_alpha_swap))) as *const sde_format);
            map_size = (((2 as u64)) as i64);
            break '__kf_sw_1;
        },
        360287970189639681 | 360287970189639689 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_ubwc))) as *const sde_format);
            map_size = (((7 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found fmt: %4.4s  DRM_FORMAT_MOD_QCOM_COMPRESSED\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639713 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_LOSSY_8_5))) as *const sde_format);
            map_size = (((1 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found fmt: %4.4s DRM_FORMAT_MOD_QCOM_LOSSY_8_5\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189640193 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_LOSSY_2_1))) as *const sde_format);
            map_size = (((1 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found fmt: %4.4s DRM_FORMAT_MOD_QCOM_LOSSY_2_1\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639682 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_p010))) as *const sde_format);
            map_size = (((1 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found fmt: %4.4s DRM_FORMAT_MOD_QCOM_DX\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639683 | 360287970189639691 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_p010_ubwc))) as *const sde_format);
            map_size = (((1 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found fmt: %4.4s DRM_FORMAT_MOD_QCOM_COMPRESSED/DX\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639687 | 360287970189639695 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_tp10_ubwc))) as *const sde_format);
            map_size = (((1 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found fmt: %4.4s DRM_FORMAT_MOD_QCOM_COMPRESSED/DX/TIGHT\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639688 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_tile))) as *const sde_format);
            map_size = (((13 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found fmt: %4.4s DRM_FORMAT_MOD_QCOM_TILE\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639690 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_p010_tile))) as *const sde_format);
            map_size = (((1 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found fmt: %4.4s DRM_FORMAT_MOD_QCOM_TILE/DX\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639694 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_tp10_tile))) as *const sde_format);
            map_size = (((1 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found fmt: %4.4s DRM_FORMAT_MOD_QCOM_TILE/DX/TIGHT\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639744 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_cac_r))) as *const sde_format);
            map_size = (((2 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found cac fmt: %4.4s DRM_FORMAT_MOD_QCOM_CAC_R\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639808 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_cac_g))) as *const sde_format);
            map_size = (((2 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found cac fmt: %4.4s DRM_FORMAT_MOD_QCOM_CAC_G\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        360287970189639936 => '__kf_sw_1: {
            map = (((&raw const (sde_format_map_cac_b))) as *const sde_format);
            map_size = (((2 as u64)) as i64);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found cac fmt: %4.4s DRM_FORMAT_MOD_QCOM_CAC_B\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8));
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported format modifier %llX\n\0".as_ptr()) as *const u8), ((b"sde_get_sde_format_ext\0".as_ptr()) as *const u8), (1362 as i32), modifier) };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
        },
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i64)) < (map_size))) { break '__kf_loop_2; }
            if ((format) == ((((*(map).wrapping_offset((i) as isize))).base).pixel_format)) {
                fmt = ((((map).wrapping_offset((i) as isize))) as *const sde_format);
                break '__kf_loop_2;
            }
        }
    }
    if ((fmt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported fmt: %4.4s modifier 0x%llX\n\0".as_ptr()) as *const u8), ((b"sde_get_sde_format_ext\0".as_ptr()) as *const u8), (1375 as i32), (((((&raw mut (format))) as *const u32)) as *mut u8), modifier) };
    } else {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"fmt %4.4s mod 0x%llX ubwc %d yuv %d\n\0".as_ptr()) as *const u8), (((((&raw mut (format))) as *const u32)) as *mut u8), modifier, (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) as i32), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) }));
        } else {
            (0 as i32);
        }
    }
    return fmt;
}

// source line 1385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_get_msm_format(mut kms: *mut msm_kms, mut format: u32, mut modifier: u64) -> *const msm_format {
    let mut fmt: *const sde_format = sde_get_sde_format_ext(format, modifier);
    if !(fmt).is_null() {
        return (((&raw const (*(fmt)).base)) as *const msm_format);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_format);
}

// source line 1397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_populate_formats(mut format_list: *const sde_format_extended, mut pixel_formats: *mut u32, mut pixel_modifiers: *mut u64, mut pixel_formats_max: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut fourcc_format: u32 = 0 as u32;
    if (((!(!(format_list).is_null()))) || ((!(!(pixel_formats).is_null())))) {
        return (0 as u32);
    }
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); fourcc_format = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = format_list; let __nv = (__old).wrapping_offset(1); format_list = __nv; __nv }; }
            if !(((((*(format_list)).fourcc_format) != 0) && (((i) < (pixel_formats_max))))) { break '__kf_loop_1; }
            if !(pixel_modifiers).is_null() {
                (*(pixel_formats).wrapping_offset((i) as isize)) = (*(format_list)).fourcc_format;
                (*(pixel_modifiers).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (*(format_list)).modifier;
            } else {
                if ((fourcc_format) != ((*(format_list)).fourcc_format)) {
                    fourcc_format = (*(format_list)).fourcc_format;
                    (*(pixel_formats).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = fourcc_format;
                }
            }
        }
    }
    return i;
}

// source line 1430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_format_validate_fmt(mut kms: *mut msm_kms, mut sde_fmt: *const sde_format, mut fmt_list: *const sde_format_extended) -> i32 {
    let mut fmt_tmp: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut valid_format: bool = false;
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        valid_format = ((0 as i32)) != 0;
        ret = (0 as i32);
        if (((!(!(sde_fmt).is_null()))) || ((!(!(fmt_list).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid fmt:%d list:%d\n\0".as_ptr()) as *const u8), ((b"sde_format_validate_fmt\0".as_ptr()) as *const u8), (1440 as i32), (((!(!(sde_fmt).is_null()))) as i32), (((!(!(fmt_list).is_null()))) as i32)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        '__kf_loop_1: while ((*(fmt_list)).fourcc_format) != 0 {
            fmt_tmp = sde_get_sde_format_ext((*(fmt_list)).fourcc_format, (*(fmt_list)).modifier);
            if ((((!(fmt_tmp).is_null()) && (((((*(fmt_tmp)).base).pixel_format) == (((*(sde_fmt)).base).pixel_format))))) && ((((*(fmt_tmp)).fetch_mode) == ((*(sde_fmt)).fetch_mode)))) {
                valid_format = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
            { let __old = fmt_list; let __nv = (__old).wrapping_offset(1); fmt_list = __nv; __nv };
        }
        if (!(valid_format)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fmt:%d mode:%d not found within the list!\n\0".as_ptr()) as *const u8), ((b"sde_format_validate_fmt\0".as_ptr()) as *const u8), (1459 as i32), ((*(sde_fmt)).base).pixel_format, (*(sde_fmt)).fetch_mode) };
            ret = ((22 as i32)).wrapping_neg();
        }
    } // label: exit
    return ret;
    0 as i32
}

