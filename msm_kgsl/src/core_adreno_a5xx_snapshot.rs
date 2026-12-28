// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a5xx_snapshot
// Source: qcom/opensource/graphics-kernel/adreno_a5xx_snapshot.c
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
    pub static a5xx_debugbus_blocks: [adreno_debugbus_block; 50] = unsafe { { let mut __init: [adreno_debugbus_block; 50] = core::mem::zeroed();
__init[0].block_id = (((1 as i32)) as u32);
__init[0].dwords = (((256 as i32)) as u32);
__init[1].block_id = (((2 as i32)) as u32);
__init[1].dwords = (((256 as i32)) as u32);
__init[2].block_id = (((3 as i32)) as u32);
__init[2].dwords = (((256 as i32)) as u32);
__init[3].block_id = (((4 as i32)) as u32);
__init[3].dwords = (((256 as i32)) as u32);
__init[4].block_id = (((5 as i32)) as u32);
__init[4].dwords = (((256 as i32)) as u32);
__init[5].block_id = (((6 as i32)) as u32);
__init[5].dwords = (((256 as i32)) as u32);
__init[6].block_id = (((7 as i32)) as u32);
__init[6].dwords = (((256 as i32)) as u32);
__init[7].block_id = (((8 as i32)) as u32);
__init[7].dwords = (((256 as i32)) as u32);
__init[8].block_id = (((9 as i32)) as u32);
__init[8].dwords = (((256 as i32)) as u32);
__init[9].block_id = (((10 as i32)) as u32);
__init[9].dwords = (((256 as i32)) as u32);
__init[10].block_id = (((11 as i32)) as u32);
__init[10].dwords = (((256 as i32)) as u32);
__init[11].block_id = (((12 as i32)) as u32);
__init[11].dwords = (((256 as i32)) as u32);
__init[12].block_id = (((13 as i32)) as u32);
__init[12].dwords = (((256 as i32)) as u32);
__init[13].block_id = (((14 as i32)) as u32);
__init[13].dwords = (((256 as i32)) as u32);
__init[14].block_id = (((15 as i32)) as u32);
__init[14].dwords = (((256 as i32)) as u32);
__init[15].block_id = (((16 as i32)) as u32);
__init[15].dwords = (((256 as i32)) as u32);
__init[16].block_id = (((17 as i32)) as u32);
__init[16].dwords = (((256 as i32)) as u32);
__init[17].block_id = (((18 as i32)) as u32);
__init[17].dwords = (((256 as i32)) as u32);
__init[18].block_id = (((19 as i32)) as u32);
__init[18].dwords = (((256 as i32)) as u32);
__init[19].block_id = (((20 as i32)) as u32);
__init[19].dwords = (((256 as i32)) as u32);
__init[20].block_id = (((21 as i32)) as u32);
__init[20].dwords = (((256 as i32)) as u32);
__init[21].block_id = (((22 as i32)) as u32);
__init[21].dwords = (((256 as i32)) as u32);
__init[22].block_id = (((23 as i32)) as u32);
__init[22].dwords = (((256 as i32)) as u32);
__init[23].block_id = (((29 as i32)) as u32);
__init[23].dwords = (((256 as i32)) as u32);
__init[24].block_id = (((30 as i32)) as u32);
__init[24].dwords = (((256 as i32)) as u32);
__init[25].block_id = (((31 as i32)) as u32);
__init[25].dwords = (((256 as i32)) as u32);
__init[26].block_id = (((32 as i32)) as u32);
__init[26].dwords = (((256 as i32)) as u32);
__init[27].block_id = (((33 as i32)) as u32);
__init[27].dwords = (((256 as i32)) as u32);
__init[28].block_id = (((34 as i32)) as u32);
__init[28].dwords = (((256 as i32)) as u32);
__init[29].block_id = (((35 as i32)) as u32);
__init[29].dwords = (((256 as i32)) as u32);
__init[30].block_id = (((40 as i32)) as u32);
__init[30].dwords = (((256 as i32)) as u32);
__init[31].block_id = (((41 as i32)) as u32);
__init[31].dwords = (((256 as i32)) as u32);
__init[32].block_id = (((42 as i32)) as u32);
__init[32].dwords = (((256 as i32)) as u32);
__init[33].block_id = (((43 as i32)) as u32);
__init[33].dwords = (((256 as i32)) as u32);
__init[34].block_id = (((48 as i32)) as u32);
__init[34].dwords = (((256 as i32)) as u32);
__init[35].block_id = (((49 as i32)) as u32);
__init[35].dwords = (((256 as i32)) as u32);
__init[36].block_id = (((50 as i32)) as u32);
__init[36].dwords = (((256 as i32)) as u32);
__init[37].block_id = (((51 as i32)) as u32);
__init[37].dwords = (((256 as i32)) as u32);
__init[38].block_id = (((56 as i32)) as u32);
__init[38].dwords = (((256 as i32)) as u32);
__init[39].block_id = (((57 as i32)) as u32);
__init[39].dwords = (((256 as i32)) as u32);
__init[40].block_id = (((58 as i32)) as u32);
__init[40].dwords = (((256 as i32)) as u32);
__init[41].block_id = (((59 as i32)) as u32);
__init[41].dwords = (((256 as i32)) as u32);
__init[42].block_id = (((64 as i32)) as u32);
__init[42].dwords = (((256 as i32)) as u32);
__init[43].block_id = (((65 as i32)) as u32);
__init[43].dwords = (((256 as i32)) as u32);
__init[44].block_id = (((66 as i32)) as u32);
__init[44].dwords = (((256 as i32)) as u32);
__init[45].block_id = (((67 as i32)) as u32);
__init[45].dwords = (((256 as i32)) as u32);
__init[46].block_id = (((72 as i32)) as u32);
__init[46].dwords = (((256 as i32)) as u32);
__init[47].block_id = (((73 as i32)) as u32);
__init[47].dwords = (((256 as i32)) as u32);
__init[48].block_id = (((74 as i32)) as u32);
__init[48].dwords = (((256 as i32)) as u32);
__init[49].block_id = (((75 as i32)) as u32);
__init[49].dwords = (((256 as i32)) as u32);
__init } };
    pub static a5xx_vbif_registers: [u32; 70] = unsafe { { let mut __init: [u32; 70] = core::mem::zeroed();
__init[0] = (((12288 as i32)) as u32);
__init[1] = (((12295 as i32)) as u32);
__init[2] = (((12300 as i32)) as u32);
__init[3] = (((12308 as i32)) as u32);
__init[4] = (((12312 as i32)) as u32);
__init[5] = (((12332 as i32)) as u32);
__init[6] = (((12336 as i32)) as u32);
__init[7] = (((12336 as i32)) as u32);
__init[8] = (((12340 as i32)) as u32);
__init[9] = (((12342 as i32)) as u32);
__init[10] = (((12344 as i32)) as u32);
__init[11] = (((12344 as i32)) as u32);
__init[12] = (((12348 as i32)) as u32);
__init[13] = (((12349 as i32)) as u32);
__init[14] = (((12352 as i32)) as u32);
__init[15] = (((12352 as i32)) as u32);
__init[16] = (((12354 as i32)) as u32);
__init[17] = (((12354 as i32)) as u32);
__init[18] = (((12361 as i32)) as u32);
__init[19] = (((12361 as i32)) as u32);
__init[20] = (((12376 as i32)) as u32);
__init[21] = (((12376 as i32)) as u32);
__init[22] = (((12378 as i32)) as u32);
__init[23] = (((12385 as i32)) as u32);
__init[24] = (((12388 as i32)) as u32);
__init[25] = (((12392 as i32)) as u32);
__init[26] = (((12396 as i32)) as u32);
__init[27] = (((12397 as i32)) as u32);
__init[28] = (((12416 as i32)) as u32);
__init[29] = (((12424 as i32)) as u32);
__init[30] = (((12428 as i32)) as u32);
__init[31] = (((12428 as i32)) as u32);
__init[32] = (((12432 as i32)) as u32);
__init[33] = (((12436 as i32)) as u32);
__init[34] = (((12440 as i32)) as u32);
__init[35] = (((12440 as i32)) as u32);
__init[36] = (((12444 as i32)) as u32);
__init[37] = (((12444 as i32)) as u32);
__init[38] = (((12480 as i32)) as u32);
__init[39] = (((12480 as i32)) as u32);
__init[40] = (((12488 as i32)) as u32);
__init[41] = (((12488 as i32)) as u32);
__init[42] = (((12496 as i32)) as u32);
__init[43] = (((12496 as i32)) as u32);
__init[44] = (((12504 as i32)) as u32);
__init[45] = (((12504 as i32)) as u32);
__init[46] = (((12512 as i32)) as u32);
__init[47] = (((12512 as i32)) as u32);
__init[48] = (((12544 as i32)) as u32);
__init[49] = (((12544 as i32)) as u32);
__init[50] = (((12552 as i32)) as u32);
__init[51] = (((12552 as i32)) as u32);
__init[52] = (((12560 as i32)) as u32);
__init[53] = (((12560 as i32)) as u32);
__init[54] = (((12568 as i32)) as u32);
__init[55] = (((12568 as i32)) as u32);
__init[56] = (((12576 as i32)) as u32);
__init[57] = (((12576 as i32)) as u32);
__init[58] = (((12580 as i32)) as u32);
__init[59] = (((12581 as i32)) as u32);
__init[60] = (((12585 as i32)) as u32);
__init[61] = (((12585 as i32)) as u32);
__init[62] = (((12593 as i32)) as u32);
__init[63] = (((12593 as i32)) as u32);
__init[64] = (((13324 as i32)) as u32);
__init[65] = (((13324 as i32)) as u32);
__init[66] = (((13328 as i32)) as u32);
__init[67] = (((13328 as i32)) as u32);
__init[68] = (((14336 as i32)) as u32);
__init[69] = (((14337 as i32)) as u32);
__init } };
    pub static a5xx_registers: [u32; 214] = unsafe { { let mut __init: [u32; 214] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((2 as i32)) as u32);
__init[2] = (((4 as i32)) as u32);
__init[3] = (((32 as i32)) as u32);
__init[4] = (((34 as i32)) as u32);
__init[5] = (((38 as i32)) as u32);
__init[6] = (((41 as i32)) as u32);
__init[7] = (((43 as i32)) as u32);
__init[8] = (((46 as i32)) as u32);
__init[9] = (((53 as i32)) as u32);
__init[10] = (((56 as i32)) as u32);
__init[11] = (((66 as i32)) as u32);
__init[12] = (((68 as i32)) as u32);
__init[13] = (((68 as i32)) as u32);
__init[14] = (((71 as i32)) as u32);
__init[15] = (((149 as i32)) as u32);
__init[16] = (((151 as i32)) as u32);
__init[17] = (((187 as i32)) as u32);
__init[18] = (((928 as i32)) as u32);
__init[19] = (((1124 as i32)) as u32);
__init[20] = (((1129 as i32)) as u32);
__init[21] = (((1135 as i32)) as u32);
__init[22] = (((1234 as i32)) as u32);
__init[23] = (((1235 as i32)) as u32);
__init[24] = (((1248 as i32)) as u32);
__init[25] = (((1268 as i32)) as u32);
__init[26] = (((1272 as i32)) as u32);
__init[27] = (((1321 as i32)) as u32);
__init[28] = (((1329 as i32)) as u32);
__init[29] = (((1331 as i32)) as u32);
__init[30] = (((1344 as i32)) as u32);
__init[31] = (((1365 as i32)) as u32);
__init[32] = (((62464 as i32)) as u32);
__init[33] = (((62464 as i32)) as u32);
__init[34] = (((63488 as i32)) as u32);
__init[35] = (((63495 as i32)) as u32);
__init[36] = (((2048 as i32)) as u32);
__init[37] = (((2051 as i32)) as u32);
__init[38] = (((2054 as i32)) as u32);
__init[39] = (((2074 as i32)) as u32);
__init[40] = (((2079 as i32)) as u32);
__init[41] = (((2113 as i32)) as u32);
__init[42] = (((2144 as i32)) as u32);
__init[43] = (((2144 as i32)) as u32);
__init[44] = (((2176 as i32)) as u32);
__init[45] = (((2208 as i32)) as u32);
__init[46] = (((2816 as i32)) as u32);
__init[47] = (((2834 as i32)) as u32);
__init[48] = (((2837 as i32)) as u32);
__init[49] = (((2844 as i32)) as u32);
__init[50] = (((2846 as i32)) as u32);
__init[51] = (((2856 as i32)) as u32);
__init[52] = (((2936 as i32)) as u32);
__init[53] = (((2943 as i32)) as u32);
__init[54] = (((2992 as i32)) as u32);
__init[55] = (((3005 as i32)) as u32);
__init[56] = (((3008 as i32)) as u32);
__init[57] = (((3014 as i32)) as u32);
__init[58] = (((3024 as i32)) as u32);
__init[59] = (((3155 as i32)) as u32);
__init[60] = (((3168 as i32)) as u32);
__init[61] = (((3169 as i32)) as u32);
__init[62] = (((3200 as i32)) as u32);
__init[63] = (((3202 as i32)) as u32);
__init[64] = (((3204 as i32)) as u32);
__init[65] = (((3205 as i32)) as u32);
__init[66] = (((3216 as i32)) as u32);
__init[67] = (((3224 as i32)) as u32);
__init[68] = (((3232 as i32)) as u32);
__init[69] = (((3232 as i32)) as u32);
__init[70] = (((3248 as i32)) as u32);
__init[71] = (((3250 as i32)) as u32);
__init[72] = (((8576 as i32)) as u32);
__init[73] = (((8581 as i32)) as u32);
__init[74] = (((9600 as i32)) as u32);
__init[75] = (((9605 as i32)) as u32);
__init[76] = (((3265 as i32)) as u32);
__init[77] = (((3265 as i32)) as u32);
__init[78] = (((3268 as i32)) as u32);
__init[79] = (((3271 as i32)) as u32);
__init[80] = (((3276 as i32)) as u32);
__init[81] = (((3276 as i32)) as u32);
__init[82] = (((3280 as i32)) as u32);
__init[83] = (((3288 as i32)) as u32);
__init[84] = (((3296 as i32)) as u32);
__init[85] = (((3301 as i32)) as u32);
__init[86] = (((3304 as i32)) as u32);
__init[87] = (((3304 as i32)) as u32);
__init[88] = (((3308 as i32)) as u32);
__init[89] = (((3313 as i32)) as u32);
__init[90] = (((3323 as i32)) as u32);
__init[91] = (((3342 as i32)) as u32);
__init[92] = (((8448 as i32)) as u32);
__init[93] = (((8478 as i32)) as u32);
__init[94] = (((8512 as i32)) as u32);
__init[95] = (((8517 as i32)) as u32);
__init[96] = (((9472 as i32)) as u32);
__init[97] = (((9502 as i32)) as u32);
__init[98] = (((9536 as i32)) as u32);
__init[99] = (((9541 as i32)) as u32);
__init[100] = (((3344 as i32)) as u32);
__init[101] = (((3351 as i32)) as u32);
__init[102] = (((3360 as i32)) as u32);
__init[103] = (((3363 as i32)) as u32);
__init[104] = (((3376 as i32)) as u32);
__init[105] = (((3376 as i32)) as u32);
__init[106] = (((8384 as i32)) as u32);
__init[107] = (((8384 as i32)) as u32);
__init[108] = (((9408 as i32)) as u32);
__init[109] = (((9408 as i32)) as u32);
__init[110] = (((3648 as i32)) as u32);
__init[111] = (((3651 as i32)) as u32);
__init[112] = (((3658 as i32)) as u32);
__init[113] = (((3658 as i32)) as u32);
__init[114] = (((3664 as i32)) as u32);
__init[115] = (((3671 as i32)) as u32);
__init[116] = (((3680 as i32)) as u32);
__init[117] = (((3708 as i32)) as u32);
__init[118] = (((3712 as i32)) as u32);
__init[119] = (((3727 as i32)) as u32);
__init[120] = (((3728 as i32)) as u32);
__init[121] = (((3734 as i32)) as u32);
__init[122] = (((3744 as i32)) as u32);
__init[123] = (((3752 as i32)) as u32);
__init[124] = (((3760 as i32)) as u32);
__init[125] = (((3762 as i32)) as u32);
__init[126] = (((57664 as i32)) as u32);
__init[127] = (((57671 as i32)) as u32);
__init[128] = (((57680 as i32)) as u32);
__init[129] = (((57735 as i32)) as u32);
__init[130] = (((57760 as i32)) as u32);
__init[131] = (((57769 as i32)) as u32);
__init[132] = (((57776 as i32)) as u32);
__init[133] = (((57782 as i32)) as u32);
__init[134] = (((57792 as i32)) as u32);
__init[135] = (((57799 as i32)) as u32);
__init[136] = (((57808 as i32)) as u32);
__init[137] = (((57809 as i32)) as u32);
__init[138] = (((57856 as i32)) as u32);
__init[139] = (((57857 as i32)) as u32);
__init[140] = (((57872 as i32)) as u32);
__init[141] = (((57884 as i32)) as u32);
__init[142] = (((57920 as i32)) as u32);
__init[143] = (((57960 as i32)) as u32);
__init[144] = (((57344 as i32)) as u32);
__init[145] = (((57350 as i32)) as u32);
__init[146] = (((57360 as i32)) as u32);
__init[147] = (((57498 as i32)) as u32);
__init[148] = (((57504 as i32)) as u32);
__init[149] = (((57508 as i32)) as u32);
__init[150] = (((57514 as i32)) as u32);
__init[151] = (((57579 as i32)) as u32);
__init[152] = (((57600 as i32)) as u32);
__init[153] = (((57605 as i32)) as u32);
__init[154] = (((58240 as i32)) as u32);
__init[155] = (((58255 as i32)) as u32);
__init[156] = (((58288 as i32)) as u32);
__init[157] = (((58288 as i32)) as u32);
__init[158] = (((58368 as i32)) as u32);
__init[159] = (((58373 as i32)) as u32);
__init[160] = (((58376 as i32)) as u32);
__init[161] = (((58601 as i32)) as u32);
__init[162] = (((58608 as i32)) as u32);
__init[163] = (((58608 as i32)) as u32);
__init[164] = (((57984 as i32)) as u32);
__init[165] = (((57984 as i32)) as u32);
__init[166] = (((57986 as i32)) as u32);
__init[167] = (((58019 as i32)) as u32);
__init[168] = (((58021 as i32)) as u32);
__init[169] = (((58050 as i32)) as u32);
__init[170] = (((59712 as i32)) as u32);
__init[171] = (((59719 as i32)) as u32);
__init[172] = (((59728 as i32)) as u32);
__init[173] = (((59783 as i32)) as u32);
__init[174] = (((59808 as i32)) as u32);
__init[175] = (((59817 as i32)) as u32);
__init[176] = (((59824 as i32)) as u32);
__init[177] = (((59830 as i32)) as u32);
__init[178] = (((59840 as i32)) as u32);
__init[179] = (((59847 as i32)) as u32);
__init[180] = (((59856 as i32)) as u32);
__init[181] = (((59857 as i32)) as u32);
__init[182] = (((59904 as i32)) as u32);
__init[183] = (((59905 as i32)) as u32);
__init[184] = (((59920 as i32)) as u32);
__init[185] = (((59932 as i32)) as u32);
__init[186] = (((59968 as i32)) as u32);
__init[187] = (((60008 as i32)) as u32);
__init[188] = (((59392 as i32)) as u32);
__init[189] = (((59398 as i32)) as u32);
__init[190] = (((59408 as i32)) as u32);
__init[191] = (((59546 as i32)) as u32);
__init[192] = (((59552 as i32)) as u32);
__init[193] = (((59556 as i32)) as u32);
__init[194] = (((59562 as i32)) as u32);
__init[195] = (((59627 as i32)) as u32);
__init[196] = (((59648 as i32)) as u32);
__init[197] = (((59653 as i32)) as u32);
__init[198] = (((60288 as i32)) as u32);
__init[199] = (((60303 as i32)) as u32);
__init[200] = (((60336 as i32)) as u32);
__init[201] = (((60336 as i32)) as u32);
__init[202] = (((60416 as i32)) as u32);
__init[203] = (((60421 as i32)) as u32);
__init[204] = (((60424 as i32)) as u32);
__init[205] = (((60649 as i32)) as u32);
__init[206] = (((60656 as i32)) as u32);
__init[207] = (((60656 as i32)) as u32);
__init[208] = (((60032 as i32)) as u32);
__init[209] = (((60032 as i32)) as u32);
__init[210] = (((60034 as i32)) as u32);
__init[211] = (((60067 as i32)) as u32);
__init[212] = (((60069 as i32)) as u32);
__init[213] = (((60098 as i32)) as u32);
__init } };
    pub static a5xx_gpmu_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((43008 as i32)) as u32);
__init[1] = (((43263 as i32)) as u32);
__init[2] = (((44128 as i32)) as u32);
__init[3] = (((44128 as i32)) as u32);
__init } };
    pub static a5xx_pre_crashdumper_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((1269 as i32)) as u32);
__init[1] = (((1271 as i32)) as u32);
__init[2] = (((1328 as i32)) as u32);
__init[3] = (((1328 as i32)) as u32);
__init[4] = (((2845 as i32)) as u32);
__init[5] = (((2845 as i32)) as u32);
__init } };
    pub static mut a5xx_hlsq_sp_tp_registers: [a5xx_hlsq_sp_tp_regs; 15] = unsafe { { let mut __init: [a5xx_hlsq_sp_tp_regs; 15] = core::mem::zeroed();
__init[0].statetype = (((53 as i32)) as u32);
__init[0].ahbaddr = (((3584 as i32)) as u32);
__init[0].size = (((50 as i32)) as u32);
__init[1].statetype = (((49 as i32)) as u32);
__init[1].ahbaddr = (((8320 as i32)) as u32);
__init[1].size = (((1 as i32)) as u32);
__init[2].statetype = (((51 as i32)) as u32);
__init[2].ahbaddr = (((9344 as i32)) as u32);
__init[2].size = (((1 as i32)) as u32);
__init[3].statetype = (((50 as i32)) as u32);
__init[3].ahbaddr = (((59264 as i32)) as u32);
__init[3].size = (((98 as i32)) as u32);
__init[4].statetype = (((52 as i32)) as u32);
__init[4].ahbaddr = (((61312 as i32)) as u32);
__init[4].size = (((98 as i32)) as u32);
__init[5].statetype = (((63 as i32)) as u32);
__init[5].ahbaddr = (((3776 as i32)) as u32);
__init[5].size = (((64 as i32)) as u32);
__init[6].statetype = (((61 as i32)) as u32);
__init[6].ahbaddr = (((8256 as i32)) as u32);
__init[6].size = (((1 as i32)) as u32);
__init[7].statetype = (((59 as i32)) as u32);
__init[7].ahbaddr = (((9280 as i32)) as u32);
__init[7].size = (((1 as i32)) as u32);
__init[8].statetype = (((62 as i32)) as u32);
__init[8].ahbaddr = (((58752 as i32)) as u32);
__init[8].size = (((384 as i32)) as u32);
__init[9].statetype = (((60 as i32)) as u32);
__init[9].ahbaddr = (((60800 as i32)) as u32);
__init[9].size = (((384 as i32)) as u32);
__init[10].statetype = (((58 as i32)) as u32);
__init[10].ahbaddr = (((3840 as i32)) as u32);
__init[10].size = (((28 as i32)) as u32);
__init[11].statetype = (((56 as i32)) as u32);
__init[11].ahbaddr = (((8192 as i32)) as u32);
__init[11].size = (((10 as i32)) as u32);
__init[12].statetype = (((54 as i32)) as u32);
__init[12].ahbaddr = (((9216 as i32)) as u32);
__init[12].size = (((10 as i32)) as u32);
__init[13].statetype = (((57 as i32)) as u32);
__init[13].ahbaddr = (((59136 as i32)) as u32);
__init[13].size = (((128 as i32)) as u32);
__init[14].statetype = (((55 as i32)) as u32);
__init[14].ahbaddr = (((61184 as i32)) as u32);
__init[14].size = (((128 as i32)) as u32);
__init } };
    pub static mut a5xx_shader_blocks: [a5xx_shader_block; 52] = unsafe { { let mut __init: [a5xx_shader_block; 52] = core::mem::zeroed();
__init[0].statetype = (((1 as i32)) as u32);
__init[0].sz = (((512 as i32)) as u32);
__init[1].statetype = (((3 as i32)) as u32);
__init[1].sz = (((960 as i32)) as u32);
__init[2].statetype = (((5 as i32)) as u32);
__init[2].sz = (((64 as i32)) as u32);
__init[3].statetype = (((7 as i32)) as u32);
__init[3].sz = (((128 as i32)) as u32);
__init[4].statetype = (((9 as i32)) as u32);
__init[4].sz = (((32 as i32)) as u32);
__init[5].statetype = (((11 as i32)) as u32);
__init[5].sz = (((64 as i32)) as u32);
__init[6].statetype = (((13 as i32)) as u32);
__init[6].sz = (((16 as i32)) as u32);
__init[7].statetype = (((15 as i32)) as u32);
__init[7].sz = (((2048 as i32)) as u32);
__init[8].statetype = (((17 as i32)) as u32);
__init[8].sz = (((48 as i32)) as u32);
__init[9].statetype = (((19 as i32)) as u32);
__init[9].sz = (((240 as i32)) as u32);
__init[10].statetype = (((21 as i32)) as u32);
__init[10].sz = (((1 as i32)) as u32);
__init[11].statetype = (((23 as i32)) as u32);
__init[11].sz = (((2048 as i32)) as u32);
__init[12].statetype = (((25 as i32)) as u32);
__init[12].sz = (((40 as i32)) as u32);
__init[13].statetype = (((27 as i32)) as u32);
__init[13].sz = (((128 as i32)) as u32);
__init[14].statetype = (((29 as i32)) as u32);
__init[14].sz = (((1024 as i32)) as u32);
__init[15].statetype = (((31 as i32)) as u32);
__init[15].sz = (((8 as i32)) as u32);
__init[16].statetype = (((33 as i32)) as u32);
__init[16].sz = (((128 as i32)) as u32);
__init[17].statetype = (((35 as i32)) as u32);
__init[17].sz = (((18 as i32)) as u32);
__init[18].statetype = (((37 as i32)) as u32);
__init[18].sz = (((1 as i32)) as u32);
__init[19].statetype = (((39 as i32)) as u32);
__init[19].sz = (((2 as i32)) as u32);
__init[20].statetype = (((41 as i32)) as u32);
__init[20].sz = (((10 as i32)) as u32);
__init[21].statetype = (((43 as i32)) as u32);
__init[21].sz = (((1 as i32)) as u32);
__init[22].statetype = (((45 as i32)) as u32);
__init[22].sz = (((2 as i32)) as u32);
__init[23].statetype = (((47 as i32)) as u32);
__init[23].sz = (((11 as i32)) as u32);
__init[24].statetype = (((65 as i32)) as u32);
__init[24].sz = (((10 as i32)) as u32);
__init[25].statetype = (((67 as i32)) as u32);
__init[25].sz = (((10 as i32)) as u32);
__init[26].statetype = (((2 as i32)) as u32);
__init[26].sz = (((128 as i32)) as u32);
__init[27].statetype = (((4 as i32)) as u32);
__init[27].sz = (((64 as i32)) as u32);
__init[28].statetype = (((6 as i32)) as u32);
__init[28].sz = (((512 as i32)) as u32);
__init[29].statetype = (((8 as i32)) as u32);
__init[29].sz = (((32 as i32)) as u32);
__init[30].statetype = (((10 as i32)) as u32);
__init[30].sz = (((256 as i32)) as u32);
__init[31].statetype = (((12 as i32)) as u32);
__init[31].sz = (((16 as i32)) as u32);
__init[32].statetype = (((14 as i32)) as u32);
__init[32].sz = (((2048 as i32)) as u32);
__init[33].statetype = (((16 as i32)) as u32);
__init[33].sz = (((128 as i32)) as u32);
__init[34].statetype = (((18 as i32)) as u32);
__init[34].sz = (((128 as i32)) as u32);
__init[35].statetype = (((20 as i32)) as u32);
__init[35].sz = (((64 as i32)) as u32);
__init[36].statetype = (((22 as i32)) as u32);
__init[36].sz = (((2048 as i32)) as u32);
__init[37].statetype = (((24 as i32)) as u32);
__init[37].sz = (((200 as i32)) as u32);
__init[38].statetype = (((26 as i32)) as u32);
__init[38].sz = (((128 as i32)) as u32);
__init[39].statetype = (((28 as i32)) as u32);
__init[39].sz = (((1024 as i32)) as u32);
__init[40].statetype = (((30 as i32)) as u32);
__init[40].sz = (((40 as i32)) as u32);
__init[41].statetype = (((32 as i32)) as u32);
__init[41].sz = (((128 as i32)) as u32);
__init[42].statetype = (((34 as i32)) as u32);
__init[42].sz = (((1 as i32)) as u32);
__init[43].statetype = (((36 as i32)) as u32);
__init[43].sz = (((5 as i32)) as u32);
__init[44].statetype = (((38 as i32)) as u32);
__init[44].sz = (((2 as i32)) as u32);
__init[45].statetype = (((40 as i32)) as u32);
__init[45].sz = (((1 as i32)) as u32);
__init[46].statetype = (((42 as i32)) as u32);
__init[46].sz = (((1 as i32)) as u32);
__init[47].statetype = (((44 as i32)) as u32);
__init[47].sz = (((2 as i32)) as u32);
__init[48].statetype = (((46 as i32)) as u32);
__init[48].sz = (((512 as i32)) as u32);
__init[49].statetype = (((48 as i32)) as u32);
__init[49].sz = (((4 as i32)) as u32);
__init[50].statetype = (((64 as i32)) as u32);
__init[50].sz = (((320 as i32)) as u32);
__init[51].statetype = (((66 as i32)) as u32);
__init[51].sz = (((64 as i32)) as u32);
__init } };
    pub static mut capturescript: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    pub static mut registers: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    pub static mut crash_dump_valid: bool = false;
}
use __globals::a5xx_debugbus_blocks;
use __globals::a5xx_vbif_registers;
use __globals::a5xx_registers;
use __globals::a5xx_gpmu_registers;
use __globals::a5xx_pre_crashdumper_registers;
use __globals::a5xx_hlsq_sp_tp_registers;
use __globals::a5xx_shader_blocks;
use __globals::capturescript;
use __globals::registers;
use __globals::crash_dump_valid;

// source line 124
unsafe extern "C" fn a5xx_snapshot_cp_pm4(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut header: *mut kgsl_snapshot_debug = ((buf) as *mut kgsl_snapshot_debug);
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((1 as i32)) as isize))) as *mut adreno_firmware);
    let mut size: u64 = (*(fw)).size;
    if ((remain) < (((((size).wrapping_mul((4u64)))).wrapping_add((8u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_cp_pm4\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"CP PM4 RAM DEBUG\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (8 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, ((size) as i32));
    memcpy(((data) as *mut core::ffi::c_void), (((*((*(fw)).memdesc)).hostptr) as *const core::ffi::c_void), ((size).wrapping_mul((4u64))));
    return ((((size).wrapping_mul((4u64)))).wrapping_add((8u64)));
}

// source line 147
unsafe extern "C" fn a5xx_snapshot_cp_pfp(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut header: *mut kgsl_snapshot_debug = ((buf) as *mut kgsl_snapshot_debug);
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    let mut size: i32 = (((*(fw)).size) as i32);
    if ((remain) < (((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_cp_pfp\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"CP PFP RAM DEBUG\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (9 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, size);
    memcpy(((data) as *mut core::ffi::c_void), (((*((*(fw)).memdesc)).hostptr) as *const core::ffi::c_void), ((((size) as u64)).wrapping_mul((4u64))));
    return ((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64)));
}

// source line 170
unsafe extern "C" fn a5xx_rbbm_debug_bus_read(mut device: *mut kgsl_device, mut block_id: u32, mut index: u32, mut val: *mut u32) {
    let mut reg: u32 = ((((block_id) << (((8 as i32)) as u32))) | (index));
    kgsl_regwrite(device, (((4 as i32)) as u32), reg);
    kgsl_regwrite(device, (((5 as i32)) as u32), reg);
    kgsl_regwrite(device, (((6 as i32)) as u32), reg);
    kgsl_regwrite(device, (((7 as i32)) as u32), reg);
    kgsl_regread(device, (((1295 as i32)) as u32), val);
    { let __old = val; let __nv = (__old).wrapping_offset(1); val = __nv; __old };
    kgsl_regread(device, (((1294 as i32)) as u32), val);
}

// source line 189
unsafe extern "C" fn a5xx_snapshot_vbif_debugbus(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_debugbus = ((buf) as *mut kgsl_snapshot_debugbus);
    let mut block: *mut adreno_debugbus_block = ((r#priv) as *mut adreno_debugbus_block);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dwords: u32 = (((152 as i32)) as u32);
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut size: u64 = 0 as u64;
    let mut reg_clk: u32 = 0 as u32;
    size = ((((((dwords) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64)));
    if ((remain) < (size)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_vbif_debugbus\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"DEBUGBUS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (((*(block)).block_id) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, ((dwords) as i32));
    kgsl_regread(device, (((12289 as i32)) as u32), (((&raw mut (reg_clk))) as *mut u32));
    kgsl_regwrite(device, (((12289 as i32)) as u32), ((reg_clk) | ((((2 as i32)) as u32))));
    kgsl_regwrite(device, (((12421 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((12420 as i32)) as u32), (((1 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            kgsl_regwrite(device, (((12423 as i32)) as u32), (((((1 as i32)) << ((((i).wrapping_add((16 as i32)))) as u32))) as u32));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((16 as i32)))) { break '__kf_loop_2; }
                    kgsl_regwrite(device, (((12424 as i32)) as u32), ((((j) & ((511 as i32)))) as u32));
                    kgsl_regread(device, (((12428 as i32)) as u32), data);
                    { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old };
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_3; }
            kgsl_regwrite(device, (((12423 as i32)) as u32), (((((1 as i32)) << ((i) as u32))) as u32));
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((18 as i32)))) { break '__kf_loop_4; }
                    kgsl_regwrite(device, (((12424 as i32)) as u32), ((((j) & ((511 as i32)))) as u32));
                    kgsl_regread(device, (((12428 as i32)) as u32), data);
                    { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old };
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_5; }
            kgsl_regwrite(device, (((12421 as i32)) as u32), (((((1 as i32)) << ((i) as u32))) as u32));
            {
                j = (0 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((12 as i32)))) { break '__kf_loop_6; }
                    kgsl_regwrite(device, (((12422 as i32)) as u32), ((((j) & ((15 as i32)))) as u32));
                    kgsl_regread(device, (((12428 as i32)) as u32), data);
                    { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old };
                }
            }
        }
    }
    kgsl_regwrite(device, (((12289 as i32)) as u32), reg_clk);
    return size;
}

// source line 269
unsafe extern "C" fn a5xx_snapshot_debugbus_block(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_debugbus = ((buf) as *mut kgsl_snapshot_debugbus);
    let mut block: *mut adreno_debugbus_block = ((r#priv) as *mut adreno_debugbus_block);
    let mut i: i32 = 0 as i32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut dwords: u32 = 0 as u32;
    let mut size: u64 = 0 as u64;
    dwords = (*(block)).dwords;
    size = ((((((((dwords) as u64)).wrapping_mul((4u64)))).wrapping_mul((((2 as i32)) as u64)))).wrapping_add((8u64)));
    if ((remain) < (size)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_debugbus_block\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"DEBUGBUS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (((*(block)).block_id) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, ((((dwords).wrapping_mul((((2 as i32)) as u32)))) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (dwords))) { break '__kf_loop_1; }
            a5xx_rbbm_debug_bus_read(device, (*(block)).block_id, ((i) as u32), ((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as *mut u32));
        }
    }
    return size;
}

// source line 301
unsafe extern "C" fn a5xx_snapshot_debugbus(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: i32 = 0 as i32;
    kgsl_regwrite(device, (((9 as i32)) as u32), (((251658240 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((50 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw const (a5xx_debugbus_blocks))) as *const adreno_debugbus_block)).wrapping_offset((i) as isize))).block_id) == ((((3 as i32)) as u32))) {
                kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(a5xx_snapshot_vbif_debugbus), (((((((((&raw const (a5xx_debugbus_blocks))) as *const adreno_debugbus_block)).wrapping_offset((i) as isize))) as *const adreno_debugbus_block)) as *mut core::ffi::c_void));
            } else {
                kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(a5xx_snapshot_debugbus_block), (((((((((&raw const (a5xx_debugbus_blocks))) as *const adreno_debugbus_block)).wrapping_offset((i) as isize))) as *const adreno_debugbus_block)) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 597
unsafe extern "C" fn a5xx_snapshot_shader_memory(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_shader = ((buf) as *mut kgsl_snapshot_shader);
    let mut info: *mut a5xx_shader_block_info = ((r#priv) as *mut a5xx_shader_block_info);
    let mut block: *mut a5xx_shader_block = (*(info)).block;
    let mut data: *mut u32 = (((buf).wrapping_offset(((12u64)) as isize)) as *mut u32);
    if ((remain) < ((((((((*(block)).sz) as u64)).wrapping_mul((4u64)))).wrapping_add((12u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_shader_memory\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"SHADER MEMORY\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (((*(block)).statetype) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).index)) as *mut i32, (((*(info)).bank) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, (((*(block)).sz) as i32));
    memcpy(((data) as *mut core::ffi::c_void), ((((((*(registers)).hostptr) as *mut u8).wrapping_offset(((*(info)).offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((((*(block)).sz) as u64)).wrapping_mul((4u64))));
    return (((((((*(block)).sz) as u64)).wrapping_mul((4u64)))).wrapping_add((12u64)));
}

// source line 622
unsafe extern "C" fn a5xx_snapshot_shader(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut info: a5xx_shader_block_info = core::mem::zeroed::<a5xx_shader_block_info>();
    if (!(crash_dump_valid)) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((52 as u64)))) { break '__kf_loop_1; }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                    (info).block = (((((((&raw mut (a5xx_shader_blocks))) as *mut a5xx_shader_block)).wrapping_offset((i) as isize))) as *mut a5xx_shader_block);
                    (info).bank = j;
                    (info).offset = ((((*((((&raw mut (a5xx_shader_blocks))) as *mut a5xx_shader_block)).wrapping_offset((i) as isize))).offset).wrapping_add(((((j).wrapping_mul(((*((((&raw mut (a5xx_shader_blocks))) as *mut a5xx_shader_block)).wrapping_offset((i) as isize))).sz))) as u64)));
                    kgsl_snapshot_add_section(device, (((4609 as i32)) as u16), snapshot, Some(a5xx_snapshot_shader_memory), (((((&raw mut (info))) as *mut a5xx_shader_block_info)) as *mut core::ffi::c_void));
                }
            }
        }
    }
}

// source line 648
unsafe extern "C" fn a5xx_snapshot_pre_crashdump_regs(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut pre_cdregs: kgsl_snapshot_registers = { let mut __init: kgsl_snapshot_registers = core::mem::zeroed();
__init.regs = (((&raw const (a5xx_pre_crashdumper_registers))) as *const u32);
__init.count = (((3 as u64)) as u32);
__init };
    return kgsl_snapshot_dump_registers(device, buf, remain, (((((&raw mut (pre_cdregs))) as *mut kgsl_snapshot_registers)) as *mut core::ffi::c_void));
}

// source line 664
unsafe extern "C" fn a5xx_legacy_snapshot_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut regs: *const u32, mut size: u64) -> u64 {
    let mut snapshot_regs: kgsl_snapshot_registers = { let mut __init: kgsl_snapshot_registers = core::mem::zeroed();
__init.regs = regs;
__init.count = (({ let __a: u64 = size; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
__init };
    return kgsl_snapshot_dump_registers(device, buf, remain, (((((&raw mut (snapshot_regs))) as *mut kgsl_snapshot_registers)) as *mut core::ffi::c_void));
}

// source line 679
unsafe extern "C" fn a5xx_snapshot_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_regs);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut regs: *mut registers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut registers);
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_out: {
        header = ((buf) as *mut kgsl_snapshot_regs);
        data = (((buf).wrapping_offset(((4u64)) as isize)) as *mut u32);
        src = (((*(registers)).hostptr) as *mut u32);
        regs = ((r#priv) as *mut registers);
        count = (0 as u32);
        if (!(crash_dump_valid)) {
            return a5xx_legacy_snapshot_registers(device, buf, remain, (*(regs)).regs, (*(regs)).size);
        }
        if ((remain) < ((4u64))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_registers\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
                }
            }
            return (0 as u64);
        }
        { let __old = remain; let __nv = __old.wrapping_sub((4u64)); remain = __nv; __nv };
        {
            j = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u64)) < ({ let __a: u64 = (*(regs)).size; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                start = (*((*(regs)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize));
                end = (*((*(regs)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(j))).wrapping_add((((1 as i32)) as u32)))) as isize));
                if ((remain) < (((((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u64))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"a5xx_snapshot_registers\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
                        }
                    }
                    break '__lbl_out;
                }
                { let __old = remain; let __nv = __old.wrapping_sub(((((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u64)); remain = __nv; __nv };
                {
                    k = start;
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old } }; }
                        if !(((k) <= (end))) { break '__kf_loop_2; }
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = k;
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*({ let __old = src; let __nv = (__old).wrapping_offset(1); src = __nv; __old }));
                    }
                }
            }
        }
    } // label: out
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut u32, count);
    return ((((((count).wrapping_mul((((8 as i32)) as u32)))) as u64)).wrapping_add((4u64)));
    0 as u64
}

// source line 724
unsafe extern "C" fn _a5xx_do_crashdump(mut device: *mut kgsl_device) {
    let mut wait_time: u64 = 0 as u64;
    let mut reg: u32 = (0 as u32);
    crash_dump_valid = ((0 as i32)) != 0;
    if (!((*(device)).snapshot_crashdumper)) {
        return;
    }
    if (((((IS_ERR_OR_NULL(((capturescript) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((registers) as *const core::ffi::c_void))) as i32)) != 0)) {
        return;
    }
    if adreno_smmu_is_stalled({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) {
        return;
    }
    kgsl_regwrite(device, (((2097 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((2071 as i32)) as u32), (((((*(capturescript)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2072 as i32)) as u32), (((((((*(capturescript)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2073 as i32)) as u32), (((1 as i32)) as u32));
    wait_time = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((500 as i32)) as u32))));
    '__kf_loop_1: while (!(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((wait_time).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64))))))) {
        kgsl_regread(device, (((2073 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
        if (((reg) & ((((4 as i32)) as u32)))) != 0 {
            break '__kf_loop_1;
        }
        cpu_relax();
    }
    kgsl_regwrite(device, (((2097 as i32)) as u32), (0 as u32));
    if (!((((reg) & ((((4 as i32)) as u32)))) != 0)) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Crash dump timed out: 0x%X\n\0".as_ptr()) as *const u8), reg);
 };
        return;
    }
    crash_dump_valid = ((1 as i32)) != 0;
}

// source line 768
unsafe extern "C" fn get_hlsq_registers(mut device: *mut kgsl_device, mut regs: *const a5xx_hlsq_sp_tp_regs, mut data: *mut u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut src: *mut u32 = ((((((*(registers)).hostptr) as *mut u8).wrapping_offset(((*(regs)).offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(regs)).size))) { break '__kf_loop_1; }
            (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((*(regs)).ahbaddr).wrapping_add(i));
            (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*((src).wrapping_offset((i) as isize)));
        }
    }
    return (((((((2 as i32)) as u32)).wrapping_mul((*(regs)).size))) as i32);
}

// source line 782
unsafe extern "C" fn a5xx_snapshot_dump_hlsq_sp_tp_regs(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_regs = ((buf) as *mut kgsl_snapshot_regs);
    let mut data: *mut u32 = (((buf).wrapping_offset(((4u64)) as isize)) as *mut u32);
    let mut count: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((15 as u64)))) { break '__kf_loop_1; }
            { let __old = count; let __nv = __old.wrapping_add(((((*((((&raw mut (a5xx_hlsq_sp_tp_registers))) as *mut a5xx_hlsq_sp_tp_regs)).wrapping_offset((i) as isize))).size) as i32)); count = __nv; __nv };
        }
    }
    if ((remain) < (((((((count).wrapping_mul((8 as i32)))) as u64)).wrapping_add((4u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_dump_hlsq_sp_tp_regs\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((15 as u64)))) { break '__kf_loop_2; }
            { let __old = data; let __nv = __old.wrapping_offset((get_hlsq_registers(device, (((((((((&raw mut (a5xx_hlsq_sp_tp_registers))) as *mut a5xx_hlsq_sp_tp_regs)).wrapping_offset((i) as isize))) as *mut a5xx_hlsq_sp_tp_regs)) as *const a5xx_hlsq_sp_tp_regs), data)) as isize); data = __nv; __nv };
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut u32, ((count) as u32));
    return ((((((count).wrapping_mul((8 as i32)))) as u64)).wrapping_add((4u64)));
}

// source line 808
unsafe extern "C" fn a5xx_snapshot_cp_merciu(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut header: *mut kgsl_snapshot_debug = ((buf) as *mut kgsl_snapshot_debug);
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    if (((((((adreno_is_a505_or_a506(adreno_dev)) != 0) || ((adreno_is_a508(adreno_dev)) != 0))) || ((adreno_is_a540(adreno_dev)) != 0))) || ((adreno_is_a512(adreno_dev)) != 0)) {
        size = (1024 as i32);
    } else {
        if (adreno_is_a510(adreno_dev)) != 0 {
            size = (32 as i32);
        } else {
            size = (64 as i32);
        }
    }
    size = ((size) << (((1 as i32)) as u32));
    if ((remain) < (((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_cp_merciu\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"CP MERCIU DEBUG\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (12 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, size);
    kgsl_regwrite(device, (((2087 as i32)) as u32), (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            kgsl_regread(device, (((2088 as i32)) as u32), ((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as *mut u32));
            kgsl_regread(device, (((2089 as i32)) as u32), ((((data).wrapping_offset((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as *mut u32));
        }
    }
    return ((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64)));
}

// source line 847
unsafe extern "C" fn a5xx_snapshot_cp_roq(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut header: *mut kgsl_snapshot_debug = ((buf) as *mut kgsl_snapshot_debug);
    let mut size: u32 = 0 as u32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    if (((((adreno_is_a505_or_a506(adreno_dev)) != 0) || ((adreno_is_a508(adreno_dev)) != 0))) || ((adreno_is_a510(adreno_dev)) != 0)) {
        size = (((256 as i32)) as u32);
    } else {
        size = (((512 as i32)) as u32);
    }
    if ((remain) < (((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_cp_roq\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"CP ROQ DEBUG\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (10 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, ((size) as i32));
    kgsl_regmap_read_indexed((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((2081 as i32)) as u32), (((2082 as i32)) as u32), data, ((size) as i32));
    return ((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64)));
}

// source line 874
unsafe extern "C" fn a5xx_snapshot_cp_meq(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut header: *mut kgsl_snapshot_debug = ((buf) as *mut kgsl_snapshot_debug);
    let mut size: u32 = 0 as u32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    if (((((adreno_is_a505_or_a506(adreno_dev)) != 0) || ((adreno_is_a508(adreno_dev)) != 0))) || ((adreno_is_a510(adreno_dev)) != 0)) {
        size = (((32 as i32)) as u32);
    } else {
        size = (((64 as i32)) as u32);
    }
    if ((remain) < (((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_snapshot_cp_meq\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"CP MEQ DEBUG\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (7 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, ((size) as i32));
    kgsl_regmap_read_indexed((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((2083 as i32)) as u32), (((2084 as i32)) as u32), data, ((size) as i32));
    return ((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64)));
}

// source line 909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_snapshot(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hi: u32 = 0 as u32;
    let mut lo: u32 = 0 as u32;
    let mut regs: registers = core::mem::zeroed::<registers>();
    a5xx_hwcg_set(adreno_dev, ((0 as i32)) != 0);
    kgsl_regread(device, (((2847 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
    kgsl_regread(device, (((2848 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    (*(snapshot)).ib1base = ((((((hi) as u64)) << (((32 as i32)) as u32))) | (((lo) as u64)));
    kgsl_regread(device, (((2850 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
    kgsl_regread(device, (((2851 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    (*(snapshot)).ib2base = ((((((hi) as u64)) << (((32 as i32)) as u32))) | (((lo) as u64)));
    kgsl_regread(device, (((2849 as i32)) as u32), (((&raw mut (*(snapshot)).ib1size)) as *mut u32));
    kgsl_regread(device, (((2852 as i32)) as u32), (((&raw mut (*(snapshot)).ib2size)) as *mut u32));
    kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(a5xx_snapshot_pre_crashdump_regs), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    adreno_snapshot_registers(device, snapshot, (((((((&raw const (a5xx_vbif_registers))) as *const u32)) as *mut u32)) as *const u32), (((35 as u64)) as u32));
    _a5xx_do_crashdump(device);
    (regs).regs = (((&raw const (a5xx_registers))) as *const u32);
    (regs).size = (214 as u64);
    kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(a5xx_snapshot_registers), (((((&raw mut (regs))) as *mut registers)) as *mut core::ffi::c_void));
    if a5xx_has_gpmu(adreno_dev) {
        (regs).regs = (((&raw const (a5xx_gpmu_registers))) as *const u32);
        (regs).size = (4 as u64);
        kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(a5xx_snapshot_registers), (((((&raw mut (regs))) as *mut registers)) as *mut core::ffi::c_void));
    }
    kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(a5xx_snapshot_dump_hlsq_sp_tp_regs), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kgsl_snapshot_indexed_registers(device, snapshot, (((2056 as i32)) as u32), (((2057 as i32)) as u32), (0 as u32), (((36 as i32)) as u32));
    kgsl_snapshot_indexed_registers(device, snapshot, (((2074 as i32)) as u32), (((2836 as i32)) as u32), (0 as u32), (((29 as i32)) as u32));
    kgsl_snapshot_indexed_registers(device, snapshot, (((2059 as i32)) as u32), (((2060 as i32)) as u32), (0 as u32), (((256 as i32)) as u32));
    kgsl_snapshot_indexed_registers(device, snapshot, (((2095 as i32)) as u32), (((2096 as i32)) as u32), (0 as u32), (((1343 as i32)) as u32));
    kgsl_snapshot_indexed_registers(device, snapshot, (((2090 as i32)) as u32), (((2091 as i32)) as u32), (0 as u32), (((1343 as i32)) as u32));
    kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(a5xx_snapshot_cp_meq), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(a5xx_snapshot_cp_roq), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(a5xx_snapshot_cp_merciu), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(a5xx_snapshot_cp_pfp), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(a5xx_snapshot_cp_pm4), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    a5xx_snapshot_debugbus(device, snapshot);
    a5xx_snapshot_shader(device, snapshot);
    adreno_snapshot_preemption_record(device, snapshot);
}

// source line 1014
unsafe extern "C" fn _a5xx_crashdump_init_shader(mut block: *mut a5xx_shader_block, mut ptr: *mut u64, mut offset: *mut u64) -> i32 {
    let mut qwords: i32 = (0 as i32);
    let mut j: u32 = 0 as u32;
    {
        j = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((((*(block)).statetype) << (((8 as i32)) as u32))) | (j))) as u64);
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (846676729947750401 as u64);
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((*(registers)).gpuaddr).wrapping_add((*(offset))));
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((720575940379279360 as u64)) | ((((*(block)).sz) as u64)));
            if ((j) == ((0 as u32))) {
                (*(block)).offset = (*(offset));
            }
            { let __lp = (offset) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((*(block)).sz) as u64)).wrapping_mul((4u64)))); *__lp = __nv; __nv };
        }
    }
    return qwords;
}

// source line 1044
unsafe extern "C" fn _a5xx_crashdump_init_hlsq(mut regs: *mut a5xx_hlsq_sp_tp_regs, mut ptr: *mut u64, mut offset: *mut u64) -> i32 {
    let mut qwords: i32 = (0 as i32);
    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((*(regs)).statetype) << (((8 as i32)) as u32))) as u64);
    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (846676729947750401 as u64);
    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((*(registers)).gpuaddr).wrapping_add((*(offset))));
    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((720575940379279360 as u64)) | ((((*(regs)).size) as u64)));
    (*(regs)).offset = (*(offset));
    { let __lp = (offset) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((*(regs)).size) as u64)).wrapping_mul((4u64)))); *__lp = __nv; __nv };
    return qwords;
}

// source line 1069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_crashdump_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut script_size: u32 = (0 as u32);
    let mut data_size: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut offset: u64 = (0 as u64);
    if (((!(IS_ERR_OR_NULL(((capturescript) as *const core::ffi::c_void))))) && ((!(IS_ERR_OR_NULL(((registers) as *const core::ffi::c_void)))))) {
        return;
    }
    { let __old = script_size; let __nv = __old.wrapping_add((((1712 as u64)) as u32)); script_size = __nv; __nv };
    {
        j = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u64)) < ((107 as u64)))) { break '__kf_loop_1; }
            { let __old = data_size; let __nv = __old.wrapping_add((((((((((((*((((&raw const (a5xx_registers))) as *const u32)).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(j))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((((&raw const (a5xx_registers))) as *const u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))))).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32)); data_size = __nv; __nv };
        }
    }
    if a5xx_has_gpmu(adreno_dev) {
        { let __old = script_size; let __nv = __old.wrapping_add((((32 as u64)) as u32)); script_size = __nv; __nv };
        {
            j = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u64)) < ((2 as u64)))) { break '__kf_loop_2; }
                { let __old = data_size; let __nv = __old.wrapping_add((((((((((((*((((&raw const (a5xx_gpmu_registers))) as *const u32)).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(j))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((((&raw const (a5xx_gpmu_registers))) as *const u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))))).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32)); data_size = __nv; __nv };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((52 as u64)))) { break '__kf_loop_3; }
            { let __old = script_size; let __nv = __old.wrapping_add((((128 as i32)) as u32)); script_size = __nv; __nv };
            { let __old = data_size; let __nv = __old.wrapping_add(((((((((((*((((&raw mut (a5xx_shader_blocks))) as *mut a5xx_shader_block)).wrapping_offset((i) as isize))).sz) as u64)).wrapping_mul((4u64)))).wrapping_mul((((4 as i32)) as u64)))) as u32)); data_size = __nv; __nv };
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((15 as u64)))) { break '__kf_loop_4; }
            { let __old = script_size; let __nv = __old.wrapping_add((((32 as i32)) as u32)); script_size = __nv; __nv };
            { let __old = data_size; let __nv = __old.wrapping_add(((((((((*((((&raw mut (a5xx_hlsq_sp_tp_registers))) as *mut a5xx_hlsq_sp_tp_regs)).wrapping_offset((i) as isize))).size) as u64)).wrapping_mul((4u64)))) as u32)); data_size = __nv; __nv };
        }
    }
    if (!(IS_ERR_OR_NULL(((capturescript) as *const core::ffi::c_void)))) {
        capturescript = kgsl_allocate_global(device, ((((script_size).wrapping_add((((16 as i32)) as u32)))) as u64), (0 as u32), (16777216 as u64), (((64 as u64)) as u32), ((b"capturescript\0".as_ptr()) as *const u8));
    }
    if __kforge_is_err(((capturescript) as *const core::ffi::c_void)) {
        return;
    }
    if (!(IS_ERR_OR_NULL(((registers) as *const core::ffi::c_void)))) {
        registers = kgsl_allocate_global(device, ((data_size) as u64), (0 as u32), (0 as u64), (((64 as u64)) as u32), ((b"capturescript_regs\0".as_ptr()) as *const u8));
    }
    if __kforge_is_err(((registers) as *const core::ffi::c_void)) {
        return;
    }
    ptr = (((*(capturescript)).hostptr) as *mut u64);
    {
        j = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u64)) < ((107 as u64)))) { break '__kf_loop_5; }
            let mut r: u32 = (((((*((((&raw const (a5xx_registers))) as *const u32)).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(j))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((((&raw const (a5xx_registers))) as *const u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))))).wrapping_add((((1 as i32)) as u32)));
            (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((*(registers)).gpuaddr).wrapping_add(offset));
            (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((((((*((((&raw const (a5xx_registers))) as *const u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))) as u64)) << (((44 as i32)) as u32))) | (((r) as u64)));
            { let __old = offset; let __nv = __old.wrapping_add(((((r) as u64)).wrapping_mul((4u64)))); offset = __nv; __nv };
        }
    }
    if a5xx_has_gpmu(adreno_dev) {
        {
            j = (0 as u32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u64)) < ((2 as u64)))) { break '__kf_loop_6; }
                let mut r: u32 = (((((*((((&raw const (a5xx_gpmu_registers))) as *const u32)).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(j))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((((&raw const (a5xx_gpmu_registers))) as *const u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))))).wrapping_add((((1 as i32)) as u32)));
                (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((*(registers)).gpuaddr).wrapping_add(offset));
                (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((((((*((((&raw const (a5xx_gpmu_registers))) as *const u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))) as u64)) << (((44 as i32)) as u32))) | (((r) as u64)));
                { let __old = offset; let __nv = __old.wrapping_add(((((r) as u64)).wrapping_mul((4u64)))); offset = __nv; __nv };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((52 as u64)))) { break '__kf_loop_7; }
            { let __old = ptr; let __nv = __old.wrapping_offset((_a5xx_crashdump_init_shader((((((((&raw mut (a5xx_shader_blocks))) as *mut a5xx_shader_block)).wrapping_offset((i) as isize))) as *mut a5xx_shader_block), ptr, (((&raw mut (offset))) as *mut u64))) as isize); ptr = __nv; __nv };
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((15 as u64)))) { break '__kf_loop_8; }
            { let __old = ptr; let __nv = __old.wrapping_offset((_a5xx_crashdump_init_hlsq((((((((&raw mut (a5xx_hlsq_sp_tp_registers))) as *mut a5xx_hlsq_sp_tp_regs)).wrapping_offset((i) as isize))) as *mut a5xx_hlsq_sp_tp_regs), ptr, (((&raw mut (offset))) as *mut u64))) as isize); ptr = __nv; __nv };
        }
    }
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (0 as u64);
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (0 as u64);
}

