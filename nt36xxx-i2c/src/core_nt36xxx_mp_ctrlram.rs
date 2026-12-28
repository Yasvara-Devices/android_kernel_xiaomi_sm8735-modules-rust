// ===========================================================================
// LAYER 1: Module Core Logic — nt36xxx_mp_ctrlram
// Source: qcom/opensource/touch-drivers/nt36xxx/nt36xxx_mp_ctrlram.c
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
    pub static mut RecordResult_Short: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pub static mut RecordResult_Open: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pub static mut RecordResult_FWMutual: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pub static mut RecordResult_FW_CC: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pub static mut RecordResult_FW_DiffMax: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pub static mut RecordResult_FW_DiffMin: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pub static mut TestResult_Short: i32 = (0 as i32);
    pub static mut TestResult_Open: i32 = (0 as i32);
    pub static mut TestResult_FW_Rawdata: i32 = (0 as i32);
    pub static mut TestResult_FWMutual: i32 = (0 as i32);
    pub static mut TestResult_FW_CC: i32 = (0 as i32);
    pub static mut TestResult_Noise: i32 = (0 as i32);
    pub static mut TestResult_FW_DiffMax: i32 = (0 as i32);
    pub static mut TestResult_FW_DiffMin: i32 = (0 as i32);
    pub static mut RawData_Short: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    pub static mut RawData_Open: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    pub static mut RawData_Diff: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    pub static mut RawData_Diff_Min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    pub static mut RawData_Diff_Max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    pub static mut RawData_FWMutual: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    pub static mut RawData_FW_CC: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    pub static mut NVT_proc_selftest_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut nvt_mp_test_result_printed: i8 = (0 as i8);
    pub static mut fw_ver: u8 = (0 as u8);
    #[unsafe(no_mangle)]
    pub static mut mpcriteria: [u8; 4096] = [0 as u8; 4096];
    pub static mut IC_X_CFG_SIZE: u32 = (((18 as i32)) as u32);
    pub static mut IC_Y_CFG_SIZE: u32 = (((36 as i32)) as u32);
    pub static IC_KEY_CFG_SIZE: u32 = (((4 as i32)) as u32);
    pub static mut PS_Config_Lmt_Short_Rawdata_P: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = (14008 as i32);
__init[1] = (14008 as i32);
__init[2] = (14008 as i32);
__init[3] = (14008 as i32);
__init[4] = (14008 as i32);
__init[5] = (14008 as i32);
__init[6] = (14008 as i32);
__init[7] = (14008 as i32);
__init[8] = (14008 as i32);
__init[9] = (14008 as i32);
__init[10] = (14008 as i32);
__init[11] = (14008 as i32);
__init[12] = (14008 as i32);
__init[13] = (14008 as i32);
__init[14] = (14008 as i32);
__init[15] = (14008 as i32);
__init[16] = (14008 as i32);
__init[17] = (14008 as i32);
__init[18] = (14008 as i32);
__init[19] = (14008 as i32);
__init[20] = (14008 as i32);
__init[21] = (14008 as i32);
__init[22] = (14008 as i32);
__init[23] = (14008 as i32);
__init[24] = (14008 as i32);
__init[25] = (14008 as i32);
__init[26] = (14008 as i32);
__init[27] = (14008 as i32);
__init[28] = (14008 as i32);
__init[29] = (14008 as i32);
__init[30] = (14008 as i32);
__init[31] = (14008 as i32);
__init[32] = (14008 as i32);
__init[33] = (14008 as i32);
__init[34] = (14008 as i32);
__init[35] = (14008 as i32);
__init[36] = (14008 as i32);
__init[37] = (14008 as i32);
__init[38] = (14008 as i32);
__init[39] = (14008 as i32);
__init[40] = (14008 as i32);
__init[41] = (14008 as i32);
__init[42] = (14008 as i32);
__init[43] = (14008 as i32);
__init[44] = (14008 as i32);
__init[45] = (14008 as i32);
__init[46] = (14008 as i32);
__init[47] = (14008 as i32);
__init[48] = (14008 as i32);
__init[49] = (14008 as i32);
__init[50] = (14008 as i32);
__init[51] = (14008 as i32);
__init[52] = (14008 as i32);
__init[53] = (14008 as i32);
__init[54] = (14008 as i32);
__init[55] = (14008 as i32);
__init[56] = (14008 as i32);
__init[57] = (14008 as i32);
__init[58] = (14008 as i32);
__init[59] = (14008 as i32);
__init[60] = (14008 as i32);
__init[61] = (14008 as i32);
__init[62] = (14008 as i32);
__init[63] = (14008 as i32);
__init[64] = (14008 as i32);
__init[65] = (14008 as i32);
__init[66] = (14008 as i32);
__init[67] = (14008 as i32);
__init[68] = (14008 as i32);
__init[69] = (14008 as i32);
__init[70] = (14008 as i32);
__init[71] = (14008 as i32);
__init[72] = (14008 as i32);
__init[73] = (14008 as i32);
__init[74] = (14008 as i32);
__init[75] = (14008 as i32);
__init[76] = (14008 as i32);
__init[77] = (14008 as i32);
__init[78] = (14008 as i32);
__init[79] = (14008 as i32);
__init[80] = (14008 as i32);
__init[81] = (14008 as i32);
__init[82] = (14008 as i32);
__init[83] = (14008 as i32);
__init[84] = (14008 as i32);
__init[85] = (14008 as i32);
__init[86] = (14008 as i32);
__init[87] = (14008 as i32);
__init[88] = (14008 as i32);
__init[89] = (14008 as i32);
__init[90] = (14008 as i32);
__init[91] = (14008 as i32);
__init[92] = (14008 as i32);
__init[93] = (14008 as i32);
__init[94] = (14008 as i32);
__init[95] = (14008 as i32);
__init[96] = (14008 as i32);
__init[97] = (14008 as i32);
__init[98] = (14008 as i32);
__init[99] = (14008 as i32);
__init[100] = (14008 as i32);
__init[101] = (14008 as i32);
__init[102] = (14008 as i32);
__init[103] = (14008 as i32);
__init[104] = (14008 as i32);
__init[105] = (14008 as i32);
__init[106] = (14008 as i32);
__init[107] = (14008 as i32);
__init[108] = (14008 as i32);
__init[109] = (14008 as i32);
__init[110] = (14008 as i32);
__init[111] = (14008 as i32);
__init[112] = (14008 as i32);
__init[113] = (14008 as i32);
__init[114] = (14008 as i32);
__init[115] = (14008 as i32);
__init[116] = (14008 as i32);
__init[117] = (14008 as i32);
__init[118] = (14008 as i32);
__init[119] = (14008 as i32);
__init[120] = (14008 as i32);
__init[121] = (14008 as i32);
__init[122] = (14008 as i32);
__init[123] = (14008 as i32);
__init[124] = (14008 as i32);
__init[125] = (14008 as i32);
__init[126] = (14008 as i32);
__init[127] = (14008 as i32);
__init[128] = (14008 as i32);
__init[129] = (14008 as i32);
__init[130] = (14008 as i32);
__init[131] = (14008 as i32);
__init[132] = (14008 as i32);
__init[133] = (14008 as i32);
__init[134] = (14008 as i32);
__init[135] = (14008 as i32);
__init[136] = (14008 as i32);
__init[137] = (14008 as i32);
__init[138] = (14008 as i32);
__init[139] = (14008 as i32);
__init[140] = (14008 as i32);
__init[141] = (14008 as i32);
__init[142] = (14008 as i32);
__init[143] = (14008 as i32);
__init[144] = (14008 as i32);
__init[145] = (14008 as i32);
__init[146] = (14008 as i32);
__init[147] = (14008 as i32);
__init[148] = (14008 as i32);
__init[149] = (14008 as i32);
__init[150] = (14008 as i32);
__init[151] = (14008 as i32);
__init[152] = (14008 as i32);
__init[153] = (14008 as i32);
__init[154] = (14008 as i32);
__init[155] = (14008 as i32);
__init[156] = (14008 as i32);
__init[157] = (14008 as i32);
__init[158] = (14008 as i32);
__init[159] = (14008 as i32);
__init[160] = (14008 as i32);
__init[161] = (14008 as i32);
__init[162] = (14008 as i32);
__init[163] = (14008 as i32);
__init[164] = (14008 as i32);
__init[165] = (14008 as i32);
__init[166] = (14008 as i32);
__init[167] = (14008 as i32);
__init[168] = (14008 as i32);
__init[169] = (14008 as i32);
__init[170] = (14008 as i32);
__init[171] = (14008 as i32);
__init[172] = (14008 as i32);
__init[173] = (14008 as i32);
__init[174] = (14008 as i32);
__init[175] = (14008 as i32);
__init[176] = (14008 as i32);
__init[177] = (14008 as i32);
__init[178] = (14008 as i32);
__init[179] = (14008 as i32);
__init[180] = (14008 as i32);
__init[181] = (14008 as i32);
__init[182] = (14008 as i32);
__init[183] = (14008 as i32);
__init[184] = (14008 as i32);
__init[185] = (14008 as i32);
__init[186] = (14008 as i32);
__init[187] = (14008 as i32);
__init[188] = (14008 as i32);
__init[189] = (14008 as i32);
__init[190] = (14008 as i32);
__init[191] = (14008 as i32);
__init[192] = (14008 as i32);
__init[193] = (14008 as i32);
__init[194] = (14008 as i32);
__init[195] = (14008 as i32);
__init[196] = (14008 as i32);
__init[197] = (14008 as i32);
__init[198] = (14008 as i32);
__init[199] = (14008 as i32);
__init[200] = (14008 as i32);
__init[201] = (14008 as i32);
__init[202] = (14008 as i32);
__init[203] = (14008 as i32);
__init[204] = (14008 as i32);
__init[205] = (14008 as i32);
__init[206] = (14008 as i32);
__init[207] = (14008 as i32);
__init[208] = (14008 as i32);
__init[209] = (14008 as i32);
__init[210] = (14008 as i32);
__init[211] = (14008 as i32);
__init[212] = (14008 as i32);
__init[213] = (14008 as i32);
__init[214] = (14008 as i32);
__init[215] = (14008 as i32);
__init[216] = (14008 as i32);
__init[217] = (14008 as i32);
__init[218] = (14008 as i32);
__init[219] = (14008 as i32);
__init[220] = (14008 as i32);
__init[221] = (14008 as i32);
__init[222] = (14008 as i32);
__init[223] = (14008 as i32);
__init[224] = (14008 as i32);
__init[225] = (14008 as i32);
__init[226] = (14008 as i32);
__init[227] = (14008 as i32);
__init[228] = (14008 as i32);
__init[229] = (14008 as i32);
__init[230] = (14008 as i32);
__init[231] = (14008 as i32);
__init[232] = (14008 as i32);
__init[233] = (14008 as i32);
__init[234] = (14008 as i32);
__init[235] = (14008 as i32);
__init[236] = (14008 as i32);
__init[237] = (14008 as i32);
__init[238] = (14008 as i32);
__init[239] = (14008 as i32);
__init[240] = (14008 as i32);
__init[241] = (14008 as i32);
__init[242] = (14008 as i32);
__init[243] = (14008 as i32);
__init[244] = (14008 as i32);
__init[245] = (14008 as i32);
__init[246] = (14008 as i32);
__init[247] = (14008 as i32);
__init[248] = (14008 as i32);
__init[249] = (14008 as i32);
__init[250] = (14008 as i32);
__init[251] = (14008 as i32);
__init[252] = (14008 as i32);
__init[253] = (14008 as i32);
__init[254] = (14008 as i32);
__init[255] = (14008 as i32);
__init[256] = (14008 as i32);
__init[257] = (14008 as i32);
__init[258] = (14008 as i32);
__init[259] = (14008 as i32);
__init[260] = (14008 as i32);
__init[261] = (14008 as i32);
__init[262] = (14008 as i32);
__init[263] = (14008 as i32);
__init[264] = (14008 as i32);
__init[265] = (14008 as i32);
__init[266] = (14008 as i32);
__init[267] = (14008 as i32);
__init[268] = (14008 as i32);
__init[269] = (14008 as i32);
__init[270] = (14008 as i32);
__init[271] = (14008 as i32);
__init[272] = (14008 as i32);
__init[273] = (14008 as i32);
__init[274] = (14008 as i32);
__init[275] = (14008 as i32);
__init[276] = (14008 as i32);
__init[277] = (14008 as i32);
__init[278] = (14008 as i32);
__init[279] = (14008 as i32);
__init[280] = (14008 as i32);
__init[281] = (14008 as i32);
__init[282] = (14008 as i32);
__init[283] = (14008 as i32);
__init[284] = (14008 as i32);
__init[285] = (14008 as i32);
__init[286] = (14008 as i32);
__init[287] = (14008 as i32);
__init[288] = (14008 as i32);
__init[289] = (14008 as i32);
__init[290] = (14008 as i32);
__init[291] = (14008 as i32);
__init[292] = (14008 as i32);
__init[293] = (14008 as i32);
__init[294] = (14008 as i32);
__init[295] = (14008 as i32);
__init[296] = (14008 as i32);
__init[297] = (14008 as i32);
__init[298] = (14008 as i32);
__init[299] = (14008 as i32);
__init[300] = (14008 as i32);
__init[301] = (14008 as i32);
__init[302] = (14008 as i32);
__init[303] = (14008 as i32);
__init[304] = (14008 as i32);
__init[305] = (14008 as i32);
__init[306] = (14008 as i32);
__init[307] = (14008 as i32);
__init[308] = (14008 as i32);
__init[309] = (14008 as i32);
__init[310] = (14008 as i32);
__init[311] = (14008 as i32);
__init[312] = (14008 as i32);
__init[313] = (14008 as i32);
__init[314] = (14008 as i32);
__init[315] = (14008 as i32);
__init[316] = (14008 as i32);
__init[317] = (14008 as i32);
__init[318] = (14008 as i32);
__init[319] = (14008 as i32);
__init[320] = (14008 as i32);
__init[321] = (14008 as i32);
__init[322] = (14008 as i32);
__init[323] = (14008 as i32);
__init[324] = (14008 as i32);
__init[325] = (14008 as i32);
__init[326] = (14008 as i32);
__init[327] = (14008 as i32);
__init[328] = (14008 as i32);
__init[329] = (14008 as i32);
__init[330] = (14008 as i32);
__init[331] = (14008 as i32);
__init[332] = (14008 as i32);
__init[333] = (14008 as i32);
__init[334] = (14008 as i32);
__init[335] = (14008 as i32);
__init[336] = (14008 as i32);
__init[337] = (14008 as i32);
__init[338] = (14008 as i32);
__init[339] = (14008 as i32);
__init[340] = (14008 as i32);
__init[341] = (14008 as i32);
__init[342] = (14008 as i32);
__init[343] = (14008 as i32);
__init[344] = (14008 as i32);
__init[345] = (14008 as i32);
__init[346] = (14008 as i32);
__init[347] = (14008 as i32);
__init[348] = (14008 as i32);
__init[349] = (14008 as i32);
__init[350] = (14008 as i32);
__init[351] = (14008 as i32);
__init[352] = (14008 as i32);
__init[353] = (14008 as i32);
__init[354] = (14008 as i32);
__init[355] = (14008 as i32);
__init[356] = (14008 as i32);
__init[357] = (14008 as i32);
__init[358] = (14008 as i32);
__init[359] = (14008 as i32);
__init[360] = (14008 as i32);
__init[361] = (14008 as i32);
__init[362] = (14008 as i32);
__init[363] = (14008 as i32);
__init[364] = (14008 as i32);
__init[365] = (14008 as i32);
__init[366] = (14008 as i32);
__init[367] = (14008 as i32);
__init[368] = (14008 as i32);
__init[369] = (14008 as i32);
__init[370] = (14008 as i32);
__init[371] = (14008 as i32);
__init[372] = (14008 as i32);
__init[373] = (14008 as i32);
__init[374] = (14008 as i32);
__init[375] = (14008 as i32);
__init[376] = (14008 as i32);
__init[377] = (14008 as i32);
__init[378] = (14008 as i32);
__init[379] = (14008 as i32);
__init[380] = (14008 as i32);
__init[381] = (14008 as i32);
__init[382] = (14008 as i32);
__init[383] = (14008 as i32);
__init[384] = (14008 as i32);
__init[385] = (14008 as i32);
__init[386] = (14008 as i32);
__init[387] = (14008 as i32);
__init[388] = (14008 as i32);
__init[389] = (14008 as i32);
__init[390] = (14008 as i32);
__init[391] = (14008 as i32);
__init[392] = (14008 as i32);
__init[393] = (14008 as i32);
__init[394] = (14008 as i32);
__init[395] = (14008 as i32);
__init[396] = (14008 as i32);
__init[397] = (14008 as i32);
__init[398] = (14008 as i32);
__init[399] = (14008 as i32);
__init[400] = (14008 as i32);
__init[401] = (14008 as i32);
__init[402] = (14008 as i32);
__init[403] = (14008 as i32);
__init[404] = (14008 as i32);
__init[405] = (14008 as i32);
__init[406] = (14008 as i32);
__init[407] = (14008 as i32);
__init[408] = (14008 as i32);
__init[409] = (14008 as i32);
__init[410] = (14008 as i32);
__init[411] = (14008 as i32);
__init[412] = (14008 as i32);
__init[413] = (14008 as i32);
__init[414] = (14008 as i32);
__init[415] = (14008 as i32);
__init[416] = (14008 as i32);
__init[417] = (14008 as i32);
__init[418] = (14008 as i32);
__init[419] = (14008 as i32);
__init[420] = (14008 as i32);
__init[421] = (14008 as i32);
__init[422] = (14008 as i32);
__init[423] = (14008 as i32);
__init[424] = (14008 as i32);
__init[425] = (14008 as i32);
__init[426] = (14008 as i32);
__init[427] = (14008 as i32);
__init[428] = (14008 as i32);
__init[429] = (14008 as i32);
__init[430] = (14008 as i32);
__init[431] = (14008 as i32);
__init[432] = (14008 as i32);
__init[433] = (14008 as i32);
__init[434] = (14008 as i32);
__init[435] = (14008 as i32);
__init[436] = (14008 as i32);
__init[437] = (14008 as i32);
__init[438] = (14008 as i32);
__init[439] = (14008 as i32);
__init[440] = (14008 as i32);
__init[441] = (14008 as i32);
__init[442] = (14008 as i32);
__init[443] = (14008 as i32);
__init[444] = (14008 as i32);
__init[445] = (14008 as i32);
__init[446] = (14008 as i32);
__init[447] = (14008 as i32);
__init[448] = (14008 as i32);
__init[449] = (14008 as i32);
__init[450] = (14008 as i32);
__init[451] = (14008 as i32);
__init[452] = (14008 as i32);
__init[453] = (14008 as i32);
__init[454] = (14008 as i32);
__init[455] = (14008 as i32);
__init[456] = (14008 as i32);
__init[457] = (14008 as i32);
__init[458] = (14008 as i32);
__init[459] = (14008 as i32);
__init[460] = (14008 as i32);
__init[461] = (14008 as i32);
__init[462] = (14008 as i32);
__init[463] = (14008 as i32);
__init[464] = (14008 as i32);
__init[465] = (14008 as i32);
__init[466] = (14008 as i32);
__init[467] = (14008 as i32);
__init[468] = (14008 as i32);
__init[469] = (14008 as i32);
__init[470] = (14008 as i32);
__init[471] = (14008 as i32);
__init[472] = (14008 as i32);
__init[473] = (14008 as i32);
__init[474] = (14008 as i32);
__init[475] = (14008 as i32);
__init[476] = (14008 as i32);
__init[477] = (14008 as i32);
__init[478] = (14008 as i32);
__init[479] = (14008 as i32);
__init[480] = (14008 as i32);
__init[481] = (14008 as i32);
__init[482] = (14008 as i32);
__init[483] = (14008 as i32);
__init[484] = (14008 as i32);
__init[485] = (14008 as i32);
__init[486] = (14008 as i32);
__init[487] = (14008 as i32);
__init[488] = (14008 as i32);
__init[489] = (14008 as i32);
__init[490] = (14008 as i32);
__init[491] = (14008 as i32);
__init[492] = (14008 as i32);
__init[493] = (14008 as i32);
__init[494] = (14008 as i32);
__init[495] = (14008 as i32);
__init[496] = (14008 as i32);
__init[497] = (14008 as i32);
__init[498] = (14008 as i32);
__init[499] = (14008 as i32);
__init[500] = (14008 as i32);
__init[501] = (14008 as i32);
__init[502] = (14008 as i32);
__init[503] = (14008 as i32);
__init[504] = (14008 as i32);
__init[505] = (14008 as i32);
__init[506] = (14008 as i32);
__init[507] = (14008 as i32);
__init[508] = (14008 as i32);
__init[509] = (14008 as i32);
__init[510] = (14008 as i32);
__init[511] = (14008 as i32);
__init[512] = (14008 as i32);
__init[513] = (14008 as i32);
__init[514] = (14008 as i32);
__init[515] = (14008 as i32);
__init[516] = (14008 as i32);
__init[517] = (14008 as i32);
__init[518] = (14008 as i32);
__init[519] = (14008 as i32);
__init[520] = (14008 as i32);
__init[521] = (14008 as i32);
__init[522] = (14008 as i32);
__init[523] = (14008 as i32);
__init[524] = (14008 as i32);
__init[525] = (14008 as i32);
__init[526] = (14008 as i32);
__init[527] = (14008 as i32);
__init[528] = (14008 as i32);
__init[529] = (14008 as i32);
__init[530] = (14008 as i32);
__init[531] = (14008 as i32);
__init[532] = (14008 as i32);
__init[533] = (14008 as i32);
__init[534] = (14008 as i32);
__init[535] = (14008 as i32);
__init[536] = (14008 as i32);
__init[537] = (14008 as i32);
__init[538] = (14008 as i32);
__init[539] = (14008 as i32);
__init[540] = (14008 as i32);
__init[541] = (14008 as i32);
__init[542] = (14008 as i32);
__init[543] = (14008 as i32);
__init[544] = (14008 as i32);
__init[545] = (14008 as i32);
__init[546] = (14008 as i32);
__init[547] = (14008 as i32);
__init[548] = (14008 as i32);
__init[549] = (14008 as i32);
__init[550] = (14008 as i32);
__init[551] = (14008 as i32);
__init[552] = (14008 as i32);
__init[553] = (14008 as i32);
__init[554] = (14008 as i32);
__init[555] = (14008 as i32);
__init[556] = (14008 as i32);
__init[557] = (14008 as i32);
__init[558] = (14008 as i32);
__init[559] = (14008 as i32);
__init[560] = (14008 as i32);
__init[561] = (14008 as i32);
__init[562] = (14008 as i32);
__init[563] = (14008 as i32);
__init[564] = (14008 as i32);
__init[565] = (14008 as i32);
__init[566] = (14008 as i32);
__init[567] = (14008 as i32);
__init[568] = (14008 as i32);
__init[569] = (14008 as i32);
__init[570] = (14008 as i32);
__init[571] = (14008 as i32);
__init[572] = (14008 as i32);
__init[573] = (14008 as i32);
__init[574] = (14008 as i32);
__init[575] = (14008 as i32);
__init[576] = (14008 as i32);
__init[577] = (14008 as i32);
__init[578] = (14008 as i32);
__init[579] = (14008 as i32);
__init[580] = (14008 as i32);
__init[581] = (14008 as i32);
__init[582] = (14008 as i32);
__init[583] = (14008 as i32);
__init[584] = (14008 as i32);
__init[585] = (14008 as i32);
__init[586] = (14008 as i32);
__init[587] = (14008 as i32);
__init[588] = (14008 as i32);
__init[589] = (14008 as i32);
__init[590] = (14008 as i32);
__init[591] = (14008 as i32);
__init[592] = (14008 as i32);
__init[593] = (14008 as i32);
__init[594] = (14008 as i32);
__init[595] = (14008 as i32);
__init[596] = (14008 as i32);
__init[597] = (14008 as i32);
__init[598] = (14008 as i32);
__init[599] = (14008 as i32);
__init[600] = (14008 as i32);
__init[601] = (14008 as i32);
__init[602] = (14008 as i32);
__init[603] = (14008 as i32);
__init[604] = (14008 as i32);
__init[605] = (14008 as i32);
__init[606] = (14008 as i32);
__init[607] = (14008 as i32);
__init[608] = (14008 as i32);
__init[609] = (14008 as i32);
__init[610] = (14008 as i32);
__init[611] = (14008 as i32);
__init[612] = (14008 as i32);
__init[613] = (14008 as i32);
__init[614] = (14008 as i32);
__init[615] = (14008 as i32);
__init[616] = (14008 as i32);
__init[617] = (14008 as i32);
__init[618] = (14008 as i32);
__init[619] = (14008 as i32);
__init[620] = (14008 as i32);
__init[621] = (14008 as i32);
__init[622] = (14008 as i32);
__init[623] = (14008 as i32);
__init[624] = (14008 as i32);
__init[625] = (14008 as i32);
__init[626] = (14008 as i32);
__init[627] = (14008 as i32);
__init[628] = (14008 as i32);
__init[629] = (14008 as i32);
__init[630] = (14008 as i32);
__init[631] = (14008 as i32);
__init[632] = (14008 as i32);
__init[633] = (14008 as i32);
__init[634] = (14008 as i32);
__init[635] = (14008 as i32);
__init[636] = (14008 as i32);
__init[637] = (14008 as i32);
__init[638] = (14008 as i32);
__init[639] = (14008 as i32);
__init[640] = (14008 as i32);
__init[641] = (14008 as i32);
__init[642] = (14008 as i32);
__init[643] = (14008 as i32);
__init[644] = (14008 as i32);
__init[645] = (14008 as i32);
__init[646] = (14008 as i32);
__init[647] = (14008 as i32);
__init } };
    pub static mut X_Channel: u32 = (((18 as i32)) as u32);
    pub static mut Y_Channel: u32 = (((36 as i32)) as u32);
    pub static mut PS_Config_Lmt_Short_Rawdata_N: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = (10000 as i32);
__init[1] = (10000 as i32);
__init[2] = (10000 as i32);
__init[3] = (10000 as i32);
__init[4] = (10000 as i32);
__init[5] = (10000 as i32);
__init[6] = (10000 as i32);
__init[7] = (10000 as i32);
__init[8] = (10000 as i32);
__init[9] = (10000 as i32);
__init[10] = (10000 as i32);
__init[11] = (10000 as i32);
__init[12] = (10000 as i32);
__init[13] = (10000 as i32);
__init[14] = (10000 as i32);
__init[15] = (10000 as i32);
__init[16] = (10000 as i32);
__init[17] = (10000 as i32);
__init[18] = (10000 as i32);
__init[19] = (10000 as i32);
__init[20] = (10000 as i32);
__init[21] = (10000 as i32);
__init[22] = (10000 as i32);
__init[23] = (10000 as i32);
__init[24] = (10000 as i32);
__init[25] = (10000 as i32);
__init[26] = (10000 as i32);
__init[27] = (10000 as i32);
__init[28] = (10000 as i32);
__init[29] = (10000 as i32);
__init[30] = (10000 as i32);
__init[31] = (10000 as i32);
__init[32] = (10000 as i32);
__init[33] = (10000 as i32);
__init[34] = (10000 as i32);
__init[35] = (10000 as i32);
__init[36] = (10000 as i32);
__init[37] = (10000 as i32);
__init[38] = (10000 as i32);
__init[39] = (10000 as i32);
__init[40] = (10000 as i32);
__init[41] = (10000 as i32);
__init[42] = (10000 as i32);
__init[43] = (10000 as i32);
__init[44] = (10000 as i32);
__init[45] = (10000 as i32);
__init[46] = (10000 as i32);
__init[47] = (10000 as i32);
__init[48] = (10000 as i32);
__init[49] = (10000 as i32);
__init[50] = (10000 as i32);
__init[51] = (10000 as i32);
__init[52] = (10000 as i32);
__init[53] = (10000 as i32);
__init[54] = (10000 as i32);
__init[55] = (10000 as i32);
__init[56] = (10000 as i32);
__init[57] = (10000 as i32);
__init[58] = (10000 as i32);
__init[59] = (10000 as i32);
__init[60] = (10000 as i32);
__init[61] = (10000 as i32);
__init[62] = (10000 as i32);
__init[63] = (10000 as i32);
__init[64] = (10000 as i32);
__init[65] = (10000 as i32);
__init[66] = (10000 as i32);
__init[67] = (10000 as i32);
__init[68] = (10000 as i32);
__init[69] = (10000 as i32);
__init[70] = (10000 as i32);
__init[71] = (10000 as i32);
__init[72] = (10000 as i32);
__init[73] = (10000 as i32);
__init[74] = (10000 as i32);
__init[75] = (10000 as i32);
__init[76] = (10000 as i32);
__init[77] = (10000 as i32);
__init[78] = (10000 as i32);
__init[79] = (10000 as i32);
__init[80] = (10000 as i32);
__init[81] = (10000 as i32);
__init[82] = (10000 as i32);
__init[83] = (10000 as i32);
__init[84] = (10000 as i32);
__init[85] = (10000 as i32);
__init[86] = (10000 as i32);
__init[87] = (10000 as i32);
__init[88] = (10000 as i32);
__init[89] = (10000 as i32);
__init[90] = (10000 as i32);
__init[91] = (10000 as i32);
__init[92] = (10000 as i32);
__init[93] = (10000 as i32);
__init[94] = (10000 as i32);
__init[95] = (10000 as i32);
__init[96] = (10000 as i32);
__init[97] = (10000 as i32);
__init[98] = (10000 as i32);
__init[99] = (10000 as i32);
__init[100] = (10000 as i32);
__init[101] = (10000 as i32);
__init[102] = (10000 as i32);
__init[103] = (10000 as i32);
__init[104] = (10000 as i32);
__init[105] = (10000 as i32);
__init[106] = (10000 as i32);
__init[107] = (10000 as i32);
__init[108] = (10000 as i32);
__init[109] = (10000 as i32);
__init[110] = (10000 as i32);
__init[111] = (10000 as i32);
__init[112] = (10000 as i32);
__init[113] = (10000 as i32);
__init[114] = (10000 as i32);
__init[115] = (10000 as i32);
__init[116] = (10000 as i32);
__init[117] = (10000 as i32);
__init[118] = (10000 as i32);
__init[119] = (10000 as i32);
__init[120] = (10000 as i32);
__init[121] = (10000 as i32);
__init[122] = (10000 as i32);
__init[123] = (10000 as i32);
__init[124] = (10000 as i32);
__init[125] = (10000 as i32);
__init[126] = (10000 as i32);
__init[127] = (10000 as i32);
__init[128] = (10000 as i32);
__init[129] = (10000 as i32);
__init[130] = (10000 as i32);
__init[131] = (10000 as i32);
__init[132] = (10000 as i32);
__init[133] = (10000 as i32);
__init[134] = (10000 as i32);
__init[135] = (10000 as i32);
__init[136] = (10000 as i32);
__init[137] = (10000 as i32);
__init[138] = (10000 as i32);
__init[139] = (10000 as i32);
__init[140] = (10000 as i32);
__init[141] = (10000 as i32);
__init[142] = (10000 as i32);
__init[143] = (10000 as i32);
__init[144] = (10000 as i32);
__init[145] = (10000 as i32);
__init[146] = (10000 as i32);
__init[147] = (10000 as i32);
__init[148] = (10000 as i32);
__init[149] = (10000 as i32);
__init[150] = (10000 as i32);
__init[151] = (10000 as i32);
__init[152] = (10000 as i32);
__init[153] = (10000 as i32);
__init[154] = (10000 as i32);
__init[155] = (10000 as i32);
__init[156] = (10000 as i32);
__init[157] = (10000 as i32);
__init[158] = (10000 as i32);
__init[159] = (10000 as i32);
__init[160] = (10000 as i32);
__init[161] = (10000 as i32);
__init[162] = (10000 as i32);
__init[163] = (10000 as i32);
__init[164] = (10000 as i32);
__init[165] = (10000 as i32);
__init[166] = (10000 as i32);
__init[167] = (10000 as i32);
__init[168] = (10000 as i32);
__init[169] = (10000 as i32);
__init[170] = (10000 as i32);
__init[171] = (10000 as i32);
__init[172] = (10000 as i32);
__init[173] = (10000 as i32);
__init[174] = (10000 as i32);
__init[175] = (10000 as i32);
__init[176] = (10000 as i32);
__init[177] = (10000 as i32);
__init[178] = (10000 as i32);
__init[179] = (10000 as i32);
__init[180] = (10000 as i32);
__init[181] = (10000 as i32);
__init[182] = (10000 as i32);
__init[183] = (10000 as i32);
__init[184] = (10000 as i32);
__init[185] = (10000 as i32);
__init[186] = (10000 as i32);
__init[187] = (10000 as i32);
__init[188] = (10000 as i32);
__init[189] = (10000 as i32);
__init[190] = (10000 as i32);
__init[191] = (10000 as i32);
__init[192] = (10000 as i32);
__init[193] = (10000 as i32);
__init[194] = (10000 as i32);
__init[195] = (10000 as i32);
__init[196] = (10000 as i32);
__init[197] = (10000 as i32);
__init[198] = (10000 as i32);
__init[199] = (10000 as i32);
__init[200] = (10000 as i32);
__init[201] = (10000 as i32);
__init[202] = (10000 as i32);
__init[203] = (10000 as i32);
__init[204] = (10000 as i32);
__init[205] = (10000 as i32);
__init[206] = (10000 as i32);
__init[207] = (10000 as i32);
__init[208] = (10000 as i32);
__init[209] = (10000 as i32);
__init[210] = (10000 as i32);
__init[211] = (10000 as i32);
__init[212] = (10000 as i32);
__init[213] = (10000 as i32);
__init[214] = (10000 as i32);
__init[215] = (10000 as i32);
__init[216] = (10000 as i32);
__init[217] = (10000 as i32);
__init[218] = (10000 as i32);
__init[219] = (10000 as i32);
__init[220] = (10000 as i32);
__init[221] = (10000 as i32);
__init[222] = (10000 as i32);
__init[223] = (10000 as i32);
__init[224] = (10000 as i32);
__init[225] = (10000 as i32);
__init[226] = (10000 as i32);
__init[227] = (10000 as i32);
__init[228] = (10000 as i32);
__init[229] = (10000 as i32);
__init[230] = (10000 as i32);
__init[231] = (10000 as i32);
__init[232] = (10000 as i32);
__init[233] = (10000 as i32);
__init[234] = (10000 as i32);
__init[235] = (10000 as i32);
__init[236] = (10000 as i32);
__init[237] = (10000 as i32);
__init[238] = (10000 as i32);
__init[239] = (10000 as i32);
__init[240] = (10000 as i32);
__init[241] = (10000 as i32);
__init[242] = (10000 as i32);
__init[243] = (10000 as i32);
__init[244] = (10000 as i32);
__init[245] = (10000 as i32);
__init[246] = (10000 as i32);
__init[247] = (10000 as i32);
__init[248] = (10000 as i32);
__init[249] = (10000 as i32);
__init[250] = (10000 as i32);
__init[251] = (10000 as i32);
__init[252] = (10000 as i32);
__init[253] = (10000 as i32);
__init[254] = (10000 as i32);
__init[255] = (10000 as i32);
__init[256] = (10000 as i32);
__init[257] = (10000 as i32);
__init[258] = (10000 as i32);
__init[259] = (10000 as i32);
__init[260] = (10000 as i32);
__init[261] = (10000 as i32);
__init[262] = (10000 as i32);
__init[263] = (10000 as i32);
__init[264] = (10000 as i32);
__init[265] = (10000 as i32);
__init[266] = (10000 as i32);
__init[267] = (10000 as i32);
__init[268] = (10000 as i32);
__init[269] = (10000 as i32);
__init[270] = (10000 as i32);
__init[271] = (10000 as i32);
__init[272] = (10000 as i32);
__init[273] = (10000 as i32);
__init[274] = (10000 as i32);
__init[275] = (10000 as i32);
__init[276] = (10000 as i32);
__init[277] = (10000 as i32);
__init[278] = (10000 as i32);
__init[279] = (10000 as i32);
__init[280] = (10000 as i32);
__init[281] = (10000 as i32);
__init[282] = (10000 as i32);
__init[283] = (10000 as i32);
__init[284] = (10000 as i32);
__init[285] = (10000 as i32);
__init[286] = (10000 as i32);
__init[287] = (10000 as i32);
__init[288] = (10000 as i32);
__init[289] = (10000 as i32);
__init[290] = (10000 as i32);
__init[291] = (10000 as i32);
__init[292] = (10000 as i32);
__init[293] = (10000 as i32);
__init[294] = (10000 as i32);
__init[295] = (10000 as i32);
__init[296] = (10000 as i32);
__init[297] = (10000 as i32);
__init[298] = (10000 as i32);
__init[299] = (10000 as i32);
__init[300] = (10000 as i32);
__init[301] = (10000 as i32);
__init[302] = (10000 as i32);
__init[303] = (10000 as i32);
__init[304] = (10000 as i32);
__init[305] = (10000 as i32);
__init[306] = (10000 as i32);
__init[307] = (10000 as i32);
__init[308] = (10000 as i32);
__init[309] = (10000 as i32);
__init[310] = (10000 as i32);
__init[311] = (10000 as i32);
__init[312] = (10000 as i32);
__init[313] = (10000 as i32);
__init[314] = (10000 as i32);
__init[315] = (10000 as i32);
__init[316] = (10000 as i32);
__init[317] = (10000 as i32);
__init[318] = (10000 as i32);
__init[319] = (10000 as i32);
__init[320] = (10000 as i32);
__init[321] = (10000 as i32);
__init[322] = (10000 as i32);
__init[323] = (10000 as i32);
__init[324] = (10000 as i32);
__init[325] = (10000 as i32);
__init[326] = (10000 as i32);
__init[327] = (10000 as i32);
__init[328] = (10000 as i32);
__init[329] = (10000 as i32);
__init[330] = (10000 as i32);
__init[331] = (10000 as i32);
__init[332] = (10000 as i32);
__init[333] = (10000 as i32);
__init[334] = (10000 as i32);
__init[335] = (10000 as i32);
__init[336] = (10000 as i32);
__init[337] = (10000 as i32);
__init[338] = (10000 as i32);
__init[339] = (10000 as i32);
__init[340] = (10000 as i32);
__init[341] = (10000 as i32);
__init[342] = (10000 as i32);
__init[343] = (10000 as i32);
__init[344] = (10000 as i32);
__init[345] = (10000 as i32);
__init[346] = (10000 as i32);
__init[347] = (10000 as i32);
__init[348] = (10000 as i32);
__init[349] = (10000 as i32);
__init[350] = (10000 as i32);
__init[351] = (10000 as i32);
__init[352] = (10000 as i32);
__init[353] = (10000 as i32);
__init[354] = (10000 as i32);
__init[355] = (10000 as i32);
__init[356] = (10000 as i32);
__init[357] = (10000 as i32);
__init[358] = (10000 as i32);
__init[359] = (10000 as i32);
__init[360] = (10000 as i32);
__init[361] = (10000 as i32);
__init[362] = (10000 as i32);
__init[363] = (10000 as i32);
__init[364] = (10000 as i32);
__init[365] = (10000 as i32);
__init[366] = (10000 as i32);
__init[367] = (10000 as i32);
__init[368] = (10000 as i32);
__init[369] = (10000 as i32);
__init[370] = (10000 as i32);
__init[371] = (10000 as i32);
__init[372] = (10000 as i32);
__init[373] = (10000 as i32);
__init[374] = (10000 as i32);
__init[375] = (10000 as i32);
__init[376] = (10000 as i32);
__init[377] = (10000 as i32);
__init[378] = (10000 as i32);
__init[379] = (10000 as i32);
__init[380] = (10000 as i32);
__init[381] = (10000 as i32);
__init[382] = (10000 as i32);
__init[383] = (10000 as i32);
__init[384] = (10000 as i32);
__init[385] = (10000 as i32);
__init[386] = (10000 as i32);
__init[387] = (10000 as i32);
__init[388] = (10000 as i32);
__init[389] = (10000 as i32);
__init[390] = (10000 as i32);
__init[391] = (10000 as i32);
__init[392] = (10000 as i32);
__init[393] = (10000 as i32);
__init[394] = (10000 as i32);
__init[395] = (10000 as i32);
__init[396] = (10000 as i32);
__init[397] = (10000 as i32);
__init[398] = (10000 as i32);
__init[399] = (10000 as i32);
__init[400] = (10000 as i32);
__init[401] = (10000 as i32);
__init[402] = (10000 as i32);
__init[403] = (10000 as i32);
__init[404] = (10000 as i32);
__init[405] = (10000 as i32);
__init[406] = (10000 as i32);
__init[407] = (10000 as i32);
__init[408] = (10000 as i32);
__init[409] = (10000 as i32);
__init[410] = (10000 as i32);
__init[411] = (10000 as i32);
__init[412] = (10000 as i32);
__init[413] = (10000 as i32);
__init[414] = (10000 as i32);
__init[415] = (10000 as i32);
__init[416] = (10000 as i32);
__init[417] = (10000 as i32);
__init[418] = (10000 as i32);
__init[419] = (10000 as i32);
__init[420] = (10000 as i32);
__init[421] = (10000 as i32);
__init[422] = (10000 as i32);
__init[423] = (10000 as i32);
__init[424] = (10000 as i32);
__init[425] = (10000 as i32);
__init[426] = (10000 as i32);
__init[427] = (10000 as i32);
__init[428] = (10000 as i32);
__init[429] = (10000 as i32);
__init[430] = (10000 as i32);
__init[431] = (10000 as i32);
__init[432] = (10000 as i32);
__init[433] = (10000 as i32);
__init[434] = (10000 as i32);
__init[435] = (10000 as i32);
__init[436] = (10000 as i32);
__init[437] = (10000 as i32);
__init[438] = (10000 as i32);
__init[439] = (10000 as i32);
__init[440] = (10000 as i32);
__init[441] = (10000 as i32);
__init[442] = (10000 as i32);
__init[443] = (10000 as i32);
__init[444] = (10000 as i32);
__init[445] = (10000 as i32);
__init[446] = (10000 as i32);
__init[447] = (10000 as i32);
__init[448] = (10000 as i32);
__init[449] = (10000 as i32);
__init[450] = (10000 as i32);
__init[451] = (10000 as i32);
__init[452] = (10000 as i32);
__init[453] = (10000 as i32);
__init[454] = (10000 as i32);
__init[455] = (10000 as i32);
__init[456] = (10000 as i32);
__init[457] = (10000 as i32);
__init[458] = (10000 as i32);
__init[459] = (10000 as i32);
__init[460] = (10000 as i32);
__init[461] = (10000 as i32);
__init[462] = (10000 as i32);
__init[463] = (10000 as i32);
__init[464] = (10000 as i32);
__init[465] = (10000 as i32);
__init[466] = (10000 as i32);
__init[467] = (10000 as i32);
__init[468] = (10000 as i32);
__init[469] = (10000 as i32);
__init[470] = (10000 as i32);
__init[471] = (10000 as i32);
__init[472] = (10000 as i32);
__init[473] = (10000 as i32);
__init[474] = (10000 as i32);
__init[475] = (10000 as i32);
__init[476] = (10000 as i32);
__init[477] = (10000 as i32);
__init[478] = (10000 as i32);
__init[479] = (10000 as i32);
__init[480] = (10000 as i32);
__init[481] = (10000 as i32);
__init[482] = (10000 as i32);
__init[483] = (10000 as i32);
__init[484] = (10000 as i32);
__init[485] = (10000 as i32);
__init[486] = (10000 as i32);
__init[487] = (10000 as i32);
__init[488] = (10000 as i32);
__init[489] = (10000 as i32);
__init[490] = (10000 as i32);
__init[491] = (10000 as i32);
__init[492] = (10000 as i32);
__init[493] = (10000 as i32);
__init[494] = (10000 as i32);
__init[495] = (10000 as i32);
__init[496] = (10000 as i32);
__init[497] = (10000 as i32);
__init[498] = (10000 as i32);
__init[499] = (10000 as i32);
__init[500] = (10000 as i32);
__init[501] = (10000 as i32);
__init[502] = (10000 as i32);
__init[503] = (10000 as i32);
__init[504] = (10000 as i32);
__init[505] = (10000 as i32);
__init[506] = (10000 as i32);
__init[507] = (10000 as i32);
__init[508] = (10000 as i32);
__init[509] = (10000 as i32);
__init[510] = (10000 as i32);
__init[511] = (10000 as i32);
__init[512] = (10000 as i32);
__init[513] = (10000 as i32);
__init[514] = (10000 as i32);
__init[515] = (10000 as i32);
__init[516] = (10000 as i32);
__init[517] = (10000 as i32);
__init[518] = (10000 as i32);
__init[519] = (10000 as i32);
__init[520] = (10000 as i32);
__init[521] = (10000 as i32);
__init[522] = (10000 as i32);
__init[523] = (10000 as i32);
__init[524] = (10000 as i32);
__init[525] = (10000 as i32);
__init[526] = (10000 as i32);
__init[527] = (10000 as i32);
__init[528] = (10000 as i32);
__init[529] = (10000 as i32);
__init[530] = (10000 as i32);
__init[531] = (10000 as i32);
__init[532] = (10000 as i32);
__init[533] = (10000 as i32);
__init[534] = (10000 as i32);
__init[535] = (10000 as i32);
__init[536] = (10000 as i32);
__init[537] = (10000 as i32);
__init[538] = (10000 as i32);
__init[539] = (10000 as i32);
__init[540] = (10000 as i32);
__init[541] = (10000 as i32);
__init[542] = (10000 as i32);
__init[543] = (10000 as i32);
__init[544] = (10000 as i32);
__init[545] = (10000 as i32);
__init[546] = (10000 as i32);
__init[547] = (10000 as i32);
__init[548] = (10000 as i32);
__init[549] = (10000 as i32);
__init[550] = (10000 as i32);
__init[551] = (10000 as i32);
__init[552] = (10000 as i32);
__init[553] = (10000 as i32);
__init[554] = (10000 as i32);
__init[555] = (10000 as i32);
__init[556] = (10000 as i32);
__init[557] = (10000 as i32);
__init[558] = (10000 as i32);
__init[559] = (10000 as i32);
__init[560] = (10000 as i32);
__init[561] = (10000 as i32);
__init[562] = (10000 as i32);
__init[563] = (10000 as i32);
__init[564] = (10000 as i32);
__init[565] = (10000 as i32);
__init[566] = (10000 as i32);
__init[567] = (10000 as i32);
__init[568] = (10000 as i32);
__init[569] = (10000 as i32);
__init[570] = (10000 as i32);
__init[571] = (10000 as i32);
__init[572] = (10000 as i32);
__init[573] = (10000 as i32);
__init[574] = (10000 as i32);
__init[575] = (10000 as i32);
__init[576] = (10000 as i32);
__init[577] = (10000 as i32);
__init[578] = (10000 as i32);
__init[579] = (10000 as i32);
__init[580] = (10000 as i32);
__init[581] = (10000 as i32);
__init[582] = (10000 as i32);
__init[583] = (10000 as i32);
__init[584] = (10000 as i32);
__init[585] = (10000 as i32);
__init[586] = (10000 as i32);
__init[587] = (10000 as i32);
__init[588] = (10000 as i32);
__init[589] = (10000 as i32);
__init[590] = (10000 as i32);
__init[591] = (10000 as i32);
__init[592] = (10000 as i32);
__init[593] = (10000 as i32);
__init[594] = (10000 as i32);
__init[595] = (10000 as i32);
__init[596] = (10000 as i32);
__init[597] = (10000 as i32);
__init[598] = (10000 as i32);
__init[599] = (10000 as i32);
__init[600] = (10000 as i32);
__init[601] = (10000 as i32);
__init[602] = (10000 as i32);
__init[603] = (10000 as i32);
__init[604] = (10000 as i32);
__init[605] = (10000 as i32);
__init[606] = (10000 as i32);
__init[607] = (10000 as i32);
__init[608] = (10000 as i32);
__init[609] = (10000 as i32);
__init[610] = (10000 as i32);
__init[611] = (10000 as i32);
__init[612] = (10000 as i32);
__init[613] = (10000 as i32);
__init[614] = (10000 as i32);
__init[615] = (10000 as i32);
__init[616] = (10000 as i32);
__init[617] = (10000 as i32);
__init[618] = (10000 as i32);
__init[619] = (10000 as i32);
__init[620] = (10000 as i32);
__init[621] = (10000 as i32);
__init[622] = (10000 as i32);
__init[623] = (10000 as i32);
__init[624] = (10000 as i32);
__init[625] = (10000 as i32);
__init[626] = (10000 as i32);
__init[627] = (10000 as i32);
__init[628] = (10000 as i32);
__init[629] = (10000 as i32);
__init[630] = (10000 as i32);
__init[631] = (10000 as i32);
__init[632] = (10000 as i32);
__init[633] = (10000 as i32);
__init[634] = (10000 as i32);
__init[635] = (10000 as i32);
__init[636] = (10000 as i32);
__init[637] = (10000 as i32);
__init[638] = (10000 as i32);
__init[639] = (10000 as i32);
__init[640] = (10000 as i32);
__init[641] = (10000 as i32);
__init[642] = (10000 as i32);
__init[643] = (10000 as i32);
__init[644] = (10000 as i32);
__init[645] = (10000 as i32);
__init[646] = (10000 as i32);
__init[647] = (10000 as i32);
__init } };
    pub static mut PS_Config_Lmt_Open_Rawdata_P: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = (5120 as i32);
__init[1] = (5120 as i32);
__init[2] = (5120 as i32);
__init[3] = (5120 as i32);
__init[4] = (5120 as i32);
__init[5] = (5120 as i32);
__init[6] = (5120 as i32);
__init[7] = (5120 as i32);
__init[8] = (5120 as i32);
__init[9] = (5120 as i32);
__init[10] = (5120 as i32);
__init[11] = (5120 as i32);
__init[12] = (5120 as i32);
__init[13] = (5120 as i32);
__init[14] = (5120 as i32);
__init[15] = (5120 as i32);
__init[16] = (5120 as i32);
__init[17] = (5120 as i32);
__init[18] = (5120 as i32);
__init[19] = (5120 as i32);
__init[20] = (5120 as i32);
__init[21] = (5120 as i32);
__init[22] = (5120 as i32);
__init[23] = (5120 as i32);
__init[24] = (5120 as i32);
__init[25] = (5120 as i32);
__init[26] = (5120 as i32);
__init[27] = (5120 as i32);
__init[28] = (5120 as i32);
__init[29] = (5120 as i32);
__init[30] = (5120 as i32);
__init[31] = (5120 as i32);
__init[32] = (5120 as i32);
__init[33] = (5120 as i32);
__init[34] = (5120 as i32);
__init[35] = (5120 as i32);
__init[36] = (5120 as i32);
__init[37] = (5120 as i32);
__init[38] = (5120 as i32);
__init[39] = (5120 as i32);
__init[40] = (5120 as i32);
__init[41] = (5120 as i32);
__init[42] = (5120 as i32);
__init[43] = (5120 as i32);
__init[44] = (5120 as i32);
__init[45] = (5120 as i32);
__init[46] = (5120 as i32);
__init[47] = (5120 as i32);
__init[48] = (5120 as i32);
__init[49] = (5120 as i32);
__init[50] = (5120 as i32);
__init[51] = (5120 as i32);
__init[52] = (5120 as i32);
__init[53] = (5120 as i32);
__init[54] = (5120 as i32);
__init[55] = (5120 as i32);
__init[56] = (5120 as i32);
__init[57] = (5120 as i32);
__init[58] = (5120 as i32);
__init[59] = (5120 as i32);
__init[60] = (5120 as i32);
__init[61] = (5120 as i32);
__init[62] = (5120 as i32);
__init[63] = (5120 as i32);
__init[64] = (5120 as i32);
__init[65] = (5120 as i32);
__init[66] = (5120 as i32);
__init[67] = (5120 as i32);
__init[68] = (5120 as i32);
__init[69] = (5120 as i32);
__init[70] = (5120 as i32);
__init[71] = (5120 as i32);
__init[72] = (5120 as i32);
__init[73] = (5120 as i32);
__init[74] = (5120 as i32);
__init[75] = (5120 as i32);
__init[76] = (5120 as i32);
__init[77] = (5120 as i32);
__init[78] = (5120 as i32);
__init[79] = (5120 as i32);
__init[80] = (5120 as i32);
__init[81] = (5120 as i32);
__init[82] = (5120 as i32);
__init[83] = (5120 as i32);
__init[84] = (5120 as i32);
__init[85] = (5120 as i32);
__init[86] = (5120 as i32);
__init[87] = (5120 as i32);
__init[88] = (5120 as i32);
__init[89] = (5120 as i32);
__init[90] = (5120 as i32);
__init[91] = (5120 as i32);
__init[92] = (5120 as i32);
__init[93] = (5120 as i32);
__init[94] = (5120 as i32);
__init[95] = (5120 as i32);
__init[96] = (5120 as i32);
__init[97] = (5120 as i32);
__init[98] = (5120 as i32);
__init[99] = (5120 as i32);
__init[100] = (5120 as i32);
__init[101] = (5120 as i32);
__init[102] = (5120 as i32);
__init[103] = (5120 as i32);
__init[104] = (5120 as i32);
__init[105] = (5120 as i32);
__init[106] = (5120 as i32);
__init[107] = (5120 as i32);
__init[108] = (5120 as i32);
__init[109] = (5120 as i32);
__init[110] = (5120 as i32);
__init[111] = (5120 as i32);
__init[112] = (5120 as i32);
__init[113] = (5120 as i32);
__init[114] = (5120 as i32);
__init[115] = (5120 as i32);
__init[116] = (5120 as i32);
__init[117] = (5120 as i32);
__init[118] = (5120 as i32);
__init[119] = (5120 as i32);
__init[120] = (5120 as i32);
__init[121] = (5120 as i32);
__init[122] = (5120 as i32);
__init[123] = (5120 as i32);
__init[124] = (5120 as i32);
__init[125] = (5120 as i32);
__init[126] = (5120 as i32);
__init[127] = (5120 as i32);
__init[128] = (5120 as i32);
__init[129] = (5120 as i32);
__init[130] = (5120 as i32);
__init[131] = (5120 as i32);
__init[132] = (5120 as i32);
__init[133] = (5120 as i32);
__init[134] = (5120 as i32);
__init[135] = (5120 as i32);
__init[136] = (5120 as i32);
__init[137] = (5120 as i32);
__init[138] = (5120 as i32);
__init[139] = (5120 as i32);
__init[140] = (5120 as i32);
__init[141] = (5120 as i32);
__init[142] = (5120 as i32);
__init[143] = (5120 as i32);
__init[144] = (5120 as i32);
__init[145] = (5120 as i32);
__init[146] = (5120 as i32);
__init[147] = (5120 as i32);
__init[148] = (5120 as i32);
__init[149] = (5120 as i32);
__init[150] = (5120 as i32);
__init[151] = (5120 as i32);
__init[152] = (5120 as i32);
__init[153] = (5120 as i32);
__init[154] = (5120 as i32);
__init[155] = (5120 as i32);
__init[156] = (5120 as i32);
__init[157] = (5120 as i32);
__init[158] = (5120 as i32);
__init[159] = (5120 as i32);
__init[160] = (5120 as i32);
__init[161] = (5120 as i32);
__init[162] = (5120 as i32);
__init[163] = (5120 as i32);
__init[164] = (5120 as i32);
__init[165] = (5120 as i32);
__init[166] = (5120 as i32);
__init[167] = (5120 as i32);
__init[168] = (5120 as i32);
__init[169] = (5120 as i32);
__init[170] = (5120 as i32);
__init[171] = (5120 as i32);
__init[172] = (5120 as i32);
__init[173] = (5120 as i32);
__init[174] = (5120 as i32);
__init[175] = (5120 as i32);
__init[176] = (5120 as i32);
__init[177] = (5120 as i32);
__init[178] = (5120 as i32);
__init[179] = (5120 as i32);
__init[180] = (5120 as i32);
__init[181] = (5120 as i32);
__init[182] = (5120 as i32);
__init[183] = (5120 as i32);
__init[184] = (5120 as i32);
__init[185] = (5120 as i32);
__init[186] = (5120 as i32);
__init[187] = (5120 as i32);
__init[188] = (5120 as i32);
__init[189] = (5120 as i32);
__init[190] = (5120 as i32);
__init[191] = (5120 as i32);
__init[192] = (5120 as i32);
__init[193] = (5120 as i32);
__init[194] = (5120 as i32);
__init[195] = (5120 as i32);
__init[196] = (5120 as i32);
__init[197] = (5120 as i32);
__init[198] = (5120 as i32);
__init[199] = (5120 as i32);
__init[200] = (5120 as i32);
__init[201] = (5120 as i32);
__init[202] = (5120 as i32);
__init[203] = (5120 as i32);
__init[204] = (5120 as i32);
__init[205] = (5120 as i32);
__init[206] = (5120 as i32);
__init[207] = (5120 as i32);
__init[208] = (5120 as i32);
__init[209] = (5120 as i32);
__init[210] = (5120 as i32);
__init[211] = (5120 as i32);
__init[212] = (5120 as i32);
__init[213] = (5120 as i32);
__init[214] = (5120 as i32);
__init[215] = (5120 as i32);
__init[216] = (5120 as i32);
__init[217] = (5120 as i32);
__init[218] = (5120 as i32);
__init[219] = (5120 as i32);
__init[220] = (5120 as i32);
__init[221] = (5120 as i32);
__init[222] = (5120 as i32);
__init[223] = (5120 as i32);
__init[224] = (5120 as i32);
__init[225] = (5120 as i32);
__init[226] = (5120 as i32);
__init[227] = (5120 as i32);
__init[228] = (5120 as i32);
__init[229] = (5120 as i32);
__init[230] = (5120 as i32);
__init[231] = (5120 as i32);
__init[232] = (5120 as i32);
__init[233] = (5120 as i32);
__init[234] = (5120 as i32);
__init[235] = (5120 as i32);
__init[236] = (5120 as i32);
__init[237] = (5120 as i32);
__init[238] = (5120 as i32);
__init[239] = (5120 as i32);
__init[240] = (5120 as i32);
__init[241] = (5120 as i32);
__init[242] = (5120 as i32);
__init[243] = (5120 as i32);
__init[244] = (5120 as i32);
__init[245] = (5120 as i32);
__init[246] = (5120 as i32);
__init[247] = (5120 as i32);
__init[248] = (5120 as i32);
__init[249] = (5120 as i32);
__init[250] = (5120 as i32);
__init[251] = (5120 as i32);
__init[252] = (5120 as i32);
__init[253] = (5120 as i32);
__init[254] = (5120 as i32);
__init[255] = (5120 as i32);
__init[256] = (5120 as i32);
__init[257] = (5120 as i32);
__init[258] = (5120 as i32);
__init[259] = (5120 as i32);
__init[260] = (5120 as i32);
__init[261] = (5120 as i32);
__init[262] = (5120 as i32);
__init[263] = (5120 as i32);
__init[264] = (5120 as i32);
__init[265] = (5120 as i32);
__init[266] = (5120 as i32);
__init[267] = (5120 as i32);
__init[268] = (5120 as i32);
__init[269] = (5120 as i32);
__init[270] = (5120 as i32);
__init[271] = (5120 as i32);
__init[272] = (5120 as i32);
__init[273] = (5120 as i32);
__init[274] = (5120 as i32);
__init[275] = (5120 as i32);
__init[276] = (5120 as i32);
__init[277] = (5120 as i32);
__init[278] = (5120 as i32);
__init[279] = (5120 as i32);
__init[280] = (5120 as i32);
__init[281] = (5120 as i32);
__init[282] = (5120 as i32);
__init[283] = (5120 as i32);
__init[284] = (5120 as i32);
__init[285] = (5120 as i32);
__init[286] = (5120 as i32);
__init[287] = (5120 as i32);
__init[288] = (5120 as i32);
__init[289] = (5120 as i32);
__init[290] = (5120 as i32);
__init[291] = (5120 as i32);
__init[292] = (5120 as i32);
__init[293] = (5120 as i32);
__init[294] = (5120 as i32);
__init[295] = (5120 as i32);
__init[296] = (5120 as i32);
__init[297] = (5120 as i32);
__init[298] = (5120 as i32);
__init[299] = (5120 as i32);
__init[300] = (5120 as i32);
__init[301] = (5120 as i32);
__init[302] = (5120 as i32);
__init[303] = (5120 as i32);
__init[304] = (5120 as i32);
__init[305] = (5120 as i32);
__init[306] = (5120 as i32);
__init[307] = (5120 as i32);
__init[308] = (5120 as i32);
__init[309] = (5120 as i32);
__init[310] = (5120 as i32);
__init[311] = (5120 as i32);
__init[312] = (5120 as i32);
__init[313] = (5120 as i32);
__init[314] = (5120 as i32);
__init[315] = (5120 as i32);
__init[316] = (5120 as i32);
__init[317] = (5120 as i32);
__init[318] = (5120 as i32);
__init[319] = (5120 as i32);
__init[320] = (5120 as i32);
__init[321] = (5120 as i32);
__init[322] = (5120 as i32);
__init[323] = (5120 as i32);
__init[324] = (5120 as i32);
__init[325] = (5120 as i32);
__init[326] = (5120 as i32);
__init[327] = (5120 as i32);
__init[328] = (5120 as i32);
__init[329] = (5120 as i32);
__init[330] = (5120 as i32);
__init[331] = (5120 as i32);
__init[332] = (5120 as i32);
__init[333] = (5120 as i32);
__init[334] = (5120 as i32);
__init[335] = (5120 as i32);
__init[336] = (5120 as i32);
__init[337] = (5120 as i32);
__init[338] = (5120 as i32);
__init[339] = (5120 as i32);
__init[340] = (5120 as i32);
__init[341] = (5120 as i32);
__init[342] = (5120 as i32);
__init[343] = (5120 as i32);
__init[344] = (5120 as i32);
__init[345] = (5120 as i32);
__init[346] = (5120 as i32);
__init[347] = (5120 as i32);
__init[348] = (5120 as i32);
__init[349] = (5120 as i32);
__init[350] = (5120 as i32);
__init[351] = (5120 as i32);
__init[352] = (5120 as i32);
__init[353] = (5120 as i32);
__init[354] = (5120 as i32);
__init[355] = (5120 as i32);
__init[356] = (5120 as i32);
__init[357] = (5120 as i32);
__init[358] = (5120 as i32);
__init[359] = (5120 as i32);
__init[360] = (5120 as i32);
__init[361] = (5120 as i32);
__init[362] = (5120 as i32);
__init[363] = (5120 as i32);
__init[364] = (5120 as i32);
__init[365] = (5120 as i32);
__init[366] = (5120 as i32);
__init[367] = (5120 as i32);
__init[368] = (5120 as i32);
__init[369] = (5120 as i32);
__init[370] = (5120 as i32);
__init[371] = (5120 as i32);
__init[372] = (5120 as i32);
__init[373] = (5120 as i32);
__init[374] = (5120 as i32);
__init[375] = (5120 as i32);
__init[376] = (5120 as i32);
__init[377] = (5120 as i32);
__init[378] = (5120 as i32);
__init[379] = (5120 as i32);
__init[380] = (5120 as i32);
__init[381] = (5120 as i32);
__init[382] = (5120 as i32);
__init[383] = (5120 as i32);
__init[384] = (5120 as i32);
__init[385] = (5120 as i32);
__init[386] = (5120 as i32);
__init[387] = (5120 as i32);
__init[388] = (5120 as i32);
__init[389] = (5120 as i32);
__init[390] = (5120 as i32);
__init[391] = (5120 as i32);
__init[392] = (5120 as i32);
__init[393] = (5120 as i32);
__init[394] = (5120 as i32);
__init[395] = (5120 as i32);
__init[396] = (5120 as i32);
__init[397] = (5120 as i32);
__init[398] = (5120 as i32);
__init[399] = (5120 as i32);
__init[400] = (5120 as i32);
__init[401] = (5120 as i32);
__init[402] = (5120 as i32);
__init[403] = (5120 as i32);
__init[404] = (5120 as i32);
__init[405] = (5120 as i32);
__init[406] = (5120 as i32);
__init[407] = (5120 as i32);
__init[408] = (5120 as i32);
__init[409] = (5120 as i32);
__init[410] = (5120 as i32);
__init[411] = (5120 as i32);
__init[412] = (5120 as i32);
__init[413] = (5120 as i32);
__init[414] = (5120 as i32);
__init[415] = (5120 as i32);
__init[416] = (5120 as i32);
__init[417] = (5120 as i32);
__init[418] = (5120 as i32);
__init[419] = (5120 as i32);
__init[420] = (5120 as i32);
__init[421] = (5120 as i32);
__init[422] = (5120 as i32);
__init[423] = (5120 as i32);
__init[424] = (5120 as i32);
__init[425] = (5120 as i32);
__init[426] = (5120 as i32);
__init[427] = (5120 as i32);
__init[428] = (5120 as i32);
__init[429] = (5120 as i32);
__init[430] = (5120 as i32);
__init[431] = (5120 as i32);
__init[432] = (5120 as i32);
__init[433] = (5120 as i32);
__init[434] = (5120 as i32);
__init[435] = (5120 as i32);
__init[436] = (5120 as i32);
__init[437] = (5120 as i32);
__init[438] = (5120 as i32);
__init[439] = (5120 as i32);
__init[440] = (5120 as i32);
__init[441] = (5120 as i32);
__init[442] = (5120 as i32);
__init[443] = (5120 as i32);
__init[444] = (5120 as i32);
__init[445] = (5120 as i32);
__init[446] = (5120 as i32);
__init[447] = (5120 as i32);
__init[448] = (5120 as i32);
__init[449] = (5120 as i32);
__init[450] = (5120 as i32);
__init[451] = (5120 as i32);
__init[452] = (5120 as i32);
__init[453] = (5120 as i32);
__init[454] = (5120 as i32);
__init[455] = (5120 as i32);
__init[456] = (5120 as i32);
__init[457] = (5120 as i32);
__init[458] = (5120 as i32);
__init[459] = (5120 as i32);
__init[460] = (5120 as i32);
__init[461] = (5120 as i32);
__init[462] = (5120 as i32);
__init[463] = (5120 as i32);
__init[464] = (5120 as i32);
__init[465] = (5120 as i32);
__init[466] = (5120 as i32);
__init[467] = (5120 as i32);
__init[468] = (5120 as i32);
__init[469] = (5120 as i32);
__init[470] = (5120 as i32);
__init[471] = (5120 as i32);
__init[472] = (5120 as i32);
__init[473] = (5120 as i32);
__init[474] = (5120 as i32);
__init[475] = (5120 as i32);
__init[476] = (5120 as i32);
__init[477] = (5120 as i32);
__init[478] = (5120 as i32);
__init[479] = (5120 as i32);
__init[480] = (5120 as i32);
__init[481] = (5120 as i32);
__init[482] = (5120 as i32);
__init[483] = (5120 as i32);
__init[484] = (5120 as i32);
__init[485] = (5120 as i32);
__init[486] = (5120 as i32);
__init[487] = (5120 as i32);
__init[488] = (5120 as i32);
__init[489] = (5120 as i32);
__init[490] = (5120 as i32);
__init[491] = (5120 as i32);
__init[492] = (5120 as i32);
__init[493] = (5120 as i32);
__init[494] = (5120 as i32);
__init[495] = (5120 as i32);
__init[496] = (5120 as i32);
__init[497] = (5120 as i32);
__init[498] = (5120 as i32);
__init[499] = (5120 as i32);
__init[500] = (5120 as i32);
__init[501] = (5120 as i32);
__init[502] = (5120 as i32);
__init[503] = (5120 as i32);
__init[504] = (5120 as i32);
__init[505] = (5120 as i32);
__init[506] = (5120 as i32);
__init[507] = (5120 as i32);
__init[508] = (5120 as i32);
__init[509] = (5120 as i32);
__init[510] = (5120 as i32);
__init[511] = (5120 as i32);
__init[512] = (5120 as i32);
__init[513] = (5120 as i32);
__init[514] = (5120 as i32);
__init[515] = (5120 as i32);
__init[516] = (5120 as i32);
__init[517] = (5120 as i32);
__init[518] = (5120 as i32);
__init[519] = (5120 as i32);
__init[520] = (5120 as i32);
__init[521] = (5120 as i32);
__init[522] = (5120 as i32);
__init[523] = (5120 as i32);
__init[524] = (5120 as i32);
__init[525] = (5120 as i32);
__init[526] = (5120 as i32);
__init[527] = (5120 as i32);
__init[528] = (5120 as i32);
__init[529] = (5120 as i32);
__init[530] = (5120 as i32);
__init[531] = (5120 as i32);
__init[532] = (5120 as i32);
__init[533] = (5120 as i32);
__init[534] = (5120 as i32);
__init[535] = (5120 as i32);
__init[536] = (5120 as i32);
__init[537] = (5120 as i32);
__init[538] = (5120 as i32);
__init[539] = (5120 as i32);
__init[540] = (5120 as i32);
__init[541] = (5120 as i32);
__init[542] = (5120 as i32);
__init[543] = (5120 as i32);
__init[544] = (5120 as i32);
__init[545] = (5120 as i32);
__init[546] = (5120 as i32);
__init[547] = (5120 as i32);
__init[548] = (5120 as i32);
__init[549] = (5120 as i32);
__init[550] = (5120 as i32);
__init[551] = (5120 as i32);
__init[552] = (5120 as i32);
__init[553] = (5120 as i32);
__init[554] = (5120 as i32);
__init[555] = (5120 as i32);
__init[556] = (5120 as i32);
__init[557] = (5120 as i32);
__init[558] = (5120 as i32);
__init[559] = (5120 as i32);
__init[560] = (5120 as i32);
__init[561] = (5120 as i32);
__init[562] = (5120 as i32);
__init[563] = (5120 as i32);
__init[564] = (5120 as i32);
__init[565] = (5120 as i32);
__init[566] = (5120 as i32);
__init[567] = (5120 as i32);
__init[568] = (5120 as i32);
__init[569] = (5120 as i32);
__init[570] = (5120 as i32);
__init[571] = (5120 as i32);
__init[572] = (5120 as i32);
__init[573] = (5120 as i32);
__init[574] = (5120 as i32);
__init[575] = (5120 as i32);
__init[576] = (5120 as i32);
__init[577] = (5120 as i32);
__init[578] = (5120 as i32);
__init[579] = (5120 as i32);
__init[580] = (5120 as i32);
__init[581] = (5120 as i32);
__init[582] = (5120 as i32);
__init[583] = (5120 as i32);
__init[584] = (5120 as i32);
__init[585] = (5120 as i32);
__init[586] = (5120 as i32);
__init[587] = (5120 as i32);
__init[588] = (5120 as i32);
__init[589] = (5120 as i32);
__init[590] = (5120 as i32);
__init[591] = (5120 as i32);
__init[592] = (5120 as i32);
__init[593] = (5120 as i32);
__init[594] = (5120 as i32);
__init[595] = (5120 as i32);
__init[596] = (5120 as i32);
__init[597] = (5120 as i32);
__init[598] = (5120 as i32);
__init[599] = (5120 as i32);
__init[600] = (5120 as i32);
__init[601] = (5120 as i32);
__init[602] = (5120 as i32);
__init[603] = (5120 as i32);
__init[604] = (5120 as i32);
__init[605] = (5120 as i32);
__init[606] = (5120 as i32);
__init[607] = (5120 as i32);
__init[608] = (5120 as i32);
__init[609] = (5120 as i32);
__init[610] = (5120 as i32);
__init[611] = (5120 as i32);
__init[612] = (5120 as i32);
__init[613] = (5120 as i32);
__init[614] = (5120 as i32);
__init[615] = (5120 as i32);
__init[616] = (5120 as i32);
__init[617] = (5120 as i32);
__init[618] = (5120 as i32);
__init[619] = (5120 as i32);
__init[620] = (5120 as i32);
__init[621] = (5120 as i32);
__init[622] = (5120 as i32);
__init[623] = (5120 as i32);
__init[624] = (5120 as i32);
__init[625] = (5120 as i32);
__init[626] = (5120 as i32);
__init[627] = (5120 as i32);
__init[628] = (5120 as i32);
__init[629] = (5120 as i32);
__init[630] = (5120 as i32);
__init[631] = (5120 as i32);
__init[632] = (5120 as i32);
__init[633] = (5120 as i32);
__init[634] = (5120 as i32);
__init[635] = (5120 as i32);
__init[636] = (5120 as i32);
__init[637] = (5120 as i32);
__init[638] = (5120 as i32);
__init[639] = (5120 as i32);
__init[640] = (5120 as i32);
__init[641] = (5120 as i32);
__init[642] = (5120 as i32);
__init[643] = (5120 as i32);
__init[644] = (5120 as i32);
__init[645] = (5120 as i32);
__init[646] = (5120 as i32);
__init[647] = (5120 as i32);
__init } };
    pub static mut PS_Config_Lmt_Open_Rawdata_N: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = (50 as i32);
__init[1] = (50 as i32);
__init[2] = (50 as i32);
__init[3] = (50 as i32);
__init[4] = (50 as i32);
__init[5] = (50 as i32);
__init[6] = (50 as i32);
__init[7] = (50 as i32);
__init[8] = (50 as i32);
__init[9] = (50 as i32);
__init[10] = (50 as i32);
__init[11] = (50 as i32);
__init[12] = (50 as i32);
__init[13] = (50 as i32);
__init[14] = (50 as i32);
__init[15] = (50 as i32);
__init[16] = (50 as i32);
__init[17] = (50 as i32);
__init[18] = (50 as i32);
__init[19] = (50 as i32);
__init[20] = (50 as i32);
__init[21] = (50 as i32);
__init[22] = (50 as i32);
__init[23] = (50 as i32);
__init[24] = (50 as i32);
__init[25] = (50 as i32);
__init[26] = (50 as i32);
__init[27] = (50 as i32);
__init[28] = (50 as i32);
__init[29] = (50 as i32);
__init[30] = (50 as i32);
__init[31] = (50 as i32);
__init[32] = (50 as i32);
__init[33] = (50 as i32);
__init[34] = (50 as i32);
__init[35] = (50 as i32);
__init[36] = (50 as i32);
__init[37] = (50 as i32);
__init[38] = (50 as i32);
__init[39] = (50 as i32);
__init[40] = (50 as i32);
__init[41] = (50 as i32);
__init[42] = (50 as i32);
__init[43] = (50 as i32);
__init[44] = (50 as i32);
__init[45] = (50 as i32);
__init[46] = (50 as i32);
__init[47] = (50 as i32);
__init[48] = (50 as i32);
__init[49] = (50 as i32);
__init[50] = (50 as i32);
__init[51] = (50 as i32);
__init[52] = (50 as i32);
__init[53] = (50 as i32);
__init[54] = (50 as i32);
__init[55] = (50 as i32);
__init[56] = (50 as i32);
__init[57] = (50 as i32);
__init[58] = (50 as i32);
__init[59] = (50 as i32);
__init[60] = (50 as i32);
__init[61] = (50 as i32);
__init[62] = (50 as i32);
__init[63] = (50 as i32);
__init[64] = (50 as i32);
__init[65] = (50 as i32);
__init[66] = (50 as i32);
__init[67] = (50 as i32);
__init[68] = (50 as i32);
__init[69] = (50 as i32);
__init[70] = (50 as i32);
__init[71] = (50 as i32);
__init[72] = (50 as i32);
__init[73] = (50 as i32);
__init[74] = (50 as i32);
__init[75] = (50 as i32);
__init[76] = (50 as i32);
__init[77] = (50 as i32);
__init[78] = (50 as i32);
__init[79] = (50 as i32);
__init[80] = (50 as i32);
__init[81] = (50 as i32);
__init[82] = (50 as i32);
__init[83] = (50 as i32);
__init[84] = (50 as i32);
__init[85] = (50 as i32);
__init[86] = (50 as i32);
__init[87] = (50 as i32);
__init[88] = (50 as i32);
__init[89] = (50 as i32);
__init[90] = (50 as i32);
__init[91] = (50 as i32);
__init[92] = (50 as i32);
__init[93] = (50 as i32);
__init[94] = (50 as i32);
__init[95] = (50 as i32);
__init[96] = (50 as i32);
__init[97] = (50 as i32);
__init[98] = (50 as i32);
__init[99] = (50 as i32);
__init[100] = (50 as i32);
__init[101] = (50 as i32);
__init[102] = (50 as i32);
__init[103] = (50 as i32);
__init[104] = (50 as i32);
__init[105] = (50 as i32);
__init[106] = (50 as i32);
__init[107] = (50 as i32);
__init[108] = (50 as i32);
__init[109] = (50 as i32);
__init[110] = (50 as i32);
__init[111] = (50 as i32);
__init[112] = (50 as i32);
__init[113] = (50 as i32);
__init[114] = (50 as i32);
__init[115] = (50 as i32);
__init[116] = (50 as i32);
__init[117] = (50 as i32);
__init[118] = (50 as i32);
__init[119] = (50 as i32);
__init[120] = (50 as i32);
__init[121] = (50 as i32);
__init[122] = (50 as i32);
__init[123] = (50 as i32);
__init[124] = (50 as i32);
__init[125] = (50 as i32);
__init[126] = (50 as i32);
__init[127] = (50 as i32);
__init[128] = (50 as i32);
__init[129] = (50 as i32);
__init[130] = (50 as i32);
__init[131] = (50 as i32);
__init[132] = (50 as i32);
__init[133] = (50 as i32);
__init[134] = (50 as i32);
__init[135] = (50 as i32);
__init[136] = (50 as i32);
__init[137] = (50 as i32);
__init[138] = (50 as i32);
__init[139] = (50 as i32);
__init[140] = (50 as i32);
__init[141] = (50 as i32);
__init[142] = (50 as i32);
__init[143] = (50 as i32);
__init[144] = (50 as i32);
__init[145] = (50 as i32);
__init[146] = (50 as i32);
__init[147] = (50 as i32);
__init[148] = (50 as i32);
__init[149] = (50 as i32);
__init[150] = (50 as i32);
__init[151] = (50 as i32);
__init[152] = (50 as i32);
__init[153] = (50 as i32);
__init[154] = (50 as i32);
__init[155] = (50 as i32);
__init[156] = (50 as i32);
__init[157] = (50 as i32);
__init[158] = (50 as i32);
__init[159] = (50 as i32);
__init[160] = (50 as i32);
__init[161] = (50 as i32);
__init[162] = (50 as i32);
__init[163] = (50 as i32);
__init[164] = (50 as i32);
__init[165] = (50 as i32);
__init[166] = (50 as i32);
__init[167] = (50 as i32);
__init[168] = (50 as i32);
__init[169] = (50 as i32);
__init[170] = (50 as i32);
__init[171] = (50 as i32);
__init[172] = (50 as i32);
__init[173] = (50 as i32);
__init[174] = (50 as i32);
__init[175] = (50 as i32);
__init[176] = (50 as i32);
__init[177] = (50 as i32);
__init[178] = (50 as i32);
__init[179] = (50 as i32);
__init[180] = (50 as i32);
__init[181] = (50 as i32);
__init[182] = (50 as i32);
__init[183] = (50 as i32);
__init[184] = (50 as i32);
__init[185] = (50 as i32);
__init[186] = (50 as i32);
__init[187] = (50 as i32);
__init[188] = (50 as i32);
__init[189] = (50 as i32);
__init[190] = (50 as i32);
__init[191] = (50 as i32);
__init[192] = (50 as i32);
__init[193] = (50 as i32);
__init[194] = (50 as i32);
__init[195] = (50 as i32);
__init[196] = (50 as i32);
__init[197] = (50 as i32);
__init[198] = (50 as i32);
__init[199] = (50 as i32);
__init[200] = (50 as i32);
__init[201] = (50 as i32);
__init[202] = (50 as i32);
__init[203] = (50 as i32);
__init[204] = (50 as i32);
__init[205] = (50 as i32);
__init[206] = (50 as i32);
__init[207] = (50 as i32);
__init[208] = (50 as i32);
__init[209] = (50 as i32);
__init[210] = (50 as i32);
__init[211] = (50 as i32);
__init[212] = (50 as i32);
__init[213] = (50 as i32);
__init[214] = (50 as i32);
__init[215] = (50 as i32);
__init[216] = (50 as i32);
__init[217] = (50 as i32);
__init[218] = (50 as i32);
__init[219] = (50 as i32);
__init[220] = (50 as i32);
__init[221] = (50 as i32);
__init[222] = (50 as i32);
__init[223] = (50 as i32);
__init[224] = (50 as i32);
__init[225] = (50 as i32);
__init[226] = (50 as i32);
__init[227] = (50 as i32);
__init[228] = (50 as i32);
__init[229] = (50 as i32);
__init[230] = (50 as i32);
__init[231] = (50 as i32);
__init[232] = (50 as i32);
__init[233] = (50 as i32);
__init[234] = (50 as i32);
__init[235] = (50 as i32);
__init[236] = (50 as i32);
__init[237] = (50 as i32);
__init[238] = (50 as i32);
__init[239] = (50 as i32);
__init[240] = (50 as i32);
__init[241] = (50 as i32);
__init[242] = (50 as i32);
__init[243] = (50 as i32);
__init[244] = (50 as i32);
__init[245] = (50 as i32);
__init[246] = (50 as i32);
__init[247] = (50 as i32);
__init[248] = (50 as i32);
__init[249] = (50 as i32);
__init[250] = (50 as i32);
__init[251] = (50 as i32);
__init[252] = (50 as i32);
__init[253] = (50 as i32);
__init[254] = (50 as i32);
__init[255] = (50 as i32);
__init[256] = (50 as i32);
__init[257] = (50 as i32);
__init[258] = (50 as i32);
__init[259] = (50 as i32);
__init[260] = (50 as i32);
__init[261] = (50 as i32);
__init[262] = (50 as i32);
__init[263] = (50 as i32);
__init[264] = (50 as i32);
__init[265] = (50 as i32);
__init[266] = (50 as i32);
__init[267] = (50 as i32);
__init[268] = (50 as i32);
__init[269] = (50 as i32);
__init[270] = (50 as i32);
__init[271] = (50 as i32);
__init[272] = (50 as i32);
__init[273] = (50 as i32);
__init[274] = (50 as i32);
__init[275] = (50 as i32);
__init[276] = (50 as i32);
__init[277] = (50 as i32);
__init[278] = (50 as i32);
__init[279] = (50 as i32);
__init[280] = (50 as i32);
__init[281] = (50 as i32);
__init[282] = (50 as i32);
__init[283] = (50 as i32);
__init[284] = (50 as i32);
__init[285] = (50 as i32);
__init[286] = (50 as i32);
__init[287] = (50 as i32);
__init[288] = (50 as i32);
__init[289] = (50 as i32);
__init[290] = (50 as i32);
__init[291] = (50 as i32);
__init[292] = (50 as i32);
__init[293] = (50 as i32);
__init[294] = (50 as i32);
__init[295] = (50 as i32);
__init[296] = (50 as i32);
__init[297] = (50 as i32);
__init[298] = (50 as i32);
__init[299] = (50 as i32);
__init[300] = (50 as i32);
__init[301] = (50 as i32);
__init[302] = (50 as i32);
__init[303] = (50 as i32);
__init[304] = (50 as i32);
__init[305] = (50 as i32);
__init[306] = (50 as i32);
__init[307] = (50 as i32);
__init[308] = (50 as i32);
__init[309] = (50 as i32);
__init[310] = (50 as i32);
__init[311] = (50 as i32);
__init[312] = (50 as i32);
__init[313] = (50 as i32);
__init[314] = (50 as i32);
__init[315] = (50 as i32);
__init[316] = (50 as i32);
__init[317] = (50 as i32);
__init[318] = (50 as i32);
__init[319] = (50 as i32);
__init[320] = (50 as i32);
__init[321] = (50 as i32);
__init[322] = (50 as i32);
__init[323] = (50 as i32);
__init[324] = (50 as i32);
__init[325] = (50 as i32);
__init[326] = (50 as i32);
__init[327] = (50 as i32);
__init[328] = (50 as i32);
__init[329] = (50 as i32);
__init[330] = (50 as i32);
__init[331] = (50 as i32);
__init[332] = (50 as i32);
__init[333] = (50 as i32);
__init[334] = (50 as i32);
__init[335] = (50 as i32);
__init[336] = (50 as i32);
__init[337] = (50 as i32);
__init[338] = (50 as i32);
__init[339] = (50 as i32);
__init[340] = (50 as i32);
__init[341] = (50 as i32);
__init[342] = (50 as i32);
__init[343] = (50 as i32);
__init[344] = (50 as i32);
__init[345] = (50 as i32);
__init[346] = (50 as i32);
__init[347] = (50 as i32);
__init[348] = (50 as i32);
__init[349] = (50 as i32);
__init[350] = (50 as i32);
__init[351] = (50 as i32);
__init[352] = (50 as i32);
__init[353] = (50 as i32);
__init[354] = (50 as i32);
__init[355] = (50 as i32);
__init[356] = (50 as i32);
__init[357] = (50 as i32);
__init[358] = (50 as i32);
__init[359] = (50 as i32);
__init[360] = (50 as i32);
__init[361] = (50 as i32);
__init[362] = (50 as i32);
__init[363] = (50 as i32);
__init[364] = (50 as i32);
__init[365] = (50 as i32);
__init[366] = (50 as i32);
__init[367] = (50 as i32);
__init[368] = (50 as i32);
__init[369] = (50 as i32);
__init[370] = (50 as i32);
__init[371] = (50 as i32);
__init[372] = (50 as i32);
__init[373] = (50 as i32);
__init[374] = (50 as i32);
__init[375] = (50 as i32);
__init[376] = (50 as i32);
__init[377] = (50 as i32);
__init[378] = (50 as i32);
__init[379] = (50 as i32);
__init[380] = (50 as i32);
__init[381] = (50 as i32);
__init[382] = (50 as i32);
__init[383] = (50 as i32);
__init[384] = (50 as i32);
__init[385] = (50 as i32);
__init[386] = (50 as i32);
__init[387] = (50 as i32);
__init[388] = (50 as i32);
__init[389] = (50 as i32);
__init[390] = (50 as i32);
__init[391] = (50 as i32);
__init[392] = (50 as i32);
__init[393] = (50 as i32);
__init[394] = (50 as i32);
__init[395] = (50 as i32);
__init[396] = (50 as i32);
__init[397] = (50 as i32);
__init[398] = (50 as i32);
__init[399] = (50 as i32);
__init[400] = (50 as i32);
__init[401] = (50 as i32);
__init[402] = (50 as i32);
__init[403] = (50 as i32);
__init[404] = (50 as i32);
__init[405] = (50 as i32);
__init[406] = (50 as i32);
__init[407] = (50 as i32);
__init[408] = (50 as i32);
__init[409] = (50 as i32);
__init[410] = (50 as i32);
__init[411] = (50 as i32);
__init[412] = (50 as i32);
__init[413] = (50 as i32);
__init[414] = (50 as i32);
__init[415] = (50 as i32);
__init[416] = (50 as i32);
__init[417] = (50 as i32);
__init[418] = (50 as i32);
__init[419] = (50 as i32);
__init[420] = (50 as i32);
__init[421] = (50 as i32);
__init[422] = (50 as i32);
__init[423] = (50 as i32);
__init[424] = (50 as i32);
__init[425] = (50 as i32);
__init[426] = (50 as i32);
__init[427] = (50 as i32);
__init[428] = (50 as i32);
__init[429] = (50 as i32);
__init[430] = (50 as i32);
__init[431] = (50 as i32);
__init[432] = (50 as i32);
__init[433] = (50 as i32);
__init[434] = (50 as i32);
__init[435] = (50 as i32);
__init[436] = (50 as i32);
__init[437] = (50 as i32);
__init[438] = (50 as i32);
__init[439] = (50 as i32);
__init[440] = (50 as i32);
__init[441] = (50 as i32);
__init[442] = (50 as i32);
__init[443] = (50 as i32);
__init[444] = (50 as i32);
__init[445] = (50 as i32);
__init[446] = (50 as i32);
__init[447] = (50 as i32);
__init[448] = (50 as i32);
__init[449] = (50 as i32);
__init[450] = (50 as i32);
__init[451] = (50 as i32);
__init[452] = (50 as i32);
__init[453] = (50 as i32);
__init[454] = (50 as i32);
__init[455] = (50 as i32);
__init[456] = (50 as i32);
__init[457] = (50 as i32);
__init[458] = (50 as i32);
__init[459] = (50 as i32);
__init[460] = (50 as i32);
__init[461] = (50 as i32);
__init[462] = (50 as i32);
__init[463] = (50 as i32);
__init[464] = (50 as i32);
__init[465] = (50 as i32);
__init[466] = (50 as i32);
__init[467] = (50 as i32);
__init[468] = (50 as i32);
__init[469] = (50 as i32);
__init[470] = (50 as i32);
__init[471] = (50 as i32);
__init[472] = (50 as i32);
__init[473] = (50 as i32);
__init[474] = (50 as i32);
__init[475] = (50 as i32);
__init[476] = (50 as i32);
__init[477] = (50 as i32);
__init[478] = (50 as i32);
__init[479] = (50 as i32);
__init[480] = (50 as i32);
__init[481] = (50 as i32);
__init[482] = (50 as i32);
__init[483] = (50 as i32);
__init[484] = (50 as i32);
__init[485] = (50 as i32);
__init[486] = (50 as i32);
__init[487] = (50 as i32);
__init[488] = (50 as i32);
__init[489] = (50 as i32);
__init[490] = (50 as i32);
__init[491] = (50 as i32);
__init[492] = (50 as i32);
__init[493] = (50 as i32);
__init[494] = (50 as i32);
__init[495] = (50 as i32);
__init[496] = (50 as i32);
__init[497] = (50 as i32);
__init[498] = (50 as i32);
__init[499] = (50 as i32);
__init[500] = (50 as i32);
__init[501] = (50 as i32);
__init[502] = (50 as i32);
__init[503] = (50 as i32);
__init[504] = (50 as i32);
__init[505] = (50 as i32);
__init[506] = (50 as i32);
__init[507] = (50 as i32);
__init[508] = (50 as i32);
__init[509] = (50 as i32);
__init[510] = (50 as i32);
__init[511] = (50 as i32);
__init[512] = (50 as i32);
__init[513] = (50 as i32);
__init[514] = (50 as i32);
__init[515] = (50 as i32);
__init[516] = (50 as i32);
__init[517] = (50 as i32);
__init[518] = (50 as i32);
__init[519] = (50 as i32);
__init[520] = (50 as i32);
__init[521] = (50 as i32);
__init[522] = (50 as i32);
__init[523] = (50 as i32);
__init[524] = (50 as i32);
__init[525] = (50 as i32);
__init[526] = (50 as i32);
__init[527] = (50 as i32);
__init[528] = (50 as i32);
__init[529] = (50 as i32);
__init[530] = (50 as i32);
__init[531] = (50 as i32);
__init[532] = (50 as i32);
__init[533] = (50 as i32);
__init[534] = (50 as i32);
__init[535] = (50 as i32);
__init[536] = (50 as i32);
__init[537] = (50 as i32);
__init[538] = (50 as i32);
__init[539] = (50 as i32);
__init[540] = (50 as i32);
__init[541] = (50 as i32);
__init[542] = (50 as i32);
__init[543] = (50 as i32);
__init[544] = (50 as i32);
__init[545] = (50 as i32);
__init[546] = (50 as i32);
__init[547] = (50 as i32);
__init[548] = (50 as i32);
__init[549] = (50 as i32);
__init[550] = (50 as i32);
__init[551] = (50 as i32);
__init[552] = (50 as i32);
__init[553] = (50 as i32);
__init[554] = (50 as i32);
__init[555] = (50 as i32);
__init[556] = (50 as i32);
__init[557] = (50 as i32);
__init[558] = (50 as i32);
__init[559] = (50 as i32);
__init[560] = (50 as i32);
__init[561] = (50 as i32);
__init[562] = (50 as i32);
__init[563] = (50 as i32);
__init[564] = (50 as i32);
__init[565] = (50 as i32);
__init[566] = (50 as i32);
__init[567] = (50 as i32);
__init[568] = (50 as i32);
__init[569] = (50 as i32);
__init[570] = (50 as i32);
__init[571] = (50 as i32);
__init[572] = (50 as i32);
__init[573] = (50 as i32);
__init[574] = (50 as i32);
__init[575] = (50 as i32);
__init[576] = (50 as i32);
__init[577] = (50 as i32);
__init[578] = (50 as i32);
__init[579] = (50 as i32);
__init[580] = (50 as i32);
__init[581] = (50 as i32);
__init[582] = (50 as i32);
__init[583] = (50 as i32);
__init[584] = (50 as i32);
__init[585] = (50 as i32);
__init[586] = (50 as i32);
__init[587] = (50 as i32);
__init[588] = (50 as i32);
__init[589] = (50 as i32);
__init[590] = (50 as i32);
__init[591] = (50 as i32);
__init[592] = (50 as i32);
__init[593] = (50 as i32);
__init[594] = (50 as i32);
__init[595] = (50 as i32);
__init[596] = (50 as i32);
__init[597] = (50 as i32);
__init[598] = (50 as i32);
__init[599] = (50 as i32);
__init[600] = (50 as i32);
__init[601] = (50 as i32);
__init[602] = (50 as i32);
__init[603] = (50 as i32);
__init[604] = (50 as i32);
__init[605] = (50 as i32);
__init[606] = (50 as i32);
__init[607] = (50 as i32);
__init[608] = (50 as i32);
__init[609] = (50 as i32);
__init[610] = (50 as i32);
__init[611] = (50 as i32);
__init[612] = (50 as i32);
__init[613] = (50 as i32);
__init[614] = (50 as i32);
__init[615] = (50 as i32);
__init[616] = (50 as i32);
__init[617] = (50 as i32);
__init[618] = (50 as i32);
__init[619] = (50 as i32);
__init[620] = (50 as i32);
__init[621] = (50 as i32);
__init[622] = (50 as i32);
__init[623] = (50 as i32);
__init[624] = (50 as i32);
__init[625] = (50 as i32);
__init[626] = (50 as i32);
__init[627] = (50 as i32);
__init[628] = (50 as i32);
__init[629] = (50 as i32);
__init[630] = (50 as i32);
__init[631] = (50 as i32);
__init[632] = (50 as i32);
__init[633] = (50 as i32);
__init[634] = (50 as i32);
__init[635] = (50 as i32);
__init[636] = (50 as i32);
__init[637] = (50 as i32);
__init[638] = (50 as i32);
__init[639] = (50 as i32);
__init[640] = (50 as i32);
__init[641] = (50 as i32);
__init[642] = (50 as i32);
__init[643] = (50 as i32);
__init[644] = (50 as i32);
__init[645] = (50 as i32);
__init[646] = (50 as i32);
__init[647] = (50 as i32);
__init } };
    pub static mut PS_Config_Lmt_FW_Rawdata_P: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = (2560 as i32);
__init[1] = (2560 as i32);
__init[2] = (2560 as i32);
__init[3] = (2560 as i32);
__init[4] = (2560 as i32);
__init[5] = (2560 as i32);
__init[6] = (2560 as i32);
__init[7] = (2560 as i32);
__init[8] = (2560 as i32);
__init[9] = (2560 as i32);
__init[10] = (2560 as i32);
__init[11] = (2560 as i32);
__init[12] = (2560 as i32);
__init[13] = (2560 as i32);
__init[14] = (2560 as i32);
__init[15] = (2560 as i32);
__init[16] = (2560 as i32);
__init[17] = (2560 as i32);
__init[18] = (2560 as i32);
__init[19] = (2560 as i32);
__init[20] = (2560 as i32);
__init[21] = (2560 as i32);
__init[22] = (2560 as i32);
__init[23] = (2560 as i32);
__init[24] = (2560 as i32);
__init[25] = (2560 as i32);
__init[26] = (2560 as i32);
__init[27] = (2560 as i32);
__init[28] = (2560 as i32);
__init[29] = (2560 as i32);
__init[30] = (2560 as i32);
__init[31] = (2560 as i32);
__init[32] = (2560 as i32);
__init[33] = (2560 as i32);
__init[34] = (2560 as i32);
__init[35] = (2560 as i32);
__init[36] = (2560 as i32);
__init[37] = (2560 as i32);
__init[38] = (2560 as i32);
__init[39] = (2560 as i32);
__init[40] = (2560 as i32);
__init[41] = (2560 as i32);
__init[42] = (2560 as i32);
__init[43] = (2560 as i32);
__init[44] = (2560 as i32);
__init[45] = (2560 as i32);
__init[46] = (2560 as i32);
__init[47] = (2560 as i32);
__init[48] = (2560 as i32);
__init[49] = (2560 as i32);
__init[50] = (2560 as i32);
__init[51] = (2560 as i32);
__init[52] = (2560 as i32);
__init[53] = (2560 as i32);
__init[54] = (2560 as i32);
__init[55] = (2560 as i32);
__init[56] = (2560 as i32);
__init[57] = (2560 as i32);
__init[58] = (2560 as i32);
__init[59] = (2560 as i32);
__init[60] = (2560 as i32);
__init[61] = (2560 as i32);
__init[62] = (2560 as i32);
__init[63] = (2560 as i32);
__init[64] = (2560 as i32);
__init[65] = (2560 as i32);
__init[66] = (2560 as i32);
__init[67] = (2560 as i32);
__init[68] = (2560 as i32);
__init[69] = (2560 as i32);
__init[70] = (2560 as i32);
__init[71] = (2560 as i32);
__init[72] = (2560 as i32);
__init[73] = (2560 as i32);
__init[74] = (2560 as i32);
__init[75] = (2560 as i32);
__init[76] = (2560 as i32);
__init[77] = (2560 as i32);
__init[78] = (2560 as i32);
__init[79] = (2560 as i32);
__init[80] = (2560 as i32);
__init[81] = (2560 as i32);
__init[82] = (2560 as i32);
__init[83] = (2560 as i32);
__init[84] = (2560 as i32);
__init[85] = (2560 as i32);
__init[86] = (2560 as i32);
__init[87] = (2560 as i32);
__init[88] = (2560 as i32);
__init[89] = (2560 as i32);
__init[90] = (2560 as i32);
__init[91] = (2560 as i32);
__init[92] = (2560 as i32);
__init[93] = (2560 as i32);
__init[94] = (2560 as i32);
__init[95] = (2560 as i32);
__init[96] = (2560 as i32);
__init[97] = (2560 as i32);
__init[98] = (2560 as i32);
__init[99] = (2560 as i32);
__init[100] = (2560 as i32);
__init[101] = (2560 as i32);
__init[102] = (2560 as i32);
__init[103] = (2560 as i32);
__init[104] = (2560 as i32);
__init[105] = (2560 as i32);
__init[106] = (2560 as i32);
__init[107] = (2560 as i32);
__init[108] = (2560 as i32);
__init[109] = (2560 as i32);
__init[110] = (2560 as i32);
__init[111] = (2560 as i32);
__init[112] = (2560 as i32);
__init[113] = (2560 as i32);
__init[114] = (2560 as i32);
__init[115] = (2560 as i32);
__init[116] = (2560 as i32);
__init[117] = (2560 as i32);
__init[118] = (2560 as i32);
__init[119] = (2560 as i32);
__init[120] = (2560 as i32);
__init[121] = (2560 as i32);
__init[122] = (2560 as i32);
__init[123] = (2560 as i32);
__init[124] = (2560 as i32);
__init[125] = (2560 as i32);
__init[126] = (2560 as i32);
__init[127] = (2560 as i32);
__init[128] = (2560 as i32);
__init[129] = (2560 as i32);
__init[130] = (2560 as i32);
__init[131] = (2560 as i32);
__init[132] = (2560 as i32);
__init[133] = (2560 as i32);
__init[134] = (2560 as i32);
__init[135] = (2560 as i32);
__init[136] = (2560 as i32);
__init[137] = (2560 as i32);
__init[138] = (2560 as i32);
__init[139] = (2560 as i32);
__init[140] = (2560 as i32);
__init[141] = (2560 as i32);
__init[142] = (2560 as i32);
__init[143] = (2560 as i32);
__init[144] = (2560 as i32);
__init[145] = (2560 as i32);
__init[146] = (2560 as i32);
__init[147] = (2560 as i32);
__init[148] = (2560 as i32);
__init[149] = (2560 as i32);
__init[150] = (2560 as i32);
__init[151] = (2560 as i32);
__init[152] = (2560 as i32);
__init[153] = (2560 as i32);
__init[154] = (2560 as i32);
__init[155] = (2560 as i32);
__init[156] = (2560 as i32);
__init[157] = (2560 as i32);
__init[158] = (2560 as i32);
__init[159] = (2560 as i32);
__init[160] = (2560 as i32);
__init[161] = (2560 as i32);
__init[162] = (2560 as i32);
__init[163] = (2560 as i32);
__init[164] = (2560 as i32);
__init[165] = (2560 as i32);
__init[166] = (2560 as i32);
__init[167] = (2560 as i32);
__init[168] = (2560 as i32);
__init[169] = (2560 as i32);
__init[170] = (2560 as i32);
__init[171] = (2560 as i32);
__init[172] = (2560 as i32);
__init[173] = (2560 as i32);
__init[174] = (2560 as i32);
__init[175] = (2560 as i32);
__init[176] = (2560 as i32);
__init[177] = (2560 as i32);
__init[178] = (2560 as i32);
__init[179] = (2560 as i32);
__init[180] = (2560 as i32);
__init[181] = (2560 as i32);
__init[182] = (2560 as i32);
__init[183] = (2560 as i32);
__init[184] = (2560 as i32);
__init[185] = (2560 as i32);
__init[186] = (2560 as i32);
__init[187] = (2560 as i32);
__init[188] = (2560 as i32);
__init[189] = (2560 as i32);
__init[190] = (2560 as i32);
__init[191] = (2560 as i32);
__init[192] = (2560 as i32);
__init[193] = (2560 as i32);
__init[194] = (2560 as i32);
__init[195] = (2560 as i32);
__init[196] = (2560 as i32);
__init[197] = (2560 as i32);
__init[198] = (2560 as i32);
__init[199] = (2560 as i32);
__init[200] = (2560 as i32);
__init[201] = (2560 as i32);
__init[202] = (2560 as i32);
__init[203] = (2560 as i32);
__init[204] = (2560 as i32);
__init[205] = (2560 as i32);
__init[206] = (2560 as i32);
__init[207] = (2560 as i32);
__init[208] = (2560 as i32);
__init[209] = (2560 as i32);
__init[210] = (2560 as i32);
__init[211] = (2560 as i32);
__init[212] = (2560 as i32);
__init[213] = (2560 as i32);
__init[214] = (2560 as i32);
__init[215] = (2560 as i32);
__init[216] = (2560 as i32);
__init[217] = (2560 as i32);
__init[218] = (2560 as i32);
__init[219] = (2560 as i32);
__init[220] = (2560 as i32);
__init[221] = (2560 as i32);
__init[222] = (2560 as i32);
__init[223] = (2560 as i32);
__init[224] = (2560 as i32);
__init[225] = (2560 as i32);
__init[226] = (2560 as i32);
__init[227] = (2560 as i32);
__init[228] = (2560 as i32);
__init[229] = (2560 as i32);
__init[230] = (2560 as i32);
__init[231] = (2560 as i32);
__init[232] = (2560 as i32);
__init[233] = (2560 as i32);
__init[234] = (2560 as i32);
__init[235] = (2560 as i32);
__init[236] = (2560 as i32);
__init[237] = (2560 as i32);
__init[238] = (2560 as i32);
__init[239] = (2560 as i32);
__init[240] = (2560 as i32);
__init[241] = (2560 as i32);
__init[242] = (2560 as i32);
__init[243] = (2560 as i32);
__init[244] = (2560 as i32);
__init[245] = (2560 as i32);
__init[246] = (2560 as i32);
__init[247] = (2560 as i32);
__init[248] = (2560 as i32);
__init[249] = (2560 as i32);
__init[250] = (2560 as i32);
__init[251] = (2560 as i32);
__init[252] = (2560 as i32);
__init[253] = (2560 as i32);
__init[254] = (2560 as i32);
__init[255] = (2560 as i32);
__init[256] = (2560 as i32);
__init[257] = (2560 as i32);
__init[258] = (2560 as i32);
__init[259] = (2560 as i32);
__init[260] = (2560 as i32);
__init[261] = (2560 as i32);
__init[262] = (2560 as i32);
__init[263] = (2560 as i32);
__init[264] = (2560 as i32);
__init[265] = (2560 as i32);
__init[266] = (2560 as i32);
__init[267] = (2560 as i32);
__init[268] = (2560 as i32);
__init[269] = (2560 as i32);
__init[270] = (2560 as i32);
__init[271] = (2560 as i32);
__init[272] = (2560 as i32);
__init[273] = (2560 as i32);
__init[274] = (2560 as i32);
__init[275] = (2560 as i32);
__init[276] = (2560 as i32);
__init[277] = (2560 as i32);
__init[278] = (2560 as i32);
__init[279] = (2560 as i32);
__init[280] = (2560 as i32);
__init[281] = (2560 as i32);
__init[282] = (2560 as i32);
__init[283] = (2560 as i32);
__init[284] = (2560 as i32);
__init[285] = (2560 as i32);
__init[286] = (2560 as i32);
__init[287] = (2560 as i32);
__init[288] = (2560 as i32);
__init[289] = (2560 as i32);
__init[290] = (2560 as i32);
__init[291] = (2560 as i32);
__init[292] = (2560 as i32);
__init[293] = (2560 as i32);
__init[294] = (2560 as i32);
__init[295] = (2560 as i32);
__init[296] = (2560 as i32);
__init[297] = (2560 as i32);
__init[298] = (2560 as i32);
__init[299] = (2560 as i32);
__init[300] = (2560 as i32);
__init[301] = (2560 as i32);
__init[302] = (2560 as i32);
__init[303] = (2560 as i32);
__init[304] = (2560 as i32);
__init[305] = (2560 as i32);
__init[306] = (2560 as i32);
__init[307] = (2560 as i32);
__init[308] = (2560 as i32);
__init[309] = (2560 as i32);
__init[310] = (2560 as i32);
__init[311] = (2560 as i32);
__init[312] = (2560 as i32);
__init[313] = (2560 as i32);
__init[314] = (2560 as i32);
__init[315] = (2560 as i32);
__init[316] = (2560 as i32);
__init[317] = (2560 as i32);
__init[318] = (2560 as i32);
__init[319] = (2560 as i32);
__init[320] = (2560 as i32);
__init[321] = (2560 as i32);
__init[322] = (2560 as i32);
__init[323] = (2560 as i32);
__init[324] = (2560 as i32);
__init[325] = (2560 as i32);
__init[326] = (2560 as i32);
__init[327] = (2560 as i32);
__init[328] = (2560 as i32);
__init[329] = (2560 as i32);
__init[330] = (2560 as i32);
__init[331] = (2560 as i32);
__init[332] = (2560 as i32);
__init[333] = (2560 as i32);
__init[334] = (2560 as i32);
__init[335] = (2560 as i32);
__init[336] = (2560 as i32);
__init[337] = (2560 as i32);
__init[338] = (2560 as i32);
__init[339] = (2560 as i32);
__init[340] = (2560 as i32);
__init[341] = (2560 as i32);
__init[342] = (2560 as i32);
__init[343] = (2560 as i32);
__init[344] = (2560 as i32);
__init[345] = (2560 as i32);
__init[346] = (2560 as i32);
__init[347] = (2560 as i32);
__init[348] = (2560 as i32);
__init[349] = (2560 as i32);
__init[350] = (2560 as i32);
__init[351] = (2560 as i32);
__init[352] = (2560 as i32);
__init[353] = (2560 as i32);
__init[354] = (2560 as i32);
__init[355] = (2560 as i32);
__init[356] = (2560 as i32);
__init[357] = (2560 as i32);
__init[358] = (2560 as i32);
__init[359] = (2560 as i32);
__init[360] = (2560 as i32);
__init[361] = (2560 as i32);
__init[362] = (2560 as i32);
__init[363] = (2560 as i32);
__init[364] = (2560 as i32);
__init[365] = (2560 as i32);
__init[366] = (2560 as i32);
__init[367] = (2560 as i32);
__init[368] = (2560 as i32);
__init[369] = (2560 as i32);
__init[370] = (2560 as i32);
__init[371] = (2560 as i32);
__init[372] = (2560 as i32);
__init[373] = (2560 as i32);
__init[374] = (2560 as i32);
__init[375] = (2560 as i32);
__init[376] = (2560 as i32);
__init[377] = (2560 as i32);
__init[378] = (2560 as i32);
__init[379] = (2560 as i32);
__init[380] = (2560 as i32);
__init[381] = (2560 as i32);
__init[382] = (2560 as i32);
__init[383] = (2560 as i32);
__init[384] = (2560 as i32);
__init[385] = (2560 as i32);
__init[386] = (2560 as i32);
__init[387] = (2560 as i32);
__init[388] = (2560 as i32);
__init[389] = (2560 as i32);
__init[390] = (2560 as i32);
__init[391] = (2560 as i32);
__init[392] = (2560 as i32);
__init[393] = (2560 as i32);
__init[394] = (2560 as i32);
__init[395] = (2560 as i32);
__init[396] = (2560 as i32);
__init[397] = (2560 as i32);
__init[398] = (2560 as i32);
__init[399] = (2560 as i32);
__init[400] = (2560 as i32);
__init[401] = (2560 as i32);
__init[402] = (2560 as i32);
__init[403] = (2560 as i32);
__init[404] = (2560 as i32);
__init[405] = (2560 as i32);
__init[406] = (2560 as i32);
__init[407] = (2560 as i32);
__init[408] = (2560 as i32);
__init[409] = (2560 as i32);
__init[410] = (2560 as i32);
__init[411] = (2560 as i32);
__init[412] = (2560 as i32);
__init[413] = (2560 as i32);
__init[414] = (2560 as i32);
__init[415] = (2560 as i32);
__init[416] = (2560 as i32);
__init[417] = (2560 as i32);
__init[418] = (2560 as i32);
__init[419] = (2560 as i32);
__init[420] = (2560 as i32);
__init[421] = (2560 as i32);
__init[422] = (2560 as i32);
__init[423] = (2560 as i32);
__init[424] = (2560 as i32);
__init[425] = (2560 as i32);
__init[426] = (2560 as i32);
__init[427] = (2560 as i32);
__init[428] = (2560 as i32);
__init[429] = (2560 as i32);
__init[430] = (2560 as i32);
__init[431] = (2560 as i32);
__init[432] = (2560 as i32);
__init[433] = (2560 as i32);
__init[434] = (2560 as i32);
__init[435] = (2560 as i32);
__init[436] = (2560 as i32);
__init[437] = (2560 as i32);
__init[438] = (2560 as i32);
__init[439] = (2560 as i32);
__init[440] = (2560 as i32);
__init[441] = (2560 as i32);
__init[442] = (2560 as i32);
__init[443] = (2560 as i32);
__init[444] = (2560 as i32);
__init[445] = (2560 as i32);
__init[446] = (2560 as i32);
__init[447] = (2560 as i32);
__init[448] = (2560 as i32);
__init[449] = (2560 as i32);
__init[450] = (2560 as i32);
__init[451] = (2560 as i32);
__init[452] = (2560 as i32);
__init[453] = (2560 as i32);
__init[454] = (2560 as i32);
__init[455] = (2560 as i32);
__init[456] = (2560 as i32);
__init[457] = (2560 as i32);
__init[458] = (2560 as i32);
__init[459] = (2560 as i32);
__init[460] = (2560 as i32);
__init[461] = (2560 as i32);
__init[462] = (2560 as i32);
__init[463] = (2560 as i32);
__init[464] = (2560 as i32);
__init[465] = (2560 as i32);
__init[466] = (2560 as i32);
__init[467] = (2560 as i32);
__init[468] = (2560 as i32);
__init[469] = (2560 as i32);
__init[470] = (2560 as i32);
__init[471] = (2560 as i32);
__init[472] = (2560 as i32);
__init[473] = (2560 as i32);
__init[474] = (2560 as i32);
__init[475] = (2560 as i32);
__init[476] = (2560 as i32);
__init[477] = (2560 as i32);
__init[478] = (2560 as i32);
__init[479] = (2560 as i32);
__init[480] = (2560 as i32);
__init[481] = (2560 as i32);
__init[482] = (2560 as i32);
__init[483] = (2560 as i32);
__init[484] = (2560 as i32);
__init[485] = (2560 as i32);
__init[486] = (2560 as i32);
__init[487] = (2560 as i32);
__init[488] = (2560 as i32);
__init[489] = (2560 as i32);
__init[490] = (2560 as i32);
__init[491] = (2560 as i32);
__init[492] = (2560 as i32);
__init[493] = (2560 as i32);
__init[494] = (2560 as i32);
__init[495] = (2560 as i32);
__init[496] = (2560 as i32);
__init[497] = (2560 as i32);
__init[498] = (2560 as i32);
__init[499] = (2560 as i32);
__init[500] = (2560 as i32);
__init[501] = (2560 as i32);
__init[502] = (2560 as i32);
__init[503] = (2560 as i32);
__init[504] = (2560 as i32);
__init[505] = (2560 as i32);
__init[506] = (2560 as i32);
__init[507] = (2560 as i32);
__init[508] = (2560 as i32);
__init[509] = (2560 as i32);
__init[510] = (2560 as i32);
__init[511] = (2560 as i32);
__init[512] = (2560 as i32);
__init[513] = (2560 as i32);
__init[514] = (2560 as i32);
__init[515] = (2560 as i32);
__init[516] = (2560 as i32);
__init[517] = (2560 as i32);
__init[518] = (2560 as i32);
__init[519] = (2560 as i32);
__init[520] = (2560 as i32);
__init[521] = (2560 as i32);
__init[522] = (2560 as i32);
__init[523] = (2560 as i32);
__init[524] = (2560 as i32);
__init[525] = (2560 as i32);
__init[526] = (2560 as i32);
__init[527] = (2560 as i32);
__init[528] = (2560 as i32);
__init[529] = (2560 as i32);
__init[530] = (2560 as i32);
__init[531] = (2560 as i32);
__init[532] = (2560 as i32);
__init[533] = (2560 as i32);
__init[534] = (2560 as i32);
__init[535] = (2560 as i32);
__init[536] = (2560 as i32);
__init[537] = (2560 as i32);
__init[538] = (2560 as i32);
__init[539] = (2560 as i32);
__init[540] = (2560 as i32);
__init[541] = (2560 as i32);
__init[542] = (2560 as i32);
__init[543] = (2560 as i32);
__init[544] = (2560 as i32);
__init[545] = (2560 as i32);
__init[546] = (2560 as i32);
__init[547] = (2560 as i32);
__init[548] = (2560 as i32);
__init[549] = (2560 as i32);
__init[550] = (2560 as i32);
__init[551] = (2560 as i32);
__init[552] = (2560 as i32);
__init[553] = (2560 as i32);
__init[554] = (2560 as i32);
__init[555] = (2560 as i32);
__init[556] = (2560 as i32);
__init[557] = (2560 as i32);
__init[558] = (2560 as i32);
__init[559] = (2560 as i32);
__init[560] = (2560 as i32);
__init[561] = (2560 as i32);
__init[562] = (2560 as i32);
__init[563] = (2560 as i32);
__init[564] = (2560 as i32);
__init[565] = (2560 as i32);
__init[566] = (2560 as i32);
__init[567] = (2560 as i32);
__init[568] = (2560 as i32);
__init[569] = (2560 as i32);
__init[570] = (2560 as i32);
__init[571] = (2560 as i32);
__init[572] = (2560 as i32);
__init[573] = (2560 as i32);
__init[574] = (2560 as i32);
__init[575] = (2560 as i32);
__init[576] = (2560 as i32);
__init[577] = (2560 as i32);
__init[578] = (2560 as i32);
__init[579] = (2560 as i32);
__init[580] = (2560 as i32);
__init[581] = (2560 as i32);
__init[582] = (2560 as i32);
__init[583] = (2560 as i32);
__init[584] = (2560 as i32);
__init[585] = (2560 as i32);
__init[586] = (2560 as i32);
__init[587] = (2560 as i32);
__init[588] = (2560 as i32);
__init[589] = (2560 as i32);
__init[590] = (2560 as i32);
__init[591] = (2560 as i32);
__init[592] = (2560 as i32);
__init[593] = (2560 as i32);
__init[594] = (2560 as i32);
__init[595] = (2560 as i32);
__init[596] = (2560 as i32);
__init[597] = (2560 as i32);
__init[598] = (2560 as i32);
__init[599] = (2560 as i32);
__init[600] = (2560 as i32);
__init[601] = (2560 as i32);
__init[602] = (2560 as i32);
__init[603] = (2560 as i32);
__init[604] = (2560 as i32);
__init[605] = (2560 as i32);
__init[606] = (2560 as i32);
__init[607] = (2560 as i32);
__init[608] = (2560 as i32);
__init[609] = (2560 as i32);
__init[610] = (2560 as i32);
__init[611] = (2560 as i32);
__init[612] = (2560 as i32);
__init[613] = (2560 as i32);
__init[614] = (2560 as i32);
__init[615] = (2560 as i32);
__init[616] = (2560 as i32);
__init[617] = (2560 as i32);
__init[618] = (2560 as i32);
__init[619] = (2560 as i32);
__init[620] = (2560 as i32);
__init[621] = (2560 as i32);
__init[622] = (2560 as i32);
__init[623] = (2560 as i32);
__init[624] = (2560 as i32);
__init[625] = (2560 as i32);
__init[626] = (2560 as i32);
__init[627] = (2560 as i32);
__init[628] = (2560 as i32);
__init[629] = (2560 as i32);
__init[630] = (2560 as i32);
__init[631] = (2560 as i32);
__init[632] = (2560 as i32);
__init[633] = (2560 as i32);
__init[634] = (2560 as i32);
__init[635] = (2560 as i32);
__init[636] = (2560 as i32);
__init[637] = (2560 as i32);
__init[638] = (2560 as i32);
__init[639] = (2560 as i32);
__init[640] = (2560 as i32);
__init[641] = (2560 as i32);
__init[642] = (2560 as i32);
__init[643] = (2560 as i32);
__init[644] = (2560 as i32);
__init[645] = (2560 as i32);
__init[646] = (2560 as i32);
__init[647] = (2560 as i32);
__init } };
    pub static mut PS_Config_Lmt_FW_Rawdata_N: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = (240 as i32);
__init[1] = (240 as i32);
__init[2] = (240 as i32);
__init[3] = (240 as i32);
__init[4] = (240 as i32);
__init[5] = (240 as i32);
__init[6] = (240 as i32);
__init[7] = (240 as i32);
__init[8] = (240 as i32);
__init[9] = (240 as i32);
__init[10] = (240 as i32);
__init[11] = (240 as i32);
__init[12] = (240 as i32);
__init[13] = (240 as i32);
__init[14] = (240 as i32);
__init[15] = (240 as i32);
__init[16] = (240 as i32);
__init[17] = (240 as i32);
__init[18] = (240 as i32);
__init[19] = (240 as i32);
__init[20] = (240 as i32);
__init[21] = (240 as i32);
__init[22] = (240 as i32);
__init[23] = (240 as i32);
__init[24] = (240 as i32);
__init[25] = (240 as i32);
__init[26] = (240 as i32);
__init[27] = (240 as i32);
__init[28] = (240 as i32);
__init[29] = (240 as i32);
__init[30] = (240 as i32);
__init[31] = (240 as i32);
__init[32] = (240 as i32);
__init[33] = (240 as i32);
__init[34] = (240 as i32);
__init[35] = (240 as i32);
__init[36] = (240 as i32);
__init[37] = (240 as i32);
__init[38] = (240 as i32);
__init[39] = (240 as i32);
__init[40] = (240 as i32);
__init[41] = (240 as i32);
__init[42] = (240 as i32);
__init[43] = (240 as i32);
__init[44] = (240 as i32);
__init[45] = (240 as i32);
__init[46] = (240 as i32);
__init[47] = (240 as i32);
__init[48] = (240 as i32);
__init[49] = (240 as i32);
__init[50] = (240 as i32);
__init[51] = (240 as i32);
__init[52] = (240 as i32);
__init[53] = (240 as i32);
__init[54] = (240 as i32);
__init[55] = (240 as i32);
__init[56] = (240 as i32);
__init[57] = (240 as i32);
__init[58] = (240 as i32);
__init[59] = (240 as i32);
__init[60] = (240 as i32);
__init[61] = (240 as i32);
__init[62] = (240 as i32);
__init[63] = (240 as i32);
__init[64] = (240 as i32);
__init[65] = (240 as i32);
__init[66] = (240 as i32);
__init[67] = (240 as i32);
__init[68] = (240 as i32);
__init[69] = (240 as i32);
__init[70] = (240 as i32);
__init[71] = (240 as i32);
__init[72] = (240 as i32);
__init[73] = (240 as i32);
__init[74] = (240 as i32);
__init[75] = (240 as i32);
__init[76] = (240 as i32);
__init[77] = (240 as i32);
__init[78] = (240 as i32);
__init[79] = (240 as i32);
__init[80] = (240 as i32);
__init[81] = (240 as i32);
__init[82] = (240 as i32);
__init[83] = (240 as i32);
__init[84] = (240 as i32);
__init[85] = (240 as i32);
__init[86] = (240 as i32);
__init[87] = (240 as i32);
__init[88] = (240 as i32);
__init[89] = (240 as i32);
__init[90] = (240 as i32);
__init[91] = (240 as i32);
__init[92] = (240 as i32);
__init[93] = (240 as i32);
__init[94] = (240 as i32);
__init[95] = (240 as i32);
__init[96] = (240 as i32);
__init[97] = (240 as i32);
__init[98] = (240 as i32);
__init[99] = (240 as i32);
__init[100] = (240 as i32);
__init[101] = (240 as i32);
__init[102] = (240 as i32);
__init[103] = (240 as i32);
__init[104] = (240 as i32);
__init[105] = (240 as i32);
__init[106] = (240 as i32);
__init[107] = (240 as i32);
__init[108] = (240 as i32);
__init[109] = (240 as i32);
__init[110] = (240 as i32);
__init[111] = (240 as i32);
__init[112] = (240 as i32);
__init[113] = (240 as i32);
__init[114] = (240 as i32);
__init[115] = (240 as i32);
__init[116] = (240 as i32);
__init[117] = (240 as i32);
__init[118] = (240 as i32);
__init[119] = (240 as i32);
__init[120] = (240 as i32);
__init[121] = (240 as i32);
__init[122] = (240 as i32);
__init[123] = (240 as i32);
__init[124] = (240 as i32);
__init[125] = (240 as i32);
__init[126] = (240 as i32);
__init[127] = (240 as i32);
__init[128] = (240 as i32);
__init[129] = (240 as i32);
__init[130] = (240 as i32);
__init[131] = (240 as i32);
__init[132] = (240 as i32);
__init[133] = (240 as i32);
__init[134] = (240 as i32);
__init[135] = (240 as i32);
__init[136] = (240 as i32);
__init[137] = (240 as i32);
__init[138] = (240 as i32);
__init[139] = (240 as i32);
__init[140] = (240 as i32);
__init[141] = (240 as i32);
__init[142] = (240 as i32);
__init[143] = (240 as i32);
__init[144] = (240 as i32);
__init[145] = (240 as i32);
__init[146] = (240 as i32);
__init[147] = (240 as i32);
__init[148] = (240 as i32);
__init[149] = (240 as i32);
__init[150] = (240 as i32);
__init[151] = (240 as i32);
__init[152] = (240 as i32);
__init[153] = (240 as i32);
__init[154] = (240 as i32);
__init[155] = (240 as i32);
__init[156] = (240 as i32);
__init[157] = (240 as i32);
__init[158] = (240 as i32);
__init[159] = (240 as i32);
__init[160] = (240 as i32);
__init[161] = (240 as i32);
__init[162] = (240 as i32);
__init[163] = (240 as i32);
__init[164] = (240 as i32);
__init[165] = (240 as i32);
__init[166] = (240 as i32);
__init[167] = (240 as i32);
__init[168] = (240 as i32);
__init[169] = (240 as i32);
__init[170] = (240 as i32);
__init[171] = (240 as i32);
__init[172] = (240 as i32);
__init[173] = (240 as i32);
__init[174] = (240 as i32);
__init[175] = (240 as i32);
__init[176] = (240 as i32);
__init[177] = (240 as i32);
__init[178] = (240 as i32);
__init[179] = (240 as i32);
__init[180] = (240 as i32);
__init[181] = (240 as i32);
__init[182] = (240 as i32);
__init[183] = (240 as i32);
__init[184] = (240 as i32);
__init[185] = (240 as i32);
__init[186] = (240 as i32);
__init[187] = (240 as i32);
__init[188] = (240 as i32);
__init[189] = (240 as i32);
__init[190] = (240 as i32);
__init[191] = (240 as i32);
__init[192] = (240 as i32);
__init[193] = (240 as i32);
__init[194] = (240 as i32);
__init[195] = (240 as i32);
__init[196] = (240 as i32);
__init[197] = (240 as i32);
__init[198] = (240 as i32);
__init[199] = (240 as i32);
__init[200] = (240 as i32);
__init[201] = (240 as i32);
__init[202] = (240 as i32);
__init[203] = (240 as i32);
__init[204] = (240 as i32);
__init[205] = (240 as i32);
__init[206] = (240 as i32);
__init[207] = (240 as i32);
__init[208] = (240 as i32);
__init[209] = (240 as i32);
__init[210] = (240 as i32);
__init[211] = (240 as i32);
__init[212] = (240 as i32);
__init[213] = (240 as i32);
__init[214] = (240 as i32);
__init[215] = (240 as i32);
__init[216] = (240 as i32);
__init[217] = (240 as i32);
__init[218] = (240 as i32);
__init[219] = (240 as i32);
__init[220] = (240 as i32);
__init[221] = (240 as i32);
__init[222] = (240 as i32);
__init[223] = (240 as i32);
__init[224] = (240 as i32);
__init[225] = (240 as i32);
__init[226] = (240 as i32);
__init[227] = (240 as i32);
__init[228] = (240 as i32);
__init[229] = (240 as i32);
__init[230] = (240 as i32);
__init[231] = (240 as i32);
__init[232] = (240 as i32);
__init[233] = (240 as i32);
__init[234] = (240 as i32);
__init[235] = (240 as i32);
__init[236] = (240 as i32);
__init[237] = (240 as i32);
__init[238] = (240 as i32);
__init[239] = (240 as i32);
__init[240] = (240 as i32);
__init[241] = (240 as i32);
__init[242] = (240 as i32);
__init[243] = (240 as i32);
__init[244] = (240 as i32);
__init[245] = (240 as i32);
__init[246] = (240 as i32);
__init[247] = (240 as i32);
__init[248] = (240 as i32);
__init[249] = (240 as i32);
__init[250] = (240 as i32);
__init[251] = (240 as i32);
__init[252] = (240 as i32);
__init[253] = (240 as i32);
__init[254] = (240 as i32);
__init[255] = (240 as i32);
__init[256] = (240 as i32);
__init[257] = (240 as i32);
__init[258] = (240 as i32);
__init[259] = (240 as i32);
__init[260] = (240 as i32);
__init[261] = (240 as i32);
__init[262] = (240 as i32);
__init[263] = (240 as i32);
__init[264] = (240 as i32);
__init[265] = (240 as i32);
__init[266] = (240 as i32);
__init[267] = (240 as i32);
__init[268] = (240 as i32);
__init[269] = (240 as i32);
__init[270] = (240 as i32);
__init[271] = (240 as i32);
__init[272] = (240 as i32);
__init[273] = (240 as i32);
__init[274] = (240 as i32);
__init[275] = (240 as i32);
__init[276] = (240 as i32);
__init[277] = (240 as i32);
__init[278] = (240 as i32);
__init[279] = (240 as i32);
__init[280] = (240 as i32);
__init[281] = (240 as i32);
__init[282] = (240 as i32);
__init[283] = (240 as i32);
__init[284] = (240 as i32);
__init[285] = (240 as i32);
__init[286] = (240 as i32);
__init[287] = (240 as i32);
__init[288] = (240 as i32);
__init[289] = (240 as i32);
__init[290] = (240 as i32);
__init[291] = (240 as i32);
__init[292] = (240 as i32);
__init[293] = (240 as i32);
__init[294] = (240 as i32);
__init[295] = (240 as i32);
__init[296] = (240 as i32);
__init[297] = (240 as i32);
__init[298] = (240 as i32);
__init[299] = (240 as i32);
__init[300] = (240 as i32);
__init[301] = (240 as i32);
__init[302] = (240 as i32);
__init[303] = (240 as i32);
__init[304] = (240 as i32);
__init[305] = (240 as i32);
__init[306] = (240 as i32);
__init[307] = (240 as i32);
__init[308] = (240 as i32);
__init[309] = (240 as i32);
__init[310] = (240 as i32);
__init[311] = (240 as i32);
__init[312] = (240 as i32);
__init[313] = (240 as i32);
__init[314] = (240 as i32);
__init[315] = (240 as i32);
__init[316] = (240 as i32);
__init[317] = (240 as i32);
__init[318] = (240 as i32);
__init[319] = (240 as i32);
__init[320] = (240 as i32);
__init[321] = (240 as i32);
__init[322] = (240 as i32);
__init[323] = (240 as i32);
__init[324] = (240 as i32);
__init[325] = (240 as i32);
__init[326] = (240 as i32);
__init[327] = (240 as i32);
__init[328] = (240 as i32);
__init[329] = (240 as i32);
__init[330] = (240 as i32);
__init[331] = (240 as i32);
__init[332] = (240 as i32);
__init[333] = (240 as i32);
__init[334] = (240 as i32);
__init[335] = (240 as i32);
__init[336] = (240 as i32);
__init[337] = (240 as i32);
__init[338] = (240 as i32);
__init[339] = (240 as i32);
__init[340] = (240 as i32);
__init[341] = (240 as i32);
__init[342] = (240 as i32);
__init[343] = (240 as i32);
__init[344] = (240 as i32);
__init[345] = (240 as i32);
__init[346] = (240 as i32);
__init[347] = (240 as i32);
__init[348] = (240 as i32);
__init[349] = (240 as i32);
__init[350] = (240 as i32);
__init[351] = (240 as i32);
__init[352] = (240 as i32);
__init[353] = (240 as i32);
__init[354] = (240 as i32);
__init[355] = (240 as i32);
__init[356] = (240 as i32);
__init[357] = (240 as i32);
__init[358] = (240 as i32);
__init[359] = (240 as i32);
__init[360] = (240 as i32);
__init[361] = (240 as i32);
__init[362] = (240 as i32);
__init[363] = (240 as i32);
__init[364] = (240 as i32);
__init[365] = (240 as i32);
__init[366] = (240 as i32);
__init[367] = (240 as i32);
__init[368] = (240 as i32);
__init[369] = (240 as i32);
__init[370] = (240 as i32);
__init[371] = (240 as i32);
__init[372] = (240 as i32);
__init[373] = (240 as i32);
__init[374] = (240 as i32);
__init[375] = (240 as i32);
__init[376] = (240 as i32);
__init[377] = (240 as i32);
__init[378] = (240 as i32);
__init[379] = (240 as i32);
__init[380] = (240 as i32);
__init[381] = (240 as i32);
__init[382] = (240 as i32);
__init[383] = (240 as i32);
__init[384] = (240 as i32);
__init[385] = (240 as i32);
__init[386] = (240 as i32);
__init[387] = (240 as i32);
__init[388] = (240 as i32);
__init[389] = (240 as i32);
__init[390] = (240 as i32);
__init[391] = (240 as i32);
__init[392] = (240 as i32);
__init[393] = (240 as i32);
__init[394] = (240 as i32);
__init[395] = (240 as i32);
__init[396] = (240 as i32);
__init[397] = (240 as i32);
__init[398] = (240 as i32);
__init[399] = (240 as i32);
__init[400] = (240 as i32);
__init[401] = (240 as i32);
__init[402] = (240 as i32);
__init[403] = (240 as i32);
__init[404] = (240 as i32);
__init[405] = (240 as i32);
__init[406] = (240 as i32);
__init[407] = (240 as i32);
__init[408] = (240 as i32);
__init[409] = (240 as i32);
__init[410] = (240 as i32);
__init[411] = (240 as i32);
__init[412] = (240 as i32);
__init[413] = (240 as i32);
__init[414] = (240 as i32);
__init[415] = (240 as i32);
__init[416] = (240 as i32);
__init[417] = (240 as i32);
__init[418] = (240 as i32);
__init[419] = (240 as i32);
__init[420] = (240 as i32);
__init[421] = (240 as i32);
__init[422] = (240 as i32);
__init[423] = (240 as i32);
__init[424] = (240 as i32);
__init[425] = (240 as i32);
__init[426] = (240 as i32);
__init[427] = (240 as i32);
__init[428] = (240 as i32);
__init[429] = (240 as i32);
__init[430] = (240 as i32);
__init[431] = (240 as i32);
__init[432] = (240 as i32);
__init[433] = (240 as i32);
__init[434] = (240 as i32);
__init[435] = (240 as i32);
__init[436] = (240 as i32);
__init[437] = (240 as i32);
__init[438] = (240 as i32);
__init[439] = (240 as i32);
__init[440] = (240 as i32);
__init[441] = (240 as i32);
__init[442] = (240 as i32);
__init[443] = (240 as i32);
__init[444] = (240 as i32);
__init[445] = (240 as i32);
__init[446] = (240 as i32);
__init[447] = (240 as i32);
__init[448] = (240 as i32);
__init[449] = (240 as i32);
__init[450] = (240 as i32);
__init[451] = (240 as i32);
__init[452] = (240 as i32);
__init[453] = (240 as i32);
__init[454] = (240 as i32);
__init[455] = (240 as i32);
__init[456] = (240 as i32);
__init[457] = (240 as i32);
__init[458] = (240 as i32);
__init[459] = (240 as i32);
__init[460] = (240 as i32);
__init[461] = (240 as i32);
__init[462] = (240 as i32);
__init[463] = (240 as i32);
__init[464] = (240 as i32);
__init[465] = (240 as i32);
__init[466] = (240 as i32);
__init[467] = (240 as i32);
__init[468] = (240 as i32);
__init[469] = (240 as i32);
__init[470] = (240 as i32);
__init[471] = (240 as i32);
__init[472] = (240 as i32);
__init[473] = (240 as i32);
__init[474] = (240 as i32);
__init[475] = (240 as i32);
__init[476] = (240 as i32);
__init[477] = (240 as i32);
__init[478] = (240 as i32);
__init[479] = (240 as i32);
__init[480] = (240 as i32);
__init[481] = (240 as i32);
__init[482] = (240 as i32);
__init[483] = (240 as i32);
__init[484] = (240 as i32);
__init[485] = (240 as i32);
__init[486] = (240 as i32);
__init[487] = (240 as i32);
__init[488] = (240 as i32);
__init[489] = (240 as i32);
__init[490] = (240 as i32);
__init[491] = (240 as i32);
__init[492] = (240 as i32);
__init[493] = (240 as i32);
__init[494] = (240 as i32);
__init[495] = (240 as i32);
__init[496] = (240 as i32);
__init[497] = (240 as i32);
__init[498] = (240 as i32);
__init[499] = (240 as i32);
__init[500] = (240 as i32);
__init[501] = (240 as i32);
__init[502] = (240 as i32);
__init[503] = (240 as i32);
__init[504] = (240 as i32);
__init[505] = (240 as i32);
__init[506] = (240 as i32);
__init[507] = (240 as i32);
__init[508] = (240 as i32);
__init[509] = (240 as i32);
__init[510] = (240 as i32);
__init[511] = (240 as i32);
__init[512] = (240 as i32);
__init[513] = (240 as i32);
__init[514] = (240 as i32);
__init[515] = (240 as i32);
__init[516] = (240 as i32);
__init[517] = (240 as i32);
__init[518] = (240 as i32);
__init[519] = (240 as i32);
__init[520] = (240 as i32);
__init[521] = (240 as i32);
__init[522] = (240 as i32);
__init[523] = (240 as i32);
__init[524] = (240 as i32);
__init[525] = (240 as i32);
__init[526] = (240 as i32);
__init[527] = (240 as i32);
__init[528] = (240 as i32);
__init[529] = (240 as i32);
__init[530] = (240 as i32);
__init[531] = (240 as i32);
__init[532] = (240 as i32);
__init[533] = (240 as i32);
__init[534] = (240 as i32);
__init[535] = (240 as i32);
__init[536] = (240 as i32);
__init[537] = (240 as i32);
__init[538] = (240 as i32);
__init[539] = (240 as i32);
__init[540] = (240 as i32);
__init[541] = (240 as i32);
__init[542] = (240 as i32);
__init[543] = (240 as i32);
__init[544] = (240 as i32);
__init[545] = (240 as i32);
__init[546] = (240 as i32);
__init[547] = (240 as i32);
__init[548] = (240 as i32);
__init[549] = (240 as i32);
__init[550] = (240 as i32);
__init[551] = (240 as i32);
__init[552] = (240 as i32);
__init[553] = (240 as i32);
__init[554] = (240 as i32);
__init[555] = (240 as i32);
__init[556] = (240 as i32);
__init[557] = (240 as i32);
__init[558] = (240 as i32);
__init[559] = (240 as i32);
__init[560] = (240 as i32);
__init[561] = (240 as i32);
__init[562] = (240 as i32);
__init[563] = (240 as i32);
__init[564] = (240 as i32);
__init[565] = (240 as i32);
__init[566] = (240 as i32);
__init[567] = (240 as i32);
__init[568] = (240 as i32);
__init[569] = (240 as i32);
__init[570] = (240 as i32);
__init[571] = (240 as i32);
__init[572] = (240 as i32);
__init[573] = (240 as i32);
__init[574] = (240 as i32);
__init[575] = (240 as i32);
__init[576] = (240 as i32);
__init[577] = (240 as i32);
__init[578] = (240 as i32);
__init[579] = (240 as i32);
__init[580] = (240 as i32);
__init[581] = (240 as i32);
__init[582] = (240 as i32);
__init[583] = (240 as i32);
__init[584] = (240 as i32);
__init[585] = (240 as i32);
__init[586] = (240 as i32);
__init[587] = (240 as i32);
__init[588] = (240 as i32);
__init[589] = (240 as i32);
__init[590] = (240 as i32);
__init[591] = (240 as i32);
__init[592] = (240 as i32);
__init[593] = (240 as i32);
__init[594] = (240 as i32);
__init[595] = (240 as i32);
__init[596] = (240 as i32);
__init[597] = (240 as i32);
__init[598] = (240 as i32);
__init[599] = (240 as i32);
__init[600] = (240 as i32);
__init[601] = (240 as i32);
__init[602] = (240 as i32);
__init[603] = (240 as i32);
__init[604] = (240 as i32);
__init[605] = (240 as i32);
__init[606] = (240 as i32);
__init[607] = (240 as i32);
__init[608] = (240 as i32);
__init[609] = (240 as i32);
__init[610] = (240 as i32);
__init[611] = (240 as i32);
__init[612] = (240 as i32);
__init[613] = (240 as i32);
__init[614] = (240 as i32);
__init[615] = (240 as i32);
__init[616] = (240 as i32);
__init[617] = (240 as i32);
__init[618] = (240 as i32);
__init[619] = (240 as i32);
__init[620] = (240 as i32);
__init[621] = (240 as i32);
__init[622] = (240 as i32);
__init[623] = (240 as i32);
__init[624] = (240 as i32);
__init[625] = (240 as i32);
__init[626] = (240 as i32);
__init[627] = (240 as i32);
__init[628] = (240 as i32);
__init[629] = (240 as i32);
__init[630] = (240 as i32);
__init[631] = (240 as i32);
__init[632] = (240 as i32);
__init[633] = (240 as i32);
__init[634] = (240 as i32);
__init[635] = (240 as i32);
__init[636] = (240 as i32);
__init[637] = (240 as i32);
__init[638] = (240 as i32);
__init[639] = (240 as i32);
__init[640] = (240 as i32);
__init[641] = (240 as i32);
__init[642] = (240 as i32);
__init[643] = (240 as i32);
__init[644] = (240 as i32);
__init[645] = (240 as i32);
__init[646] = (240 as i32);
__init[647] = (240 as i32);
__init } };
    pub static mut PS_Config_Lmt_FW_CC_P: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = (314 as i32);
__init[1] = (314 as i32);
__init[2] = (314 as i32);
__init[3] = (314 as i32);
__init[4] = (314 as i32);
__init[5] = (314 as i32);
__init[6] = (314 as i32);
__init[7] = (314 as i32);
__init[8] = (314 as i32);
__init[9] = (314 as i32);
__init[10] = (314 as i32);
__init[11] = (314 as i32);
__init[12] = (314 as i32);
__init[13] = (314 as i32);
__init[14] = (314 as i32);
__init[15] = (314 as i32);
__init[16] = (314 as i32);
__init[17] = (314 as i32);
__init[18] = (314 as i32);
__init[19] = (314 as i32);
__init[20] = (314 as i32);
__init[21] = (314 as i32);
__init[22] = (314 as i32);
__init[23] = (314 as i32);
__init[24] = (314 as i32);
__init[25] = (314 as i32);
__init[26] = (314 as i32);
__init[27] = (314 as i32);
__init[28] = (314 as i32);
__init[29] = (314 as i32);
__init[30] = (314 as i32);
__init[31] = (314 as i32);
__init[32] = (314 as i32);
__init[33] = (314 as i32);
__init[34] = (314 as i32);
__init[35] = (314 as i32);
__init[36] = (314 as i32);
__init[37] = (314 as i32);
__init[38] = (314 as i32);
__init[39] = (314 as i32);
__init[40] = (314 as i32);
__init[41] = (314 as i32);
__init[42] = (314 as i32);
__init[43] = (314 as i32);
__init[44] = (314 as i32);
__init[45] = (314 as i32);
__init[46] = (314 as i32);
__init[47] = (314 as i32);
__init[48] = (314 as i32);
__init[49] = (314 as i32);
__init[50] = (314 as i32);
__init[51] = (314 as i32);
__init[52] = (314 as i32);
__init[53] = (314 as i32);
__init[54] = (314 as i32);
__init[55] = (314 as i32);
__init[56] = (314 as i32);
__init[57] = (314 as i32);
__init[58] = (314 as i32);
__init[59] = (314 as i32);
__init[60] = (314 as i32);
__init[61] = (314 as i32);
__init[62] = (314 as i32);
__init[63] = (314 as i32);
__init[64] = (314 as i32);
__init[65] = (314 as i32);
__init[66] = (314 as i32);
__init[67] = (314 as i32);
__init[68] = (314 as i32);
__init[69] = (314 as i32);
__init[70] = (314 as i32);
__init[71] = (314 as i32);
__init[72] = (314 as i32);
__init[73] = (314 as i32);
__init[74] = (314 as i32);
__init[75] = (314 as i32);
__init[76] = (314 as i32);
__init[77] = (314 as i32);
__init[78] = (314 as i32);
__init[79] = (314 as i32);
__init[80] = (314 as i32);
__init[81] = (314 as i32);
__init[82] = (314 as i32);
__init[83] = (314 as i32);
__init[84] = (314 as i32);
__init[85] = (314 as i32);
__init[86] = (314 as i32);
__init[87] = (314 as i32);
__init[88] = (314 as i32);
__init[89] = (314 as i32);
__init[90] = (314 as i32);
__init[91] = (314 as i32);
__init[92] = (314 as i32);
__init[93] = (314 as i32);
__init[94] = (314 as i32);
__init[95] = (314 as i32);
__init[96] = (314 as i32);
__init[97] = (314 as i32);
__init[98] = (314 as i32);
__init[99] = (314 as i32);
__init[100] = (314 as i32);
__init[101] = (314 as i32);
__init[102] = (314 as i32);
__init[103] = (314 as i32);
__init[104] = (314 as i32);
__init[105] = (314 as i32);
__init[106] = (314 as i32);
__init[107] = (314 as i32);
__init[108] = (314 as i32);
__init[109] = (314 as i32);
__init[110] = (314 as i32);
__init[111] = (314 as i32);
__init[112] = (314 as i32);
__init[113] = (314 as i32);
__init[114] = (314 as i32);
__init[115] = (314 as i32);
__init[116] = (314 as i32);
__init[117] = (314 as i32);
__init[118] = (314 as i32);
__init[119] = (314 as i32);
__init[120] = (314 as i32);
__init[121] = (314 as i32);
__init[122] = (314 as i32);
__init[123] = (314 as i32);
__init[124] = (314 as i32);
__init[125] = (314 as i32);
__init[126] = (314 as i32);
__init[127] = (314 as i32);
__init[128] = (314 as i32);
__init[129] = (314 as i32);
__init[130] = (314 as i32);
__init[131] = (314 as i32);
__init[132] = (314 as i32);
__init[133] = (314 as i32);
__init[134] = (314 as i32);
__init[135] = (314 as i32);
__init[136] = (314 as i32);
__init[137] = (314 as i32);
__init[138] = (314 as i32);
__init[139] = (314 as i32);
__init[140] = (314 as i32);
__init[141] = (314 as i32);
__init[142] = (314 as i32);
__init[143] = (314 as i32);
__init[144] = (314 as i32);
__init[145] = (314 as i32);
__init[146] = (314 as i32);
__init[147] = (314 as i32);
__init[148] = (314 as i32);
__init[149] = (314 as i32);
__init[150] = (314 as i32);
__init[151] = (314 as i32);
__init[152] = (314 as i32);
__init[153] = (314 as i32);
__init[154] = (314 as i32);
__init[155] = (314 as i32);
__init[156] = (314 as i32);
__init[157] = (314 as i32);
__init[158] = (314 as i32);
__init[159] = (314 as i32);
__init[160] = (314 as i32);
__init[161] = (314 as i32);
__init[162] = (314 as i32);
__init[163] = (314 as i32);
__init[164] = (314 as i32);
__init[165] = (314 as i32);
__init[166] = (314 as i32);
__init[167] = (314 as i32);
__init[168] = (314 as i32);
__init[169] = (314 as i32);
__init[170] = (314 as i32);
__init[171] = (314 as i32);
__init[172] = (314 as i32);
__init[173] = (314 as i32);
__init[174] = (314 as i32);
__init[175] = (314 as i32);
__init[176] = (314 as i32);
__init[177] = (314 as i32);
__init[178] = (314 as i32);
__init[179] = (314 as i32);
__init[180] = (314 as i32);
__init[181] = (314 as i32);
__init[182] = (314 as i32);
__init[183] = (314 as i32);
__init[184] = (314 as i32);
__init[185] = (314 as i32);
__init[186] = (314 as i32);
__init[187] = (314 as i32);
__init[188] = (314 as i32);
__init[189] = (314 as i32);
__init[190] = (314 as i32);
__init[191] = (314 as i32);
__init[192] = (314 as i32);
__init[193] = (314 as i32);
__init[194] = (314 as i32);
__init[195] = (314 as i32);
__init[196] = (314 as i32);
__init[197] = (314 as i32);
__init[198] = (314 as i32);
__init[199] = (314 as i32);
__init[200] = (314 as i32);
__init[201] = (314 as i32);
__init[202] = (314 as i32);
__init[203] = (314 as i32);
__init[204] = (314 as i32);
__init[205] = (314 as i32);
__init[206] = (314 as i32);
__init[207] = (314 as i32);
__init[208] = (314 as i32);
__init[209] = (314 as i32);
__init[210] = (314 as i32);
__init[211] = (314 as i32);
__init[212] = (314 as i32);
__init[213] = (314 as i32);
__init[214] = (314 as i32);
__init[215] = (314 as i32);
__init[216] = (314 as i32);
__init[217] = (314 as i32);
__init[218] = (314 as i32);
__init[219] = (314 as i32);
__init[220] = (314 as i32);
__init[221] = (314 as i32);
__init[222] = (314 as i32);
__init[223] = (314 as i32);
__init[224] = (314 as i32);
__init[225] = (314 as i32);
__init[226] = (314 as i32);
__init[227] = (314 as i32);
__init[228] = (314 as i32);
__init[229] = (314 as i32);
__init[230] = (314 as i32);
__init[231] = (314 as i32);
__init[232] = (314 as i32);
__init[233] = (314 as i32);
__init[234] = (314 as i32);
__init[235] = (314 as i32);
__init[236] = (314 as i32);
__init[237] = (314 as i32);
__init[238] = (314 as i32);
__init[239] = (314 as i32);
__init[240] = (314 as i32);
__init[241] = (314 as i32);
__init[242] = (314 as i32);
__init[243] = (314 as i32);
__init[244] = (314 as i32);
__init[245] = (314 as i32);
__init[246] = (314 as i32);
__init[247] = (314 as i32);
__init[248] = (314 as i32);
__init[249] = (314 as i32);
__init[250] = (314 as i32);
__init[251] = (314 as i32);
__init[252] = (314 as i32);
__init[253] = (314 as i32);
__init[254] = (314 as i32);
__init[255] = (314 as i32);
__init[256] = (314 as i32);
__init[257] = (314 as i32);
__init[258] = (314 as i32);
__init[259] = (314 as i32);
__init[260] = (314 as i32);
__init[261] = (314 as i32);
__init[262] = (314 as i32);
__init[263] = (314 as i32);
__init[264] = (314 as i32);
__init[265] = (314 as i32);
__init[266] = (314 as i32);
__init[267] = (314 as i32);
__init[268] = (314 as i32);
__init[269] = (314 as i32);
__init[270] = (314 as i32);
__init[271] = (314 as i32);
__init[272] = (314 as i32);
__init[273] = (314 as i32);
__init[274] = (314 as i32);
__init[275] = (314 as i32);
__init[276] = (314 as i32);
__init[277] = (314 as i32);
__init[278] = (314 as i32);
__init[279] = (314 as i32);
__init[280] = (314 as i32);
__init[281] = (314 as i32);
__init[282] = (314 as i32);
__init[283] = (314 as i32);
__init[284] = (314 as i32);
__init[285] = (314 as i32);
__init[286] = (314 as i32);
__init[287] = (314 as i32);
__init[288] = (314 as i32);
__init[289] = (314 as i32);
__init[290] = (314 as i32);
__init[291] = (314 as i32);
__init[292] = (314 as i32);
__init[293] = (314 as i32);
__init[294] = (314 as i32);
__init[295] = (314 as i32);
__init[296] = (314 as i32);
__init[297] = (314 as i32);
__init[298] = (314 as i32);
__init[299] = (314 as i32);
__init[300] = (314 as i32);
__init[301] = (314 as i32);
__init[302] = (314 as i32);
__init[303] = (314 as i32);
__init[304] = (314 as i32);
__init[305] = (314 as i32);
__init[306] = (314 as i32);
__init[307] = (314 as i32);
__init[308] = (314 as i32);
__init[309] = (314 as i32);
__init[310] = (314 as i32);
__init[311] = (314 as i32);
__init[312] = (314 as i32);
__init[313] = (314 as i32);
__init[314] = (314 as i32);
__init[315] = (314 as i32);
__init[316] = (314 as i32);
__init[317] = (314 as i32);
__init[318] = (314 as i32);
__init[319] = (314 as i32);
__init[320] = (314 as i32);
__init[321] = (314 as i32);
__init[322] = (314 as i32);
__init[323] = (314 as i32);
__init[324] = (314 as i32);
__init[325] = (314 as i32);
__init[326] = (314 as i32);
__init[327] = (314 as i32);
__init[328] = (314 as i32);
__init[329] = (314 as i32);
__init[330] = (314 as i32);
__init[331] = (314 as i32);
__init[332] = (314 as i32);
__init[333] = (314 as i32);
__init[334] = (314 as i32);
__init[335] = (314 as i32);
__init[336] = (314 as i32);
__init[337] = (314 as i32);
__init[338] = (314 as i32);
__init[339] = (314 as i32);
__init[340] = (314 as i32);
__init[341] = (314 as i32);
__init[342] = (314 as i32);
__init[343] = (314 as i32);
__init[344] = (314 as i32);
__init[345] = (314 as i32);
__init[346] = (314 as i32);
__init[347] = (314 as i32);
__init[348] = (314 as i32);
__init[349] = (314 as i32);
__init[350] = (314 as i32);
__init[351] = (314 as i32);
__init[352] = (314 as i32);
__init[353] = (314 as i32);
__init[354] = (314 as i32);
__init[355] = (314 as i32);
__init[356] = (314 as i32);
__init[357] = (314 as i32);
__init[358] = (314 as i32);
__init[359] = (314 as i32);
__init[360] = (314 as i32);
__init[361] = (314 as i32);
__init[362] = (314 as i32);
__init[363] = (314 as i32);
__init[364] = (314 as i32);
__init[365] = (314 as i32);
__init[366] = (314 as i32);
__init[367] = (314 as i32);
__init[368] = (314 as i32);
__init[369] = (314 as i32);
__init[370] = (314 as i32);
__init[371] = (314 as i32);
__init[372] = (314 as i32);
__init[373] = (314 as i32);
__init[374] = (314 as i32);
__init[375] = (314 as i32);
__init[376] = (314 as i32);
__init[377] = (314 as i32);
__init[378] = (314 as i32);
__init[379] = (314 as i32);
__init[380] = (314 as i32);
__init[381] = (314 as i32);
__init[382] = (314 as i32);
__init[383] = (314 as i32);
__init[384] = (314 as i32);
__init[385] = (314 as i32);
__init[386] = (314 as i32);
__init[387] = (314 as i32);
__init[388] = (314 as i32);
__init[389] = (314 as i32);
__init[390] = (314 as i32);
__init[391] = (314 as i32);
__init[392] = (314 as i32);
__init[393] = (314 as i32);
__init[394] = (314 as i32);
__init[395] = (314 as i32);
__init[396] = (314 as i32);
__init[397] = (314 as i32);
__init[398] = (314 as i32);
__init[399] = (314 as i32);
__init[400] = (314 as i32);
__init[401] = (314 as i32);
__init[402] = (314 as i32);
__init[403] = (314 as i32);
__init[404] = (314 as i32);
__init[405] = (314 as i32);
__init[406] = (314 as i32);
__init[407] = (314 as i32);
__init[408] = (314 as i32);
__init[409] = (314 as i32);
__init[410] = (314 as i32);
__init[411] = (314 as i32);
__init[412] = (314 as i32);
__init[413] = (314 as i32);
__init[414] = (314 as i32);
__init[415] = (314 as i32);
__init[416] = (314 as i32);
__init[417] = (314 as i32);
__init[418] = (314 as i32);
__init[419] = (314 as i32);
__init[420] = (314 as i32);
__init[421] = (314 as i32);
__init[422] = (314 as i32);
__init[423] = (314 as i32);
__init[424] = (314 as i32);
__init[425] = (314 as i32);
__init[426] = (314 as i32);
__init[427] = (314 as i32);
__init[428] = (314 as i32);
__init[429] = (314 as i32);
__init[430] = (314 as i32);
__init[431] = (314 as i32);
__init[432] = (314 as i32);
__init[433] = (314 as i32);
__init[434] = (314 as i32);
__init[435] = (314 as i32);
__init[436] = (314 as i32);
__init[437] = (314 as i32);
__init[438] = (314 as i32);
__init[439] = (314 as i32);
__init[440] = (314 as i32);
__init[441] = (314 as i32);
__init[442] = (314 as i32);
__init[443] = (314 as i32);
__init[444] = (314 as i32);
__init[445] = (314 as i32);
__init[446] = (314 as i32);
__init[447] = (314 as i32);
__init[448] = (314 as i32);
__init[449] = (314 as i32);
__init[450] = (314 as i32);
__init[451] = (314 as i32);
__init[452] = (314 as i32);
__init[453] = (314 as i32);
__init[454] = (314 as i32);
__init[455] = (314 as i32);
__init[456] = (314 as i32);
__init[457] = (314 as i32);
__init[458] = (314 as i32);
__init[459] = (314 as i32);
__init[460] = (314 as i32);
__init[461] = (314 as i32);
__init[462] = (314 as i32);
__init[463] = (314 as i32);
__init[464] = (314 as i32);
__init[465] = (314 as i32);
__init[466] = (314 as i32);
__init[467] = (314 as i32);
__init[468] = (314 as i32);
__init[469] = (314 as i32);
__init[470] = (314 as i32);
__init[471] = (314 as i32);
__init[472] = (314 as i32);
__init[473] = (314 as i32);
__init[474] = (314 as i32);
__init[475] = (314 as i32);
__init[476] = (314 as i32);
__init[477] = (314 as i32);
__init[478] = (314 as i32);
__init[479] = (314 as i32);
__init[480] = (314 as i32);
__init[481] = (314 as i32);
__init[482] = (314 as i32);
__init[483] = (314 as i32);
__init[484] = (314 as i32);
__init[485] = (314 as i32);
__init[486] = (314 as i32);
__init[487] = (314 as i32);
__init[488] = (314 as i32);
__init[489] = (314 as i32);
__init[490] = (314 as i32);
__init[491] = (314 as i32);
__init[492] = (314 as i32);
__init[493] = (314 as i32);
__init[494] = (314 as i32);
__init[495] = (314 as i32);
__init[496] = (314 as i32);
__init[497] = (314 as i32);
__init[498] = (314 as i32);
__init[499] = (314 as i32);
__init[500] = (314 as i32);
__init[501] = (314 as i32);
__init[502] = (314 as i32);
__init[503] = (314 as i32);
__init[504] = (314 as i32);
__init[505] = (314 as i32);
__init[506] = (314 as i32);
__init[507] = (314 as i32);
__init[508] = (314 as i32);
__init[509] = (314 as i32);
__init[510] = (314 as i32);
__init[511] = (314 as i32);
__init[512] = (314 as i32);
__init[513] = (314 as i32);
__init[514] = (314 as i32);
__init[515] = (314 as i32);
__init[516] = (314 as i32);
__init[517] = (314 as i32);
__init[518] = (314 as i32);
__init[519] = (314 as i32);
__init[520] = (314 as i32);
__init[521] = (314 as i32);
__init[522] = (314 as i32);
__init[523] = (314 as i32);
__init[524] = (314 as i32);
__init[525] = (314 as i32);
__init[526] = (314 as i32);
__init[527] = (314 as i32);
__init[528] = (314 as i32);
__init[529] = (314 as i32);
__init[530] = (314 as i32);
__init[531] = (314 as i32);
__init[532] = (314 as i32);
__init[533] = (314 as i32);
__init[534] = (314 as i32);
__init[535] = (314 as i32);
__init[536] = (314 as i32);
__init[537] = (314 as i32);
__init[538] = (314 as i32);
__init[539] = (314 as i32);
__init[540] = (314 as i32);
__init[541] = (314 as i32);
__init[542] = (314 as i32);
__init[543] = (314 as i32);
__init[544] = (314 as i32);
__init[545] = (314 as i32);
__init[546] = (314 as i32);
__init[547] = (314 as i32);
__init[548] = (314 as i32);
__init[549] = (314 as i32);
__init[550] = (314 as i32);
__init[551] = (314 as i32);
__init[552] = (314 as i32);
__init[553] = (314 as i32);
__init[554] = (314 as i32);
__init[555] = (314 as i32);
__init[556] = (314 as i32);
__init[557] = (314 as i32);
__init[558] = (314 as i32);
__init[559] = (314 as i32);
__init[560] = (314 as i32);
__init[561] = (314 as i32);
__init[562] = (314 as i32);
__init[563] = (314 as i32);
__init[564] = (314 as i32);
__init[565] = (314 as i32);
__init[566] = (314 as i32);
__init[567] = (314 as i32);
__init[568] = (314 as i32);
__init[569] = (314 as i32);
__init[570] = (314 as i32);
__init[571] = (314 as i32);
__init[572] = (314 as i32);
__init[573] = (314 as i32);
__init[574] = (314 as i32);
__init[575] = (314 as i32);
__init[576] = (314 as i32);
__init[577] = (314 as i32);
__init[578] = (314 as i32);
__init[579] = (314 as i32);
__init[580] = (314 as i32);
__init[581] = (314 as i32);
__init[582] = (314 as i32);
__init[583] = (314 as i32);
__init[584] = (314 as i32);
__init[585] = (314 as i32);
__init[586] = (314 as i32);
__init[587] = (314 as i32);
__init[588] = (314 as i32);
__init[589] = (314 as i32);
__init[590] = (314 as i32);
__init[591] = (314 as i32);
__init[592] = (314 as i32);
__init[593] = (314 as i32);
__init[594] = (314 as i32);
__init[595] = (314 as i32);
__init[596] = (314 as i32);
__init[597] = (314 as i32);
__init[598] = (314 as i32);
__init[599] = (314 as i32);
__init[600] = (314 as i32);
__init[601] = (314 as i32);
__init[602] = (314 as i32);
__init[603] = (314 as i32);
__init[604] = (314 as i32);
__init[605] = (314 as i32);
__init[606] = (314 as i32);
__init[607] = (314 as i32);
__init[608] = (314 as i32);
__init[609] = (314 as i32);
__init[610] = (314 as i32);
__init[611] = (314 as i32);
__init[612] = (314 as i32);
__init[613] = (314 as i32);
__init[614] = (314 as i32);
__init[615] = (314 as i32);
__init[616] = (314 as i32);
__init[617] = (314 as i32);
__init[618] = (314 as i32);
__init[619] = (314 as i32);
__init[620] = (314 as i32);
__init[621] = (314 as i32);
__init[622] = (314 as i32);
__init[623] = (314 as i32);
__init[624] = (314 as i32);
__init[625] = (314 as i32);
__init[626] = (314 as i32);
__init[627] = (314 as i32);
__init[628] = (314 as i32);
__init[629] = (314 as i32);
__init[630] = (314 as i32);
__init[631] = (314 as i32);
__init[632] = (314 as i32);
__init[633] = (314 as i32);
__init[634] = (314 as i32);
__init[635] = (314 as i32);
__init[636] = (314 as i32);
__init[637] = (314 as i32);
__init[638] = (314 as i32);
__init[639] = (314 as i32);
__init[640] = (314 as i32);
__init[641] = (314 as i32);
__init[642] = (314 as i32);
__init[643] = (314 as i32);
__init[644] = (314 as i32);
__init[645] = (314 as i32);
__init[646] = (314 as i32);
__init[647] = (314 as i32);
__init } };
    pub static mut PS_Config_Lmt_FW_CC_N: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (0 as i32);
__init[2] = (0 as i32);
__init[3] = (0 as i32);
__init[4] = (0 as i32);
__init[5] = (0 as i32);
__init[6] = (0 as i32);
__init[7] = (0 as i32);
__init[8] = (0 as i32);
__init[9] = (0 as i32);
__init[10] = (0 as i32);
__init[11] = (0 as i32);
__init[12] = (0 as i32);
__init[13] = (0 as i32);
__init[14] = (0 as i32);
__init[15] = (0 as i32);
__init[16] = (0 as i32);
__init[17] = (0 as i32);
__init[18] = (0 as i32);
__init[19] = (0 as i32);
__init[20] = (0 as i32);
__init[21] = (0 as i32);
__init[22] = (0 as i32);
__init[23] = (0 as i32);
__init[24] = (0 as i32);
__init[25] = (0 as i32);
__init[26] = (0 as i32);
__init[27] = (0 as i32);
__init[28] = (0 as i32);
__init[29] = (0 as i32);
__init[30] = (0 as i32);
__init[31] = (0 as i32);
__init[32] = (0 as i32);
__init[33] = (0 as i32);
__init[34] = (0 as i32);
__init[35] = (0 as i32);
__init[36] = (0 as i32);
__init[37] = (0 as i32);
__init[38] = (0 as i32);
__init[39] = (0 as i32);
__init[40] = (0 as i32);
__init[41] = (0 as i32);
__init[42] = (0 as i32);
__init[43] = (0 as i32);
__init[44] = (0 as i32);
__init[45] = (0 as i32);
__init[46] = (0 as i32);
__init[47] = (0 as i32);
__init[48] = (0 as i32);
__init[49] = (0 as i32);
__init[50] = (0 as i32);
__init[51] = (0 as i32);
__init[52] = (0 as i32);
__init[53] = (0 as i32);
__init[54] = (0 as i32);
__init[55] = (0 as i32);
__init[56] = (0 as i32);
__init[57] = (0 as i32);
__init[58] = (0 as i32);
__init[59] = (0 as i32);
__init[60] = (0 as i32);
__init[61] = (0 as i32);
__init[62] = (0 as i32);
__init[63] = (0 as i32);
__init[64] = (0 as i32);
__init[65] = (0 as i32);
__init[66] = (0 as i32);
__init[67] = (0 as i32);
__init[68] = (0 as i32);
__init[69] = (0 as i32);
__init[70] = (0 as i32);
__init[71] = (0 as i32);
__init[72] = (0 as i32);
__init[73] = (0 as i32);
__init[74] = (0 as i32);
__init[75] = (0 as i32);
__init[76] = (0 as i32);
__init[77] = (0 as i32);
__init[78] = (0 as i32);
__init[79] = (0 as i32);
__init[80] = (0 as i32);
__init[81] = (0 as i32);
__init[82] = (0 as i32);
__init[83] = (0 as i32);
__init[84] = (0 as i32);
__init[85] = (0 as i32);
__init[86] = (0 as i32);
__init[87] = (0 as i32);
__init[88] = (0 as i32);
__init[89] = (0 as i32);
__init[90] = (0 as i32);
__init[91] = (0 as i32);
__init[92] = (0 as i32);
__init[93] = (0 as i32);
__init[94] = (0 as i32);
__init[95] = (0 as i32);
__init[96] = (0 as i32);
__init[97] = (0 as i32);
__init[98] = (0 as i32);
__init[99] = (0 as i32);
__init[100] = (0 as i32);
__init[101] = (0 as i32);
__init[102] = (0 as i32);
__init[103] = (0 as i32);
__init[104] = (0 as i32);
__init[105] = (0 as i32);
__init[106] = (0 as i32);
__init[107] = (0 as i32);
__init[108] = (0 as i32);
__init[109] = (0 as i32);
__init[110] = (0 as i32);
__init[111] = (0 as i32);
__init[112] = (0 as i32);
__init[113] = (0 as i32);
__init[114] = (0 as i32);
__init[115] = (0 as i32);
__init[116] = (0 as i32);
__init[117] = (0 as i32);
__init[118] = (0 as i32);
__init[119] = (0 as i32);
__init[120] = (0 as i32);
__init[121] = (0 as i32);
__init[122] = (0 as i32);
__init[123] = (0 as i32);
__init[124] = (0 as i32);
__init[125] = (0 as i32);
__init[126] = (0 as i32);
__init[127] = (0 as i32);
__init[128] = (0 as i32);
__init[129] = (0 as i32);
__init[130] = (0 as i32);
__init[131] = (0 as i32);
__init[132] = (0 as i32);
__init[133] = (0 as i32);
__init[134] = (0 as i32);
__init[135] = (0 as i32);
__init[136] = (0 as i32);
__init[137] = (0 as i32);
__init[138] = (0 as i32);
__init[139] = (0 as i32);
__init[140] = (0 as i32);
__init[141] = (0 as i32);
__init[142] = (0 as i32);
__init[143] = (0 as i32);
__init[144] = (0 as i32);
__init[145] = (0 as i32);
__init[146] = (0 as i32);
__init[147] = (0 as i32);
__init[148] = (0 as i32);
__init[149] = (0 as i32);
__init[150] = (0 as i32);
__init[151] = (0 as i32);
__init[152] = (0 as i32);
__init[153] = (0 as i32);
__init[154] = (0 as i32);
__init[155] = (0 as i32);
__init[156] = (0 as i32);
__init[157] = (0 as i32);
__init[158] = (0 as i32);
__init[159] = (0 as i32);
__init[160] = (0 as i32);
__init[161] = (0 as i32);
__init[162] = (0 as i32);
__init[163] = (0 as i32);
__init[164] = (0 as i32);
__init[165] = (0 as i32);
__init[166] = (0 as i32);
__init[167] = (0 as i32);
__init[168] = (0 as i32);
__init[169] = (0 as i32);
__init[170] = (0 as i32);
__init[171] = (0 as i32);
__init[172] = (0 as i32);
__init[173] = (0 as i32);
__init[174] = (0 as i32);
__init[175] = (0 as i32);
__init[176] = (0 as i32);
__init[177] = (0 as i32);
__init[178] = (0 as i32);
__init[179] = (0 as i32);
__init[180] = (0 as i32);
__init[181] = (0 as i32);
__init[182] = (0 as i32);
__init[183] = (0 as i32);
__init[184] = (0 as i32);
__init[185] = (0 as i32);
__init[186] = (0 as i32);
__init[187] = (0 as i32);
__init[188] = (0 as i32);
__init[189] = (0 as i32);
__init[190] = (0 as i32);
__init[191] = (0 as i32);
__init[192] = (0 as i32);
__init[193] = (0 as i32);
__init[194] = (0 as i32);
__init[195] = (0 as i32);
__init[196] = (0 as i32);
__init[197] = (0 as i32);
__init[198] = (0 as i32);
__init[199] = (0 as i32);
__init[200] = (0 as i32);
__init[201] = (0 as i32);
__init[202] = (0 as i32);
__init[203] = (0 as i32);
__init[204] = (0 as i32);
__init[205] = (0 as i32);
__init[206] = (0 as i32);
__init[207] = (0 as i32);
__init[208] = (0 as i32);
__init[209] = (0 as i32);
__init[210] = (0 as i32);
__init[211] = (0 as i32);
__init[212] = (0 as i32);
__init[213] = (0 as i32);
__init[214] = (0 as i32);
__init[215] = (0 as i32);
__init[216] = (0 as i32);
__init[217] = (0 as i32);
__init[218] = (0 as i32);
__init[219] = (0 as i32);
__init[220] = (0 as i32);
__init[221] = (0 as i32);
__init[222] = (0 as i32);
__init[223] = (0 as i32);
__init[224] = (0 as i32);
__init[225] = (0 as i32);
__init[226] = (0 as i32);
__init[227] = (0 as i32);
__init[228] = (0 as i32);
__init[229] = (0 as i32);
__init[230] = (0 as i32);
__init[231] = (0 as i32);
__init[232] = (0 as i32);
__init[233] = (0 as i32);
__init[234] = (0 as i32);
__init[235] = (0 as i32);
__init[236] = (0 as i32);
__init[237] = (0 as i32);
__init[238] = (0 as i32);
__init[239] = (0 as i32);
__init[240] = (0 as i32);
__init[241] = (0 as i32);
__init[242] = (0 as i32);
__init[243] = (0 as i32);
__init[244] = (0 as i32);
__init[245] = (0 as i32);
__init[246] = (0 as i32);
__init[247] = (0 as i32);
__init[248] = (0 as i32);
__init[249] = (0 as i32);
__init[250] = (0 as i32);
__init[251] = (0 as i32);
__init[252] = (0 as i32);
__init[253] = (0 as i32);
__init[254] = (0 as i32);
__init[255] = (0 as i32);
__init[256] = (0 as i32);
__init[257] = (0 as i32);
__init[258] = (0 as i32);
__init[259] = (0 as i32);
__init[260] = (0 as i32);
__init[261] = (0 as i32);
__init[262] = (0 as i32);
__init[263] = (0 as i32);
__init[264] = (0 as i32);
__init[265] = (0 as i32);
__init[266] = (0 as i32);
__init[267] = (0 as i32);
__init[268] = (0 as i32);
__init[269] = (0 as i32);
__init[270] = (0 as i32);
__init[271] = (0 as i32);
__init[272] = (0 as i32);
__init[273] = (0 as i32);
__init[274] = (0 as i32);
__init[275] = (0 as i32);
__init[276] = (0 as i32);
__init[277] = (0 as i32);
__init[278] = (0 as i32);
__init[279] = (0 as i32);
__init[280] = (0 as i32);
__init[281] = (0 as i32);
__init[282] = (0 as i32);
__init[283] = (0 as i32);
__init[284] = (0 as i32);
__init[285] = (0 as i32);
__init[286] = (0 as i32);
__init[287] = (0 as i32);
__init[288] = (0 as i32);
__init[289] = (0 as i32);
__init[290] = (0 as i32);
__init[291] = (0 as i32);
__init[292] = (0 as i32);
__init[293] = (0 as i32);
__init[294] = (0 as i32);
__init[295] = (0 as i32);
__init[296] = (0 as i32);
__init[297] = (0 as i32);
__init[298] = (0 as i32);
__init[299] = (0 as i32);
__init[300] = (0 as i32);
__init[301] = (0 as i32);
__init[302] = (0 as i32);
__init[303] = (0 as i32);
__init[304] = (0 as i32);
__init[305] = (0 as i32);
__init[306] = (0 as i32);
__init[307] = (0 as i32);
__init[308] = (0 as i32);
__init[309] = (0 as i32);
__init[310] = (0 as i32);
__init[311] = (0 as i32);
__init[312] = (0 as i32);
__init[313] = (0 as i32);
__init[314] = (0 as i32);
__init[315] = (0 as i32);
__init[316] = (0 as i32);
__init[317] = (0 as i32);
__init[318] = (0 as i32);
__init[319] = (0 as i32);
__init[320] = (0 as i32);
__init[321] = (0 as i32);
__init[322] = (0 as i32);
__init[323] = (0 as i32);
__init[324] = (0 as i32);
__init[325] = (0 as i32);
__init[326] = (0 as i32);
__init[327] = (0 as i32);
__init[328] = (0 as i32);
__init[329] = (0 as i32);
__init[330] = (0 as i32);
__init[331] = (0 as i32);
__init[332] = (0 as i32);
__init[333] = (0 as i32);
__init[334] = (0 as i32);
__init[335] = (0 as i32);
__init[336] = (0 as i32);
__init[337] = (0 as i32);
__init[338] = (0 as i32);
__init[339] = (0 as i32);
__init[340] = (0 as i32);
__init[341] = (0 as i32);
__init[342] = (0 as i32);
__init[343] = (0 as i32);
__init[344] = (0 as i32);
__init[345] = (0 as i32);
__init[346] = (0 as i32);
__init[347] = (0 as i32);
__init[348] = (0 as i32);
__init[349] = (0 as i32);
__init[350] = (0 as i32);
__init[351] = (0 as i32);
__init[352] = (0 as i32);
__init[353] = (0 as i32);
__init[354] = (0 as i32);
__init[355] = (0 as i32);
__init[356] = (0 as i32);
__init[357] = (0 as i32);
__init[358] = (0 as i32);
__init[359] = (0 as i32);
__init[360] = (0 as i32);
__init[361] = (0 as i32);
__init[362] = (0 as i32);
__init[363] = (0 as i32);
__init[364] = (0 as i32);
__init[365] = (0 as i32);
__init[366] = (0 as i32);
__init[367] = (0 as i32);
__init[368] = (0 as i32);
__init[369] = (0 as i32);
__init[370] = (0 as i32);
__init[371] = (0 as i32);
__init[372] = (0 as i32);
__init[373] = (0 as i32);
__init[374] = (0 as i32);
__init[375] = (0 as i32);
__init[376] = (0 as i32);
__init[377] = (0 as i32);
__init[378] = (0 as i32);
__init[379] = (0 as i32);
__init[380] = (0 as i32);
__init[381] = (0 as i32);
__init[382] = (0 as i32);
__init[383] = (0 as i32);
__init[384] = (0 as i32);
__init[385] = (0 as i32);
__init[386] = (0 as i32);
__init[387] = (0 as i32);
__init[388] = (0 as i32);
__init[389] = (0 as i32);
__init[390] = (0 as i32);
__init[391] = (0 as i32);
__init[392] = (0 as i32);
__init[393] = (0 as i32);
__init[394] = (0 as i32);
__init[395] = (0 as i32);
__init[396] = (0 as i32);
__init[397] = (0 as i32);
__init[398] = (0 as i32);
__init[399] = (0 as i32);
__init[400] = (0 as i32);
__init[401] = (0 as i32);
__init[402] = (0 as i32);
__init[403] = (0 as i32);
__init[404] = (0 as i32);
__init[405] = (0 as i32);
__init[406] = (0 as i32);
__init[407] = (0 as i32);
__init[408] = (0 as i32);
__init[409] = (0 as i32);
__init[410] = (0 as i32);
__init[411] = (0 as i32);
__init[412] = (0 as i32);
__init[413] = (0 as i32);
__init[414] = (0 as i32);
__init[415] = (0 as i32);
__init[416] = (0 as i32);
__init[417] = (0 as i32);
__init[418] = (0 as i32);
__init[419] = (0 as i32);
__init[420] = (0 as i32);
__init[421] = (0 as i32);
__init[422] = (0 as i32);
__init[423] = (0 as i32);
__init[424] = (0 as i32);
__init[425] = (0 as i32);
__init[426] = (0 as i32);
__init[427] = (0 as i32);
__init[428] = (0 as i32);
__init[429] = (0 as i32);
__init[430] = (0 as i32);
__init[431] = (0 as i32);
__init[432] = (0 as i32);
__init[433] = (0 as i32);
__init[434] = (0 as i32);
__init[435] = (0 as i32);
__init[436] = (0 as i32);
__init[437] = (0 as i32);
__init[438] = (0 as i32);
__init[439] = (0 as i32);
__init[440] = (0 as i32);
__init[441] = (0 as i32);
__init[442] = (0 as i32);
__init[443] = (0 as i32);
__init[444] = (0 as i32);
__init[445] = (0 as i32);
__init[446] = (0 as i32);
__init[447] = (0 as i32);
__init[448] = (0 as i32);
__init[449] = (0 as i32);
__init[450] = (0 as i32);
__init[451] = (0 as i32);
__init[452] = (0 as i32);
__init[453] = (0 as i32);
__init[454] = (0 as i32);
__init[455] = (0 as i32);
__init[456] = (0 as i32);
__init[457] = (0 as i32);
__init[458] = (0 as i32);
__init[459] = (0 as i32);
__init[460] = (0 as i32);
__init[461] = (0 as i32);
__init[462] = (0 as i32);
__init[463] = (0 as i32);
__init[464] = (0 as i32);
__init[465] = (0 as i32);
__init[466] = (0 as i32);
__init[467] = (0 as i32);
__init[468] = (0 as i32);
__init[469] = (0 as i32);
__init[470] = (0 as i32);
__init[471] = (0 as i32);
__init[472] = (0 as i32);
__init[473] = (0 as i32);
__init[474] = (0 as i32);
__init[475] = (0 as i32);
__init[476] = (0 as i32);
__init[477] = (0 as i32);
__init[478] = (0 as i32);
__init[479] = (0 as i32);
__init[480] = (0 as i32);
__init[481] = (0 as i32);
__init[482] = (0 as i32);
__init[483] = (0 as i32);
__init[484] = (0 as i32);
__init[485] = (0 as i32);
__init[486] = (0 as i32);
__init[487] = (0 as i32);
__init[488] = (0 as i32);
__init[489] = (0 as i32);
__init[490] = (0 as i32);
__init[491] = (0 as i32);
__init[492] = (0 as i32);
__init[493] = (0 as i32);
__init[494] = (0 as i32);
__init[495] = (0 as i32);
__init[496] = (0 as i32);
__init[497] = (0 as i32);
__init[498] = (0 as i32);
__init[499] = (0 as i32);
__init[500] = (0 as i32);
__init[501] = (0 as i32);
__init[502] = (0 as i32);
__init[503] = (0 as i32);
__init[504] = (0 as i32);
__init[505] = (0 as i32);
__init[506] = (0 as i32);
__init[507] = (0 as i32);
__init[508] = (0 as i32);
__init[509] = (0 as i32);
__init[510] = (0 as i32);
__init[511] = (0 as i32);
__init[512] = (0 as i32);
__init[513] = (0 as i32);
__init[514] = (0 as i32);
__init[515] = (0 as i32);
__init[516] = (0 as i32);
__init[517] = (0 as i32);
__init[518] = (0 as i32);
__init[519] = (0 as i32);
__init[520] = (0 as i32);
__init[521] = (0 as i32);
__init[522] = (0 as i32);
__init[523] = (0 as i32);
__init[524] = (0 as i32);
__init[525] = (0 as i32);
__init[526] = (0 as i32);
__init[527] = (0 as i32);
__init[528] = (0 as i32);
__init[529] = (0 as i32);
__init[530] = (0 as i32);
__init[531] = (0 as i32);
__init[532] = (0 as i32);
__init[533] = (0 as i32);
__init[534] = (0 as i32);
__init[535] = (0 as i32);
__init[536] = (0 as i32);
__init[537] = (0 as i32);
__init[538] = (0 as i32);
__init[539] = (0 as i32);
__init[540] = (0 as i32);
__init[541] = (0 as i32);
__init[542] = (0 as i32);
__init[543] = (0 as i32);
__init[544] = (0 as i32);
__init[545] = (0 as i32);
__init[546] = (0 as i32);
__init[547] = (0 as i32);
__init[548] = (0 as i32);
__init[549] = (0 as i32);
__init[550] = (0 as i32);
__init[551] = (0 as i32);
__init[552] = (0 as i32);
__init[553] = (0 as i32);
__init[554] = (0 as i32);
__init[555] = (0 as i32);
__init[556] = (0 as i32);
__init[557] = (0 as i32);
__init[558] = (0 as i32);
__init[559] = (0 as i32);
__init[560] = (0 as i32);
__init[561] = (0 as i32);
__init[562] = (0 as i32);
__init[563] = (0 as i32);
__init[564] = (0 as i32);
__init[565] = (0 as i32);
__init[566] = (0 as i32);
__init[567] = (0 as i32);
__init[568] = (0 as i32);
__init[569] = (0 as i32);
__init[570] = (0 as i32);
__init[571] = (0 as i32);
__init[572] = (0 as i32);
__init[573] = (0 as i32);
__init[574] = (0 as i32);
__init[575] = (0 as i32);
__init[576] = (0 as i32);
__init[577] = (0 as i32);
__init[578] = (0 as i32);
__init[579] = (0 as i32);
__init[580] = (0 as i32);
__init[581] = (0 as i32);
__init[582] = (0 as i32);
__init[583] = (0 as i32);
__init[584] = (0 as i32);
__init[585] = (0 as i32);
__init[586] = (0 as i32);
__init[587] = (0 as i32);
__init[588] = (0 as i32);
__init[589] = (0 as i32);
__init[590] = (0 as i32);
__init[591] = (0 as i32);
__init[592] = (0 as i32);
__init[593] = (0 as i32);
__init[594] = (0 as i32);
__init[595] = (0 as i32);
__init[596] = (0 as i32);
__init[597] = (0 as i32);
__init[598] = (0 as i32);
__init[599] = (0 as i32);
__init[600] = (0 as i32);
__init[601] = (0 as i32);
__init[602] = (0 as i32);
__init[603] = (0 as i32);
__init[604] = (0 as i32);
__init[605] = (0 as i32);
__init[606] = (0 as i32);
__init[607] = (0 as i32);
__init[608] = (0 as i32);
__init[609] = (0 as i32);
__init[610] = (0 as i32);
__init[611] = (0 as i32);
__init[612] = (0 as i32);
__init[613] = (0 as i32);
__init[614] = (0 as i32);
__init[615] = (0 as i32);
__init[616] = (0 as i32);
__init[617] = (0 as i32);
__init[618] = (0 as i32);
__init[619] = (0 as i32);
__init[620] = (0 as i32);
__init[621] = (0 as i32);
__init[622] = (0 as i32);
__init[623] = (0 as i32);
__init[624] = (0 as i32);
__init[625] = (0 as i32);
__init[626] = (0 as i32);
__init[627] = (0 as i32);
__init[628] = (0 as i32);
__init[629] = (0 as i32);
__init[630] = (0 as i32);
__init[631] = (0 as i32);
__init[632] = (0 as i32);
__init[633] = (0 as i32);
__init[634] = (0 as i32);
__init[635] = (0 as i32);
__init[636] = (0 as i32);
__init[637] = (0 as i32);
__init[638] = (0 as i32);
__init[639] = (0 as i32);
__init[640] = (0 as i32);
__init[641] = (0 as i32);
__init[642] = (0 as i32);
__init[643] = (0 as i32);
__init[644] = (0 as i32);
__init[645] = (0 as i32);
__init[646] = (0 as i32);
__init[647] = (0 as i32);
__init } };
    pub static mut PS_Config_Lmt_FW_Diff_P: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = (75 as i32);
__init[1] = (75 as i32);
__init[2] = (75 as i32);
__init[3] = (75 as i32);
__init[4] = (75 as i32);
__init[5] = (75 as i32);
__init[6] = (75 as i32);
__init[7] = (75 as i32);
__init[8] = (75 as i32);
__init[9] = (75 as i32);
__init[10] = (75 as i32);
__init[11] = (75 as i32);
__init[12] = (75 as i32);
__init[13] = (75 as i32);
__init[14] = (75 as i32);
__init[15] = (75 as i32);
__init[16] = (75 as i32);
__init[17] = (75 as i32);
__init[18] = (75 as i32);
__init[19] = (75 as i32);
__init[20] = (75 as i32);
__init[21] = (75 as i32);
__init[22] = (75 as i32);
__init[23] = (75 as i32);
__init[24] = (75 as i32);
__init[25] = (75 as i32);
__init[26] = (75 as i32);
__init[27] = (75 as i32);
__init[28] = (75 as i32);
__init[29] = (75 as i32);
__init[30] = (75 as i32);
__init[31] = (75 as i32);
__init[32] = (75 as i32);
__init[33] = (75 as i32);
__init[34] = (75 as i32);
__init[35] = (75 as i32);
__init[36] = (75 as i32);
__init[37] = (75 as i32);
__init[38] = (75 as i32);
__init[39] = (75 as i32);
__init[40] = (75 as i32);
__init[41] = (75 as i32);
__init[42] = (75 as i32);
__init[43] = (75 as i32);
__init[44] = (75 as i32);
__init[45] = (75 as i32);
__init[46] = (75 as i32);
__init[47] = (75 as i32);
__init[48] = (75 as i32);
__init[49] = (75 as i32);
__init[50] = (75 as i32);
__init[51] = (75 as i32);
__init[52] = (75 as i32);
__init[53] = (75 as i32);
__init[54] = (75 as i32);
__init[55] = (75 as i32);
__init[56] = (75 as i32);
__init[57] = (75 as i32);
__init[58] = (75 as i32);
__init[59] = (75 as i32);
__init[60] = (75 as i32);
__init[61] = (75 as i32);
__init[62] = (75 as i32);
__init[63] = (75 as i32);
__init[64] = (75 as i32);
__init[65] = (75 as i32);
__init[66] = (75 as i32);
__init[67] = (75 as i32);
__init[68] = (75 as i32);
__init[69] = (75 as i32);
__init[70] = (75 as i32);
__init[71] = (75 as i32);
__init[72] = (75 as i32);
__init[73] = (75 as i32);
__init[74] = (75 as i32);
__init[75] = (75 as i32);
__init[76] = (75 as i32);
__init[77] = (75 as i32);
__init[78] = (75 as i32);
__init[79] = (75 as i32);
__init[80] = (75 as i32);
__init[81] = (75 as i32);
__init[82] = (75 as i32);
__init[83] = (75 as i32);
__init[84] = (75 as i32);
__init[85] = (75 as i32);
__init[86] = (75 as i32);
__init[87] = (75 as i32);
__init[88] = (75 as i32);
__init[89] = (75 as i32);
__init[90] = (75 as i32);
__init[91] = (75 as i32);
__init[92] = (75 as i32);
__init[93] = (75 as i32);
__init[94] = (75 as i32);
__init[95] = (75 as i32);
__init[96] = (75 as i32);
__init[97] = (75 as i32);
__init[98] = (75 as i32);
__init[99] = (75 as i32);
__init[100] = (75 as i32);
__init[101] = (75 as i32);
__init[102] = (75 as i32);
__init[103] = (75 as i32);
__init[104] = (75 as i32);
__init[105] = (75 as i32);
__init[106] = (75 as i32);
__init[107] = (75 as i32);
__init[108] = (75 as i32);
__init[109] = (75 as i32);
__init[110] = (75 as i32);
__init[111] = (75 as i32);
__init[112] = (75 as i32);
__init[113] = (75 as i32);
__init[114] = (75 as i32);
__init[115] = (75 as i32);
__init[116] = (75 as i32);
__init[117] = (75 as i32);
__init[118] = (75 as i32);
__init[119] = (75 as i32);
__init[120] = (75 as i32);
__init[121] = (75 as i32);
__init[122] = (75 as i32);
__init[123] = (75 as i32);
__init[124] = (75 as i32);
__init[125] = (75 as i32);
__init[126] = (75 as i32);
__init[127] = (75 as i32);
__init[128] = (75 as i32);
__init[129] = (75 as i32);
__init[130] = (75 as i32);
__init[131] = (75 as i32);
__init[132] = (75 as i32);
__init[133] = (75 as i32);
__init[134] = (75 as i32);
__init[135] = (75 as i32);
__init[136] = (75 as i32);
__init[137] = (75 as i32);
__init[138] = (75 as i32);
__init[139] = (75 as i32);
__init[140] = (75 as i32);
__init[141] = (75 as i32);
__init[142] = (75 as i32);
__init[143] = (75 as i32);
__init[144] = (75 as i32);
__init[145] = (75 as i32);
__init[146] = (75 as i32);
__init[147] = (75 as i32);
__init[148] = (75 as i32);
__init[149] = (75 as i32);
__init[150] = (75 as i32);
__init[151] = (75 as i32);
__init[152] = (75 as i32);
__init[153] = (75 as i32);
__init[154] = (75 as i32);
__init[155] = (75 as i32);
__init[156] = (75 as i32);
__init[157] = (75 as i32);
__init[158] = (75 as i32);
__init[159] = (75 as i32);
__init[160] = (75 as i32);
__init[161] = (75 as i32);
__init[162] = (75 as i32);
__init[163] = (75 as i32);
__init[164] = (75 as i32);
__init[165] = (75 as i32);
__init[166] = (75 as i32);
__init[167] = (75 as i32);
__init[168] = (75 as i32);
__init[169] = (75 as i32);
__init[170] = (75 as i32);
__init[171] = (75 as i32);
__init[172] = (75 as i32);
__init[173] = (75 as i32);
__init[174] = (75 as i32);
__init[175] = (75 as i32);
__init[176] = (75 as i32);
__init[177] = (75 as i32);
__init[178] = (75 as i32);
__init[179] = (75 as i32);
__init[180] = (75 as i32);
__init[181] = (75 as i32);
__init[182] = (75 as i32);
__init[183] = (75 as i32);
__init[184] = (75 as i32);
__init[185] = (75 as i32);
__init[186] = (75 as i32);
__init[187] = (75 as i32);
__init[188] = (75 as i32);
__init[189] = (75 as i32);
__init[190] = (75 as i32);
__init[191] = (75 as i32);
__init[192] = (75 as i32);
__init[193] = (75 as i32);
__init[194] = (75 as i32);
__init[195] = (75 as i32);
__init[196] = (75 as i32);
__init[197] = (75 as i32);
__init[198] = (75 as i32);
__init[199] = (75 as i32);
__init[200] = (75 as i32);
__init[201] = (75 as i32);
__init[202] = (75 as i32);
__init[203] = (75 as i32);
__init[204] = (75 as i32);
__init[205] = (75 as i32);
__init[206] = (75 as i32);
__init[207] = (75 as i32);
__init[208] = (75 as i32);
__init[209] = (75 as i32);
__init[210] = (75 as i32);
__init[211] = (75 as i32);
__init[212] = (75 as i32);
__init[213] = (75 as i32);
__init[214] = (75 as i32);
__init[215] = (75 as i32);
__init[216] = (75 as i32);
__init[217] = (75 as i32);
__init[218] = (75 as i32);
__init[219] = (75 as i32);
__init[220] = (75 as i32);
__init[221] = (75 as i32);
__init[222] = (75 as i32);
__init[223] = (75 as i32);
__init[224] = (75 as i32);
__init[225] = (75 as i32);
__init[226] = (75 as i32);
__init[227] = (75 as i32);
__init[228] = (75 as i32);
__init[229] = (75 as i32);
__init[230] = (75 as i32);
__init[231] = (75 as i32);
__init[232] = (75 as i32);
__init[233] = (75 as i32);
__init[234] = (75 as i32);
__init[235] = (75 as i32);
__init[236] = (75 as i32);
__init[237] = (75 as i32);
__init[238] = (75 as i32);
__init[239] = (75 as i32);
__init[240] = (75 as i32);
__init[241] = (75 as i32);
__init[242] = (75 as i32);
__init[243] = (75 as i32);
__init[244] = (75 as i32);
__init[245] = (75 as i32);
__init[246] = (75 as i32);
__init[247] = (75 as i32);
__init[248] = (75 as i32);
__init[249] = (75 as i32);
__init[250] = (75 as i32);
__init[251] = (75 as i32);
__init[252] = (75 as i32);
__init[253] = (75 as i32);
__init[254] = (75 as i32);
__init[255] = (75 as i32);
__init[256] = (75 as i32);
__init[257] = (75 as i32);
__init[258] = (75 as i32);
__init[259] = (75 as i32);
__init[260] = (75 as i32);
__init[261] = (75 as i32);
__init[262] = (75 as i32);
__init[263] = (75 as i32);
__init[264] = (75 as i32);
__init[265] = (75 as i32);
__init[266] = (75 as i32);
__init[267] = (75 as i32);
__init[268] = (75 as i32);
__init[269] = (75 as i32);
__init[270] = (75 as i32);
__init[271] = (75 as i32);
__init[272] = (75 as i32);
__init[273] = (75 as i32);
__init[274] = (75 as i32);
__init[275] = (75 as i32);
__init[276] = (75 as i32);
__init[277] = (75 as i32);
__init[278] = (75 as i32);
__init[279] = (75 as i32);
__init[280] = (75 as i32);
__init[281] = (75 as i32);
__init[282] = (75 as i32);
__init[283] = (75 as i32);
__init[284] = (75 as i32);
__init[285] = (75 as i32);
__init[286] = (75 as i32);
__init[287] = (75 as i32);
__init[288] = (75 as i32);
__init[289] = (75 as i32);
__init[290] = (75 as i32);
__init[291] = (75 as i32);
__init[292] = (75 as i32);
__init[293] = (75 as i32);
__init[294] = (75 as i32);
__init[295] = (75 as i32);
__init[296] = (75 as i32);
__init[297] = (75 as i32);
__init[298] = (75 as i32);
__init[299] = (75 as i32);
__init[300] = (75 as i32);
__init[301] = (75 as i32);
__init[302] = (75 as i32);
__init[303] = (75 as i32);
__init[304] = (75 as i32);
__init[305] = (75 as i32);
__init[306] = (75 as i32);
__init[307] = (75 as i32);
__init[308] = (75 as i32);
__init[309] = (75 as i32);
__init[310] = (75 as i32);
__init[311] = (75 as i32);
__init[312] = (75 as i32);
__init[313] = (75 as i32);
__init[314] = (75 as i32);
__init[315] = (75 as i32);
__init[316] = (75 as i32);
__init[317] = (75 as i32);
__init[318] = (75 as i32);
__init[319] = (75 as i32);
__init[320] = (75 as i32);
__init[321] = (75 as i32);
__init[322] = (75 as i32);
__init[323] = (75 as i32);
__init[324] = (75 as i32);
__init[325] = (75 as i32);
__init[326] = (75 as i32);
__init[327] = (75 as i32);
__init[328] = (75 as i32);
__init[329] = (75 as i32);
__init[330] = (75 as i32);
__init[331] = (75 as i32);
__init[332] = (75 as i32);
__init[333] = (75 as i32);
__init[334] = (75 as i32);
__init[335] = (75 as i32);
__init[336] = (75 as i32);
__init[337] = (75 as i32);
__init[338] = (75 as i32);
__init[339] = (75 as i32);
__init[340] = (75 as i32);
__init[341] = (75 as i32);
__init[342] = (75 as i32);
__init[343] = (75 as i32);
__init[344] = (75 as i32);
__init[345] = (75 as i32);
__init[346] = (75 as i32);
__init[347] = (75 as i32);
__init[348] = (75 as i32);
__init[349] = (75 as i32);
__init[350] = (75 as i32);
__init[351] = (75 as i32);
__init[352] = (75 as i32);
__init[353] = (75 as i32);
__init[354] = (75 as i32);
__init[355] = (75 as i32);
__init[356] = (75 as i32);
__init[357] = (75 as i32);
__init[358] = (75 as i32);
__init[359] = (75 as i32);
__init[360] = (75 as i32);
__init[361] = (75 as i32);
__init[362] = (75 as i32);
__init[363] = (75 as i32);
__init[364] = (75 as i32);
__init[365] = (75 as i32);
__init[366] = (75 as i32);
__init[367] = (75 as i32);
__init[368] = (75 as i32);
__init[369] = (75 as i32);
__init[370] = (75 as i32);
__init[371] = (75 as i32);
__init[372] = (75 as i32);
__init[373] = (75 as i32);
__init[374] = (75 as i32);
__init[375] = (75 as i32);
__init[376] = (75 as i32);
__init[377] = (75 as i32);
__init[378] = (75 as i32);
__init[379] = (75 as i32);
__init[380] = (75 as i32);
__init[381] = (75 as i32);
__init[382] = (75 as i32);
__init[383] = (75 as i32);
__init[384] = (75 as i32);
__init[385] = (75 as i32);
__init[386] = (75 as i32);
__init[387] = (75 as i32);
__init[388] = (75 as i32);
__init[389] = (75 as i32);
__init[390] = (75 as i32);
__init[391] = (75 as i32);
__init[392] = (75 as i32);
__init[393] = (75 as i32);
__init[394] = (75 as i32);
__init[395] = (75 as i32);
__init[396] = (75 as i32);
__init[397] = (75 as i32);
__init[398] = (75 as i32);
__init[399] = (75 as i32);
__init[400] = (75 as i32);
__init[401] = (75 as i32);
__init[402] = (75 as i32);
__init[403] = (75 as i32);
__init[404] = (75 as i32);
__init[405] = (75 as i32);
__init[406] = (75 as i32);
__init[407] = (75 as i32);
__init[408] = (75 as i32);
__init[409] = (75 as i32);
__init[410] = (75 as i32);
__init[411] = (75 as i32);
__init[412] = (75 as i32);
__init[413] = (75 as i32);
__init[414] = (75 as i32);
__init[415] = (75 as i32);
__init[416] = (75 as i32);
__init[417] = (75 as i32);
__init[418] = (75 as i32);
__init[419] = (75 as i32);
__init[420] = (75 as i32);
__init[421] = (75 as i32);
__init[422] = (75 as i32);
__init[423] = (75 as i32);
__init[424] = (75 as i32);
__init[425] = (75 as i32);
__init[426] = (75 as i32);
__init[427] = (75 as i32);
__init[428] = (75 as i32);
__init[429] = (75 as i32);
__init[430] = (75 as i32);
__init[431] = (75 as i32);
__init[432] = (75 as i32);
__init[433] = (75 as i32);
__init[434] = (75 as i32);
__init[435] = (75 as i32);
__init[436] = (75 as i32);
__init[437] = (75 as i32);
__init[438] = (75 as i32);
__init[439] = (75 as i32);
__init[440] = (75 as i32);
__init[441] = (75 as i32);
__init[442] = (75 as i32);
__init[443] = (75 as i32);
__init[444] = (75 as i32);
__init[445] = (75 as i32);
__init[446] = (75 as i32);
__init[447] = (75 as i32);
__init[448] = (75 as i32);
__init[449] = (75 as i32);
__init[450] = (75 as i32);
__init[451] = (75 as i32);
__init[452] = (75 as i32);
__init[453] = (75 as i32);
__init[454] = (75 as i32);
__init[455] = (75 as i32);
__init[456] = (75 as i32);
__init[457] = (75 as i32);
__init[458] = (75 as i32);
__init[459] = (75 as i32);
__init[460] = (75 as i32);
__init[461] = (75 as i32);
__init[462] = (75 as i32);
__init[463] = (75 as i32);
__init[464] = (75 as i32);
__init[465] = (75 as i32);
__init[466] = (75 as i32);
__init[467] = (75 as i32);
__init[468] = (75 as i32);
__init[469] = (75 as i32);
__init[470] = (75 as i32);
__init[471] = (75 as i32);
__init[472] = (75 as i32);
__init[473] = (75 as i32);
__init[474] = (75 as i32);
__init[475] = (75 as i32);
__init[476] = (75 as i32);
__init[477] = (75 as i32);
__init[478] = (75 as i32);
__init[479] = (75 as i32);
__init[480] = (75 as i32);
__init[481] = (75 as i32);
__init[482] = (75 as i32);
__init[483] = (75 as i32);
__init[484] = (75 as i32);
__init[485] = (75 as i32);
__init[486] = (75 as i32);
__init[487] = (75 as i32);
__init[488] = (75 as i32);
__init[489] = (75 as i32);
__init[490] = (75 as i32);
__init[491] = (75 as i32);
__init[492] = (75 as i32);
__init[493] = (75 as i32);
__init[494] = (75 as i32);
__init[495] = (75 as i32);
__init[496] = (75 as i32);
__init[497] = (75 as i32);
__init[498] = (75 as i32);
__init[499] = (75 as i32);
__init[500] = (75 as i32);
__init[501] = (75 as i32);
__init[502] = (75 as i32);
__init[503] = (75 as i32);
__init[504] = (75 as i32);
__init[505] = (75 as i32);
__init[506] = (75 as i32);
__init[507] = (75 as i32);
__init[508] = (75 as i32);
__init[509] = (75 as i32);
__init[510] = (75 as i32);
__init[511] = (75 as i32);
__init[512] = (75 as i32);
__init[513] = (75 as i32);
__init[514] = (75 as i32);
__init[515] = (75 as i32);
__init[516] = (75 as i32);
__init[517] = (75 as i32);
__init[518] = (75 as i32);
__init[519] = (75 as i32);
__init[520] = (75 as i32);
__init[521] = (75 as i32);
__init[522] = (75 as i32);
__init[523] = (75 as i32);
__init[524] = (75 as i32);
__init[525] = (75 as i32);
__init[526] = (75 as i32);
__init[527] = (75 as i32);
__init[528] = (75 as i32);
__init[529] = (75 as i32);
__init[530] = (75 as i32);
__init[531] = (75 as i32);
__init[532] = (75 as i32);
__init[533] = (75 as i32);
__init[534] = (75 as i32);
__init[535] = (75 as i32);
__init[536] = (75 as i32);
__init[537] = (75 as i32);
__init[538] = (75 as i32);
__init[539] = (75 as i32);
__init[540] = (75 as i32);
__init[541] = (75 as i32);
__init[542] = (75 as i32);
__init[543] = (75 as i32);
__init[544] = (75 as i32);
__init[545] = (75 as i32);
__init[546] = (75 as i32);
__init[547] = (75 as i32);
__init[548] = (75 as i32);
__init[549] = (75 as i32);
__init[550] = (75 as i32);
__init[551] = (75 as i32);
__init[552] = (75 as i32);
__init[553] = (75 as i32);
__init[554] = (75 as i32);
__init[555] = (75 as i32);
__init[556] = (75 as i32);
__init[557] = (75 as i32);
__init[558] = (75 as i32);
__init[559] = (75 as i32);
__init[560] = (75 as i32);
__init[561] = (75 as i32);
__init[562] = (75 as i32);
__init[563] = (75 as i32);
__init[564] = (75 as i32);
__init[565] = (75 as i32);
__init[566] = (75 as i32);
__init[567] = (75 as i32);
__init[568] = (75 as i32);
__init[569] = (75 as i32);
__init[570] = (75 as i32);
__init[571] = (75 as i32);
__init[572] = (75 as i32);
__init[573] = (75 as i32);
__init[574] = (75 as i32);
__init[575] = (75 as i32);
__init[576] = (75 as i32);
__init[577] = (75 as i32);
__init[578] = (75 as i32);
__init[579] = (75 as i32);
__init[580] = (75 as i32);
__init[581] = (75 as i32);
__init[582] = (75 as i32);
__init[583] = (75 as i32);
__init[584] = (75 as i32);
__init[585] = (75 as i32);
__init[586] = (75 as i32);
__init[587] = (75 as i32);
__init[588] = (75 as i32);
__init[589] = (75 as i32);
__init[590] = (75 as i32);
__init[591] = (75 as i32);
__init[592] = (75 as i32);
__init[593] = (75 as i32);
__init[594] = (75 as i32);
__init[595] = (75 as i32);
__init[596] = (75 as i32);
__init[597] = (75 as i32);
__init[598] = (75 as i32);
__init[599] = (75 as i32);
__init[600] = (75 as i32);
__init[601] = (75 as i32);
__init[602] = (75 as i32);
__init[603] = (75 as i32);
__init[604] = (75 as i32);
__init[605] = (75 as i32);
__init[606] = (75 as i32);
__init[607] = (75 as i32);
__init[608] = (75 as i32);
__init[609] = (75 as i32);
__init[610] = (75 as i32);
__init[611] = (75 as i32);
__init[612] = (75 as i32);
__init[613] = (75 as i32);
__init[614] = (75 as i32);
__init[615] = (75 as i32);
__init[616] = (75 as i32);
__init[617] = (75 as i32);
__init[618] = (75 as i32);
__init[619] = (75 as i32);
__init[620] = (75 as i32);
__init[621] = (75 as i32);
__init[622] = (75 as i32);
__init[623] = (75 as i32);
__init[624] = (75 as i32);
__init[625] = (75 as i32);
__init[626] = (75 as i32);
__init[627] = (75 as i32);
__init[628] = (75 as i32);
__init[629] = (75 as i32);
__init[630] = (75 as i32);
__init[631] = (75 as i32);
__init[632] = (75 as i32);
__init[633] = (75 as i32);
__init[634] = (75 as i32);
__init[635] = (75 as i32);
__init[636] = (75 as i32);
__init[637] = (75 as i32);
__init[638] = (75 as i32);
__init[639] = (75 as i32);
__init[640] = (75 as i32);
__init[641] = (75 as i32);
__init[642] = (75 as i32);
__init[643] = (75 as i32);
__init[644] = (75 as i32);
__init[645] = (75 as i32);
__init[646] = (75 as i32);
__init[647] = (75 as i32);
__init } };
    pub static mut PS_Config_Lmt_FW_Diff_N: [i32; 1600] = unsafe { { let mut __init: [i32; 1600] = core::mem::zeroed();
__init[0] = ((75 as i32)).wrapping_neg();
__init[1] = ((75 as i32)).wrapping_neg();
__init[2] = ((75 as i32)).wrapping_neg();
__init[3] = ((75 as i32)).wrapping_neg();
__init[4] = ((75 as i32)).wrapping_neg();
__init[5] = ((75 as i32)).wrapping_neg();
__init[6] = ((75 as i32)).wrapping_neg();
__init[7] = ((75 as i32)).wrapping_neg();
__init[8] = ((75 as i32)).wrapping_neg();
__init[9] = ((75 as i32)).wrapping_neg();
__init[10] = ((75 as i32)).wrapping_neg();
__init[11] = ((75 as i32)).wrapping_neg();
__init[12] = ((75 as i32)).wrapping_neg();
__init[13] = ((75 as i32)).wrapping_neg();
__init[14] = ((75 as i32)).wrapping_neg();
__init[15] = ((75 as i32)).wrapping_neg();
__init[16] = ((75 as i32)).wrapping_neg();
__init[17] = ((75 as i32)).wrapping_neg();
__init[18] = ((75 as i32)).wrapping_neg();
__init[19] = ((75 as i32)).wrapping_neg();
__init[20] = ((75 as i32)).wrapping_neg();
__init[21] = ((75 as i32)).wrapping_neg();
__init[22] = ((75 as i32)).wrapping_neg();
__init[23] = ((75 as i32)).wrapping_neg();
__init[24] = ((75 as i32)).wrapping_neg();
__init[25] = ((75 as i32)).wrapping_neg();
__init[26] = ((75 as i32)).wrapping_neg();
__init[27] = ((75 as i32)).wrapping_neg();
__init[28] = ((75 as i32)).wrapping_neg();
__init[29] = ((75 as i32)).wrapping_neg();
__init[30] = ((75 as i32)).wrapping_neg();
__init[31] = ((75 as i32)).wrapping_neg();
__init[32] = ((75 as i32)).wrapping_neg();
__init[33] = ((75 as i32)).wrapping_neg();
__init[34] = ((75 as i32)).wrapping_neg();
__init[35] = ((75 as i32)).wrapping_neg();
__init[36] = ((75 as i32)).wrapping_neg();
__init[37] = ((75 as i32)).wrapping_neg();
__init[38] = ((75 as i32)).wrapping_neg();
__init[39] = ((75 as i32)).wrapping_neg();
__init[40] = ((75 as i32)).wrapping_neg();
__init[41] = ((75 as i32)).wrapping_neg();
__init[42] = ((75 as i32)).wrapping_neg();
__init[43] = ((75 as i32)).wrapping_neg();
__init[44] = ((75 as i32)).wrapping_neg();
__init[45] = ((75 as i32)).wrapping_neg();
__init[46] = ((75 as i32)).wrapping_neg();
__init[47] = ((75 as i32)).wrapping_neg();
__init[48] = ((75 as i32)).wrapping_neg();
__init[49] = ((75 as i32)).wrapping_neg();
__init[50] = ((75 as i32)).wrapping_neg();
__init[51] = ((75 as i32)).wrapping_neg();
__init[52] = ((75 as i32)).wrapping_neg();
__init[53] = ((75 as i32)).wrapping_neg();
__init[54] = ((75 as i32)).wrapping_neg();
__init[55] = ((75 as i32)).wrapping_neg();
__init[56] = ((75 as i32)).wrapping_neg();
__init[57] = ((75 as i32)).wrapping_neg();
__init[58] = ((75 as i32)).wrapping_neg();
__init[59] = ((75 as i32)).wrapping_neg();
__init[60] = ((75 as i32)).wrapping_neg();
__init[61] = ((75 as i32)).wrapping_neg();
__init[62] = ((75 as i32)).wrapping_neg();
__init[63] = ((75 as i32)).wrapping_neg();
__init[64] = ((75 as i32)).wrapping_neg();
__init[65] = ((75 as i32)).wrapping_neg();
__init[66] = ((75 as i32)).wrapping_neg();
__init[67] = ((75 as i32)).wrapping_neg();
__init[68] = ((75 as i32)).wrapping_neg();
__init[69] = ((75 as i32)).wrapping_neg();
__init[70] = ((75 as i32)).wrapping_neg();
__init[71] = ((75 as i32)).wrapping_neg();
__init[72] = ((75 as i32)).wrapping_neg();
__init[73] = ((75 as i32)).wrapping_neg();
__init[74] = ((75 as i32)).wrapping_neg();
__init[75] = ((75 as i32)).wrapping_neg();
__init[76] = ((75 as i32)).wrapping_neg();
__init[77] = ((75 as i32)).wrapping_neg();
__init[78] = ((75 as i32)).wrapping_neg();
__init[79] = ((75 as i32)).wrapping_neg();
__init[80] = ((75 as i32)).wrapping_neg();
__init[81] = ((75 as i32)).wrapping_neg();
__init[82] = ((75 as i32)).wrapping_neg();
__init[83] = ((75 as i32)).wrapping_neg();
__init[84] = ((75 as i32)).wrapping_neg();
__init[85] = ((75 as i32)).wrapping_neg();
__init[86] = ((75 as i32)).wrapping_neg();
__init[87] = ((75 as i32)).wrapping_neg();
__init[88] = ((75 as i32)).wrapping_neg();
__init[89] = ((75 as i32)).wrapping_neg();
__init[90] = ((75 as i32)).wrapping_neg();
__init[91] = ((75 as i32)).wrapping_neg();
__init[92] = ((75 as i32)).wrapping_neg();
__init[93] = ((75 as i32)).wrapping_neg();
__init[94] = ((75 as i32)).wrapping_neg();
__init[95] = ((75 as i32)).wrapping_neg();
__init[96] = ((75 as i32)).wrapping_neg();
__init[97] = ((75 as i32)).wrapping_neg();
__init[98] = ((75 as i32)).wrapping_neg();
__init[99] = ((75 as i32)).wrapping_neg();
__init[100] = ((75 as i32)).wrapping_neg();
__init[101] = ((75 as i32)).wrapping_neg();
__init[102] = ((75 as i32)).wrapping_neg();
__init[103] = ((75 as i32)).wrapping_neg();
__init[104] = ((75 as i32)).wrapping_neg();
__init[105] = ((75 as i32)).wrapping_neg();
__init[106] = ((75 as i32)).wrapping_neg();
__init[107] = ((75 as i32)).wrapping_neg();
__init[108] = ((75 as i32)).wrapping_neg();
__init[109] = ((75 as i32)).wrapping_neg();
__init[110] = ((75 as i32)).wrapping_neg();
__init[111] = ((75 as i32)).wrapping_neg();
__init[112] = ((75 as i32)).wrapping_neg();
__init[113] = ((75 as i32)).wrapping_neg();
__init[114] = ((75 as i32)).wrapping_neg();
__init[115] = ((75 as i32)).wrapping_neg();
__init[116] = ((75 as i32)).wrapping_neg();
__init[117] = ((75 as i32)).wrapping_neg();
__init[118] = ((75 as i32)).wrapping_neg();
__init[119] = ((75 as i32)).wrapping_neg();
__init[120] = ((75 as i32)).wrapping_neg();
__init[121] = ((75 as i32)).wrapping_neg();
__init[122] = ((75 as i32)).wrapping_neg();
__init[123] = ((75 as i32)).wrapping_neg();
__init[124] = ((75 as i32)).wrapping_neg();
__init[125] = ((75 as i32)).wrapping_neg();
__init[126] = ((75 as i32)).wrapping_neg();
__init[127] = ((75 as i32)).wrapping_neg();
__init[128] = ((75 as i32)).wrapping_neg();
__init[129] = ((75 as i32)).wrapping_neg();
__init[130] = ((75 as i32)).wrapping_neg();
__init[131] = ((75 as i32)).wrapping_neg();
__init[132] = ((75 as i32)).wrapping_neg();
__init[133] = ((75 as i32)).wrapping_neg();
__init[134] = ((75 as i32)).wrapping_neg();
__init[135] = ((75 as i32)).wrapping_neg();
__init[136] = ((75 as i32)).wrapping_neg();
__init[137] = ((75 as i32)).wrapping_neg();
__init[138] = ((75 as i32)).wrapping_neg();
__init[139] = ((75 as i32)).wrapping_neg();
__init[140] = ((75 as i32)).wrapping_neg();
__init[141] = ((75 as i32)).wrapping_neg();
__init[142] = ((75 as i32)).wrapping_neg();
__init[143] = ((75 as i32)).wrapping_neg();
__init[144] = ((75 as i32)).wrapping_neg();
__init[145] = ((75 as i32)).wrapping_neg();
__init[146] = ((75 as i32)).wrapping_neg();
__init[147] = ((75 as i32)).wrapping_neg();
__init[148] = ((75 as i32)).wrapping_neg();
__init[149] = ((75 as i32)).wrapping_neg();
__init[150] = ((75 as i32)).wrapping_neg();
__init[151] = ((75 as i32)).wrapping_neg();
__init[152] = ((75 as i32)).wrapping_neg();
__init[153] = ((75 as i32)).wrapping_neg();
__init[154] = ((75 as i32)).wrapping_neg();
__init[155] = ((75 as i32)).wrapping_neg();
__init[156] = ((75 as i32)).wrapping_neg();
__init[157] = ((75 as i32)).wrapping_neg();
__init[158] = ((75 as i32)).wrapping_neg();
__init[159] = ((75 as i32)).wrapping_neg();
__init[160] = ((75 as i32)).wrapping_neg();
__init[161] = ((75 as i32)).wrapping_neg();
__init[162] = ((75 as i32)).wrapping_neg();
__init[163] = ((75 as i32)).wrapping_neg();
__init[164] = ((75 as i32)).wrapping_neg();
__init[165] = ((75 as i32)).wrapping_neg();
__init[166] = ((75 as i32)).wrapping_neg();
__init[167] = ((75 as i32)).wrapping_neg();
__init[168] = ((75 as i32)).wrapping_neg();
__init[169] = ((75 as i32)).wrapping_neg();
__init[170] = ((75 as i32)).wrapping_neg();
__init[171] = ((75 as i32)).wrapping_neg();
__init[172] = ((75 as i32)).wrapping_neg();
__init[173] = ((75 as i32)).wrapping_neg();
__init[174] = ((75 as i32)).wrapping_neg();
__init[175] = ((75 as i32)).wrapping_neg();
__init[176] = ((75 as i32)).wrapping_neg();
__init[177] = ((75 as i32)).wrapping_neg();
__init[178] = ((75 as i32)).wrapping_neg();
__init[179] = ((75 as i32)).wrapping_neg();
__init[180] = ((75 as i32)).wrapping_neg();
__init[181] = ((75 as i32)).wrapping_neg();
__init[182] = ((75 as i32)).wrapping_neg();
__init[183] = ((75 as i32)).wrapping_neg();
__init[184] = ((75 as i32)).wrapping_neg();
__init[185] = ((75 as i32)).wrapping_neg();
__init[186] = ((75 as i32)).wrapping_neg();
__init[187] = ((75 as i32)).wrapping_neg();
__init[188] = ((75 as i32)).wrapping_neg();
__init[189] = ((75 as i32)).wrapping_neg();
__init[190] = ((75 as i32)).wrapping_neg();
__init[191] = ((75 as i32)).wrapping_neg();
__init[192] = ((75 as i32)).wrapping_neg();
__init[193] = ((75 as i32)).wrapping_neg();
__init[194] = ((75 as i32)).wrapping_neg();
__init[195] = ((75 as i32)).wrapping_neg();
__init[196] = ((75 as i32)).wrapping_neg();
__init[197] = ((75 as i32)).wrapping_neg();
__init[198] = ((75 as i32)).wrapping_neg();
__init[199] = ((75 as i32)).wrapping_neg();
__init[200] = ((75 as i32)).wrapping_neg();
__init[201] = ((75 as i32)).wrapping_neg();
__init[202] = ((75 as i32)).wrapping_neg();
__init[203] = ((75 as i32)).wrapping_neg();
__init[204] = ((75 as i32)).wrapping_neg();
__init[205] = ((75 as i32)).wrapping_neg();
__init[206] = ((75 as i32)).wrapping_neg();
__init[207] = ((75 as i32)).wrapping_neg();
__init[208] = ((75 as i32)).wrapping_neg();
__init[209] = ((75 as i32)).wrapping_neg();
__init[210] = ((75 as i32)).wrapping_neg();
__init[211] = ((75 as i32)).wrapping_neg();
__init[212] = ((75 as i32)).wrapping_neg();
__init[213] = ((75 as i32)).wrapping_neg();
__init[214] = ((75 as i32)).wrapping_neg();
__init[215] = ((75 as i32)).wrapping_neg();
__init[216] = ((75 as i32)).wrapping_neg();
__init[217] = ((75 as i32)).wrapping_neg();
__init[218] = ((75 as i32)).wrapping_neg();
__init[219] = ((75 as i32)).wrapping_neg();
__init[220] = ((75 as i32)).wrapping_neg();
__init[221] = ((75 as i32)).wrapping_neg();
__init[222] = ((75 as i32)).wrapping_neg();
__init[223] = ((75 as i32)).wrapping_neg();
__init[224] = ((75 as i32)).wrapping_neg();
__init[225] = ((75 as i32)).wrapping_neg();
__init[226] = ((75 as i32)).wrapping_neg();
__init[227] = ((75 as i32)).wrapping_neg();
__init[228] = ((75 as i32)).wrapping_neg();
__init[229] = ((75 as i32)).wrapping_neg();
__init[230] = ((75 as i32)).wrapping_neg();
__init[231] = ((75 as i32)).wrapping_neg();
__init[232] = ((75 as i32)).wrapping_neg();
__init[233] = ((75 as i32)).wrapping_neg();
__init[234] = ((75 as i32)).wrapping_neg();
__init[235] = ((75 as i32)).wrapping_neg();
__init[236] = ((75 as i32)).wrapping_neg();
__init[237] = ((75 as i32)).wrapping_neg();
__init[238] = ((75 as i32)).wrapping_neg();
__init[239] = ((75 as i32)).wrapping_neg();
__init[240] = ((75 as i32)).wrapping_neg();
__init[241] = ((75 as i32)).wrapping_neg();
__init[242] = ((75 as i32)).wrapping_neg();
__init[243] = ((75 as i32)).wrapping_neg();
__init[244] = ((75 as i32)).wrapping_neg();
__init[245] = ((75 as i32)).wrapping_neg();
__init[246] = ((75 as i32)).wrapping_neg();
__init[247] = ((75 as i32)).wrapping_neg();
__init[248] = ((75 as i32)).wrapping_neg();
__init[249] = ((75 as i32)).wrapping_neg();
__init[250] = ((75 as i32)).wrapping_neg();
__init[251] = ((75 as i32)).wrapping_neg();
__init[252] = ((75 as i32)).wrapping_neg();
__init[253] = ((75 as i32)).wrapping_neg();
__init[254] = ((75 as i32)).wrapping_neg();
__init[255] = ((75 as i32)).wrapping_neg();
__init[256] = ((75 as i32)).wrapping_neg();
__init[257] = ((75 as i32)).wrapping_neg();
__init[258] = ((75 as i32)).wrapping_neg();
__init[259] = ((75 as i32)).wrapping_neg();
__init[260] = ((75 as i32)).wrapping_neg();
__init[261] = ((75 as i32)).wrapping_neg();
__init[262] = ((75 as i32)).wrapping_neg();
__init[263] = ((75 as i32)).wrapping_neg();
__init[264] = ((75 as i32)).wrapping_neg();
__init[265] = ((75 as i32)).wrapping_neg();
__init[266] = ((75 as i32)).wrapping_neg();
__init[267] = ((75 as i32)).wrapping_neg();
__init[268] = ((75 as i32)).wrapping_neg();
__init[269] = ((75 as i32)).wrapping_neg();
__init[270] = ((75 as i32)).wrapping_neg();
__init[271] = ((75 as i32)).wrapping_neg();
__init[272] = ((75 as i32)).wrapping_neg();
__init[273] = ((75 as i32)).wrapping_neg();
__init[274] = ((75 as i32)).wrapping_neg();
__init[275] = ((75 as i32)).wrapping_neg();
__init[276] = ((75 as i32)).wrapping_neg();
__init[277] = ((75 as i32)).wrapping_neg();
__init[278] = ((75 as i32)).wrapping_neg();
__init[279] = ((75 as i32)).wrapping_neg();
__init[280] = ((75 as i32)).wrapping_neg();
__init[281] = ((75 as i32)).wrapping_neg();
__init[282] = ((75 as i32)).wrapping_neg();
__init[283] = ((75 as i32)).wrapping_neg();
__init[284] = ((75 as i32)).wrapping_neg();
__init[285] = ((75 as i32)).wrapping_neg();
__init[286] = ((75 as i32)).wrapping_neg();
__init[287] = ((75 as i32)).wrapping_neg();
__init[288] = ((75 as i32)).wrapping_neg();
__init[289] = ((75 as i32)).wrapping_neg();
__init[290] = ((75 as i32)).wrapping_neg();
__init[291] = ((75 as i32)).wrapping_neg();
__init[292] = ((75 as i32)).wrapping_neg();
__init[293] = ((75 as i32)).wrapping_neg();
__init[294] = ((75 as i32)).wrapping_neg();
__init[295] = ((75 as i32)).wrapping_neg();
__init[296] = ((75 as i32)).wrapping_neg();
__init[297] = ((75 as i32)).wrapping_neg();
__init[298] = ((75 as i32)).wrapping_neg();
__init[299] = ((75 as i32)).wrapping_neg();
__init[300] = ((75 as i32)).wrapping_neg();
__init[301] = ((75 as i32)).wrapping_neg();
__init[302] = ((75 as i32)).wrapping_neg();
__init[303] = ((75 as i32)).wrapping_neg();
__init[304] = ((75 as i32)).wrapping_neg();
__init[305] = ((75 as i32)).wrapping_neg();
__init[306] = ((75 as i32)).wrapping_neg();
__init[307] = ((75 as i32)).wrapping_neg();
__init[308] = ((75 as i32)).wrapping_neg();
__init[309] = ((75 as i32)).wrapping_neg();
__init[310] = ((75 as i32)).wrapping_neg();
__init[311] = ((75 as i32)).wrapping_neg();
__init[312] = ((75 as i32)).wrapping_neg();
__init[313] = ((75 as i32)).wrapping_neg();
__init[314] = ((75 as i32)).wrapping_neg();
__init[315] = ((75 as i32)).wrapping_neg();
__init[316] = ((75 as i32)).wrapping_neg();
__init[317] = ((75 as i32)).wrapping_neg();
__init[318] = ((75 as i32)).wrapping_neg();
__init[319] = ((75 as i32)).wrapping_neg();
__init[320] = ((75 as i32)).wrapping_neg();
__init[321] = ((75 as i32)).wrapping_neg();
__init[322] = ((75 as i32)).wrapping_neg();
__init[323] = ((75 as i32)).wrapping_neg();
__init[324] = ((75 as i32)).wrapping_neg();
__init[325] = ((75 as i32)).wrapping_neg();
__init[326] = ((75 as i32)).wrapping_neg();
__init[327] = ((75 as i32)).wrapping_neg();
__init[328] = ((75 as i32)).wrapping_neg();
__init[329] = ((75 as i32)).wrapping_neg();
__init[330] = ((75 as i32)).wrapping_neg();
__init[331] = ((75 as i32)).wrapping_neg();
__init[332] = ((75 as i32)).wrapping_neg();
__init[333] = ((75 as i32)).wrapping_neg();
__init[334] = ((75 as i32)).wrapping_neg();
__init[335] = ((75 as i32)).wrapping_neg();
__init[336] = ((75 as i32)).wrapping_neg();
__init[337] = ((75 as i32)).wrapping_neg();
__init[338] = ((75 as i32)).wrapping_neg();
__init[339] = ((75 as i32)).wrapping_neg();
__init[340] = ((75 as i32)).wrapping_neg();
__init[341] = ((75 as i32)).wrapping_neg();
__init[342] = ((75 as i32)).wrapping_neg();
__init[343] = ((75 as i32)).wrapping_neg();
__init[344] = ((75 as i32)).wrapping_neg();
__init[345] = ((75 as i32)).wrapping_neg();
__init[346] = ((75 as i32)).wrapping_neg();
__init[347] = ((75 as i32)).wrapping_neg();
__init[348] = ((75 as i32)).wrapping_neg();
__init[349] = ((75 as i32)).wrapping_neg();
__init[350] = ((75 as i32)).wrapping_neg();
__init[351] = ((75 as i32)).wrapping_neg();
__init[352] = ((75 as i32)).wrapping_neg();
__init[353] = ((75 as i32)).wrapping_neg();
__init[354] = ((75 as i32)).wrapping_neg();
__init[355] = ((75 as i32)).wrapping_neg();
__init[356] = ((75 as i32)).wrapping_neg();
__init[357] = ((75 as i32)).wrapping_neg();
__init[358] = ((75 as i32)).wrapping_neg();
__init[359] = ((75 as i32)).wrapping_neg();
__init[360] = ((75 as i32)).wrapping_neg();
__init[361] = ((75 as i32)).wrapping_neg();
__init[362] = ((75 as i32)).wrapping_neg();
__init[363] = ((75 as i32)).wrapping_neg();
__init[364] = ((75 as i32)).wrapping_neg();
__init[365] = ((75 as i32)).wrapping_neg();
__init[366] = ((75 as i32)).wrapping_neg();
__init[367] = ((75 as i32)).wrapping_neg();
__init[368] = ((75 as i32)).wrapping_neg();
__init[369] = ((75 as i32)).wrapping_neg();
__init[370] = ((75 as i32)).wrapping_neg();
__init[371] = ((75 as i32)).wrapping_neg();
__init[372] = ((75 as i32)).wrapping_neg();
__init[373] = ((75 as i32)).wrapping_neg();
__init[374] = ((75 as i32)).wrapping_neg();
__init[375] = ((75 as i32)).wrapping_neg();
__init[376] = ((75 as i32)).wrapping_neg();
__init[377] = ((75 as i32)).wrapping_neg();
__init[378] = ((75 as i32)).wrapping_neg();
__init[379] = ((75 as i32)).wrapping_neg();
__init[380] = ((75 as i32)).wrapping_neg();
__init[381] = ((75 as i32)).wrapping_neg();
__init[382] = ((75 as i32)).wrapping_neg();
__init[383] = ((75 as i32)).wrapping_neg();
__init[384] = ((75 as i32)).wrapping_neg();
__init[385] = ((75 as i32)).wrapping_neg();
__init[386] = ((75 as i32)).wrapping_neg();
__init[387] = ((75 as i32)).wrapping_neg();
__init[388] = ((75 as i32)).wrapping_neg();
__init[389] = ((75 as i32)).wrapping_neg();
__init[390] = ((75 as i32)).wrapping_neg();
__init[391] = ((75 as i32)).wrapping_neg();
__init[392] = ((75 as i32)).wrapping_neg();
__init[393] = ((75 as i32)).wrapping_neg();
__init[394] = ((75 as i32)).wrapping_neg();
__init[395] = ((75 as i32)).wrapping_neg();
__init[396] = ((75 as i32)).wrapping_neg();
__init[397] = ((75 as i32)).wrapping_neg();
__init[398] = ((75 as i32)).wrapping_neg();
__init[399] = ((75 as i32)).wrapping_neg();
__init[400] = ((75 as i32)).wrapping_neg();
__init[401] = ((75 as i32)).wrapping_neg();
__init[402] = ((75 as i32)).wrapping_neg();
__init[403] = ((75 as i32)).wrapping_neg();
__init[404] = ((75 as i32)).wrapping_neg();
__init[405] = ((75 as i32)).wrapping_neg();
__init[406] = ((75 as i32)).wrapping_neg();
__init[407] = ((75 as i32)).wrapping_neg();
__init[408] = ((75 as i32)).wrapping_neg();
__init[409] = ((75 as i32)).wrapping_neg();
__init[410] = ((75 as i32)).wrapping_neg();
__init[411] = ((75 as i32)).wrapping_neg();
__init[412] = ((75 as i32)).wrapping_neg();
__init[413] = ((75 as i32)).wrapping_neg();
__init[414] = ((75 as i32)).wrapping_neg();
__init[415] = ((75 as i32)).wrapping_neg();
__init[416] = ((75 as i32)).wrapping_neg();
__init[417] = ((75 as i32)).wrapping_neg();
__init[418] = ((75 as i32)).wrapping_neg();
__init[419] = ((75 as i32)).wrapping_neg();
__init[420] = ((75 as i32)).wrapping_neg();
__init[421] = ((75 as i32)).wrapping_neg();
__init[422] = ((75 as i32)).wrapping_neg();
__init[423] = ((75 as i32)).wrapping_neg();
__init[424] = ((75 as i32)).wrapping_neg();
__init[425] = ((75 as i32)).wrapping_neg();
__init[426] = ((75 as i32)).wrapping_neg();
__init[427] = ((75 as i32)).wrapping_neg();
__init[428] = ((75 as i32)).wrapping_neg();
__init[429] = ((75 as i32)).wrapping_neg();
__init[430] = ((75 as i32)).wrapping_neg();
__init[431] = ((75 as i32)).wrapping_neg();
__init[432] = ((75 as i32)).wrapping_neg();
__init[433] = ((75 as i32)).wrapping_neg();
__init[434] = ((75 as i32)).wrapping_neg();
__init[435] = ((75 as i32)).wrapping_neg();
__init[436] = ((75 as i32)).wrapping_neg();
__init[437] = ((75 as i32)).wrapping_neg();
__init[438] = ((75 as i32)).wrapping_neg();
__init[439] = ((75 as i32)).wrapping_neg();
__init[440] = ((75 as i32)).wrapping_neg();
__init[441] = ((75 as i32)).wrapping_neg();
__init[442] = ((75 as i32)).wrapping_neg();
__init[443] = ((75 as i32)).wrapping_neg();
__init[444] = ((75 as i32)).wrapping_neg();
__init[445] = ((75 as i32)).wrapping_neg();
__init[446] = ((75 as i32)).wrapping_neg();
__init[447] = ((75 as i32)).wrapping_neg();
__init[448] = ((75 as i32)).wrapping_neg();
__init[449] = ((75 as i32)).wrapping_neg();
__init[450] = ((75 as i32)).wrapping_neg();
__init[451] = ((75 as i32)).wrapping_neg();
__init[452] = ((75 as i32)).wrapping_neg();
__init[453] = ((75 as i32)).wrapping_neg();
__init[454] = ((75 as i32)).wrapping_neg();
__init[455] = ((75 as i32)).wrapping_neg();
__init[456] = ((75 as i32)).wrapping_neg();
__init[457] = ((75 as i32)).wrapping_neg();
__init[458] = ((75 as i32)).wrapping_neg();
__init[459] = ((75 as i32)).wrapping_neg();
__init[460] = ((75 as i32)).wrapping_neg();
__init[461] = ((75 as i32)).wrapping_neg();
__init[462] = ((75 as i32)).wrapping_neg();
__init[463] = ((75 as i32)).wrapping_neg();
__init[464] = ((75 as i32)).wrapping_neg();
__init[465] = ((75 as i32)).wrapping_neg();
__init[466] = ((75 as i32)).wrapping_neg();
__init[467] = ((75 as i32)).wrapping_neg();
__init[468] = ((75 as i32)).wrapping_neg();
__init[469] = ((75 as i32)).wrapping_neg();
__init[470] = ((75 as i32)).wrapping_neg();
__init[471] = ((75 as i32)).wrapping_neg();
__init[472] = ((75 as i32)).wrapping_neg();
__init[473] = ((75 as i32)).wrapping_neg();
__init[474] = ((75 as i32)).wrapping_neg();
__init[475] = ((75 as i32)).wrapping_neg();
__init[476] = ((75 as i32)).wrapping_neg();
__init[477] = ((75 as i32)).wrapping_neg();
__init[478] = ((75 as i32)).wrapping_neg();
__init[479] = ((75 as i32)).wrapping_neg();
__init[480] = ((75 as i32)).wrapping_neg();
__init[481] = ((75 as i32)).wrapping_neg();
__init[482] = ((75 as i32)).wrapping_neg();
__init[483] = ((75 as i32)).wrapping_neg();
__init[484] = ((75 as i32)).wrapping_neg();
__init[485] = ((75 as i32)).wrapping_neg();
__init[486] = ((75 as i32)).wrapping_neg();
__init[487] = ((75 as i32)).wrapping_neg();
__init[488] = ((75 as i32)).wrapping_neg();
__init[489] = ((75 as i32)).wrapping_neg();
__init[490] = ((75 as i32)).wrapping_neg();
__init[491] = ((75 as i32)).wrapping_neg();
__init[492] = ((75 as i32)).wrapping_neg();
__init[493] = ((75 as i32)).wrapping_neg();
__init[494] = ((75 as i32)).wrapping_neg();
__init[495] = ((75 as i32)).wrapping_neg();
__init[496] = ((75 as i32)).wrapping_neg();
__init[497] = ((75 as i32)).wrapping_neg();
__init[498] = ((75 as i32)).wrapping_neg();
__init[499] = ((75 as i32)).wrapping_neg();
__init[500] = ((75 as i32)).wrapping_neg();
__init[501] = ((75 as i32)).wrapping_neg();
__init[502] = ((75 as i32)).wrapping_neg();
__init[503] = ((75 as i32)).wrapping_neg();
__init[504] = ((75 as i32)).wrapping_neg();
__init[505] = ((75 as i32)).wrapping_neg();
__init[506] = ((75 as i32)).wrapping_neg();
__init[507] = ((75 as i32)).wrapping_neg();
__init[508] = ((75 as i32)).wrapping_neg();
__init[509] = ((75 as i32)).wrapping_neg();
__init[510] = ((75 as i32)).wrapping_neg();
__init[511] = ((75 as i32)).wrapping_neg();
__init[512] = ((75 as i32)).wrapping_neg();
__init[513] = ((75 as i32)).wrapping_neg();
__init[514] = ((75 as i32)).wrapping_neg();
__init[515] = ((75 as i32)).wrapping_neg();
__init[516] = ((75 as i32)).wrapping_neg();
__init[517] = ((75 as i32)).wrapping_neg();
__init[518] = ((75 as i32)).wrapping_neg();
__init[519] = ((75 as i32)).wrapping_neg();
__init[520] = ((75 as i32)).wrapping_neg();
__init[521] = ((75 as i32)).wrapping_neg();
__init[522] = ((75 as i32)).wrapping_neg();
__init[523] = ((75 as i32)).wrapping_neg();
__init[524] = ((75 as i32)).wrapping_neg();
__init[525] = ((75 as i32)).wrapping_neg();
__init[526] = ((75 as i32)).wrapping_neg();
__init[527] = ((75 as i32)).wrapping_neg();
__init[528] = ((75 as i32)).wrapping_neg();
__init[529] = ((75 as i32)).wrapping_neg();
__init[530] = ((75 as i32)).wrapping_neg();
__init[531] = ((75 as i32)).wrapping_neg();
__init[532] = ((75 as i32)).wrapping_neg();
__init[533] = ((75 as i32)).wrapping_neg();
__init[534] = ((75 as i32)).wrapping_neg();
__init[535] = ((75 as i32)).wrapping_neg();
__init[536] = ((75 as i32)).wrapping_neg();
__init[537] = ((75 as i32)).wrapping_neg();
__init[538] = ((75 as i32)).wrapping_neg();
__init[539] = ((75 as i32)).wrapping_neg();
__init[540] = ((75 as i32)).wrapping_neg();
__init[541] = ((75 as i32)).wrapping_neg();
__init[542] = ((75 as i32)).wrapping_neg();
__init[543] = ((75 as i32)).wrapping_neg();
__init[544] = ((75 as i32)).wrapping_neg();
__init[545] = ((75 as i32)).wrapping_neg();
__init[546] = ((75 as i32)).wrapping_neg();
__init[547] = ((75 as i32)).wrapping_neg();
__init[548] = ((75 as i32)).wrapping_neg();
__init[549] = ((75 as i32)).wrapping_neg();
__init[550] = ((75 as i32)).wrapping_neg();
__init[551] = ((75 as i32)).wrapping_neg();
__init[552] = ((75 as i32)).wrapping_neg();
__init[553] = ((75 as i32)).wrapping_neg();
__init[554] = ((75 as i32)).wrapping_neg();
__init[555] = ((75 as i32)).wrapping_neg();
__init[556] = ((75 as i32)).wrapping_neg();
__init[557] = ((75 as i32)).wrapping_neg();
__init[558] = ((75 as i32)).wrapping_neg();
__init[559] = ((75 as i32)).wrapping_neg();
__init[560] = ((75 as i32)).wrapping_neg();
__init[561] = ((75 as i32)).wrapping_neg();
__init[562] = ((75 as i32)).wrapping_neg();
__init[563] = ((75 as i32)).wrapping_neg();
__init[564] = ((75 as i32)).wrapping_neg();
__init[565] = ((75 as i32)).wrapping_neg();
__init[566] = ((75 as i32)).wrapping_neg();
__init[567] = ((75 as i32)).wrapping_neg();
__init[568] = ((75 as i32)).wrapping_neg();
__init[569] = ((75 as i32)).wrapping_neg();
__init[570] = ((75 as i32)).wrapping_neg();
__init[571] = ((75 as i32)).wrapping_neg();
__init[572] = ((75 as i32)).wrapping_neg();
__init[573] = ((75 as i32)).wrapping_neg();
__init[574] = ((75 as i32)).wrapping_neg();
__init[575] = ((75 as i32)).wrapping_neg();
__init[576] = ((75 as i32)).wrapping_neg();
__init[577] = ((75 as i32)).wrapping_neg();
__init[578] = ((75 as i32)).wrapping_neg();
__init[579] = ((75 as i32)).wrapping_neg();
__init[580] = ((75 as i32)).wrapping_neg();
__init[581] = ((75 as i32)).wrapping_neg();
__init[582] = ((75 as i32)).wrapping_neg();
__init[583] = ((75 as i32)).wrapping_neg();
__init[584] = ((75 as i32)).wrapping_neg();
__init[585] = ((75 as i32)).wrapping_neg();
__init[586] = ((75 as i32)).wrapping_neg();
__init[587] = ((75 as i32)).wrapping_neg();
__init[588] = ((75 as i32)).wrapping_neg();
__init[589] = ((75 as i32)).wrapping_neg();
__init[590] = ((75 as i32)).wrapping_neg();
__init[591] = ((75 as i32)).wrapping_neg();
__init[592] = ((75 as i32)).wrapping_neg();
__init[593] = ((75 as i32)).wrapping_neg();
__init[594] = ((75 as i32)).wrapping_neg();
__init[595] = ((75 as i32)).wrapping_neg();
__init[596] = ((75 as i32)).wrapping_neg();
__init[597] = ((75 as i32)).wrapping_neg();
__init[598] = ((75 as i32)).wrapping_neg();
__init[599] = ((75 as i32)).wrapping_neg();
__init[600] = ((75 as i32)).wrapping_neg();
__init[601] = ((75 as i32)).wrapping_neg();
__init[602] = ((75 as i32)).wrapping_neg();
__init[603] = ((75 as i32)).wrapping_neg();
__init[604] = ((75 as i32)).wrapping_neg();
__init[605] = ((75 as i32)).wrapping_neg();
__init[606] = ((75 as i32)).wrapping_neg();
__init[607] = ((75 as i32)).wrapping_neg();
__init[608] = ((75 as i32)).wrapping_neg();
__init[609] = ((75 as i32)).wrapping_neg();
__init[610] = ((75 as i32)).wrapping_neg();
__init[611] = ((75 as i32)).wrapping_neg();
__init[612] = ((75 as i32)).wrapping_neg();
__init[613] = ((75 as i32)).wrapping_neg();
__init[614] = ((75 as i32)).wrapping_neg();
__init[615] = ((75 as i32)).wrapping_neg();
__init[616] = ((75 as i32)).wrapping_neg();
__init[617] = ((75 as i32)).wrapping_neg();
__init[618] = ((75 as i32)).wrapping_neg();
__init[619] = ((75 as i32)).wrapping_neg();
__init[620] = ((75 as i32)).wrapping_neg();
__init[621] = ((75 as i32)).wrapping_neg();
__init[622] = ((75 as i32)).wrapping_neg();
__init[623] = ((75 as i32)).wrapping_neg();
__init[624] = ((75 as i32)).wrapping_neg();
__init[625] = ((75 as i32)).wrapping_neg();
__init[626] = ((75 as i32)).wrapping_neg();
__init[627] = ((75 as i32)).wrapping_neg();
__init[628] = ((75 as i32)).wrapping_neg();
__init[629] = ((75 as i32)).wrapping_neg();
__init[630] = ((75 as i32)).wrapping_neg();
__init[631] = ((75 as i32)).wrapping_neg();
__init[632] = ((75 as i32)).wrapping_neg();
__init[633] = ((75 as i32)).wrapping_neg();
__init[634] = ((75 as i32)).wrapping_neg();
__init[635] = ((75 as i32)).wrapping_neg();
__init[636] = ((75 as i32)).wrapping_neg();
__init[637] = ((75 as i32)).wrapping_neg();
__init[638] = ((75 as i32)).wrapping_neg();
__init[639] = ((75 as i32)).wrapping_neg();
__init[640] = ((75 as i32)).wrapping_neg();
__init[641] = ((75 as i32)).wrapping_neg();
__init[642] = ((75 as i32)).wrapping_neg();
__init[643] = ((75 as i32)).wrapping_neg();
__init[644] = ((75 as i32)).wrapping_neg();
__init[645] = ((75 as i32)).wrapping_neg();
__init[646] = ((75 as i32)).wrapping_neg();
__init[647] = ((75 as i32)).wrapping_neg();
__init } };
    pub static mut PS_Config_Diff_Test_Frame: i32 = (50 as i32);
    pub static mut AIN_Y: [u8; 40] = unsafe { { let mut __init: [u8; 40] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((7 as i32)) as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((9 as i32)) as u8);
__init[10] = (((10 as i32)) as u8);
__init[11] = (((11 as i32)) as u8);
__init[12] = (((12 as i32)) as u8);
__init[13] = (((13 as i32)) as u8);
__init[14] = (((14 as i32)) as u8);
__init[15] = (((15 as i32)) as u8);
__init[16] = (((16 as i32)) as u8);
__init[17] = (((17 as i32)) as u8);
__init[18] = (((18 as i32)) as u8);
__init[19] = (((19 as i32)) as u8);
__init[20] = (((20 as i32)) as u8);
__init[21] = (((21 as i32)) as u8);
__init[22] = (((22 as i32)) as u8);
__init[23] = (((23 as i32)) as u8);
__init[24] = (((24 as i32)) as u8);
__init[25] = (((25 as i32)) as u8);
__init[26] = (((26 as i32)) as u8);
__init[27] = (((27 as i32)) as u8);
__init[28] = (((28 as i32)) as u8);
__init[29] = (((29 as i32)) as u8);
__init[30] = (((30 as i32)) as u8);
__init[31] = (((31 as i32)) as u8);
__init[32] = (((32 as i32)) as u8);
__init[33] = (((33 as i32)) as u8);
__init[34] = (((34 as i32)) as u8);
__init[35] = (((35 as i32)) as u8);
__init } };
    pub static mut AIN_X: [u8; 40] = unsafe { { let mut __init: [u8; 40] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((7 as i32)) as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((9 as i32)) as u8);
__init[10] = (((10 as i32)) as u8);
__init[11] = (((11 as i32)) as u8);
__init[12] = (((12 as i32)) as u8);
__init[13] = (((13 as i32)) as u8);
__init[14] = (((14 as i32)) as u8);
__init[15] = (((15 as i32)) as u8);
__init[16] = (((16 as i32)) as u8);
__init[17] = (((17 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static nvt_selftest_seq_ops: seq_operations = unsafe { { let mut __init: seq_operations = core::mem::zeroed();
__init.start = Some(c_start);
__init.next = Some(c_next);
__init.stop = Some(c_stop);
__init.show = Some(c_show_selftest);
__init } };
    pub static nvt_selftest_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_selftest_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(seq_release);
__init } };
    pub static Key_Channel: u32 = (0 as u32);
}
use __globals::RecordResult_Short;
use __globals::RecordResult_Open;
use __globals::RecordResult_FWMutual;
use __globals::RecordResult_FW_CC;
use __globals::RecordResult_FW_DiffMax;
use __globals::RecordResult_FW_DiffMin;
use __globals::TestResult_Short;
use __globals::TestResult_Open;
use __globals::TestResult_FW_Rawdata;
use __globals::TestResult_FWMutual;
use __globals::TestResult_FW_CC;
use __globals::TestResult_Noise;
use __globals::TestResult_FW_DiffMax;
use __globals::TestResult_FW_DiffMin;
use __globals::RawData_Short;
use __globals::RawData_Open;
use __globals::RawData_Diff;
use __globals::RawData_Diff_Min;
use __globals::RawData_Diff_Max;
use __globals::RawData_FWMutual;
use __globals::RawData_FW_CC;
use __globals::NVT_proc_selftest_entry;
use __globals::nvt_mp_test_result_printed;
use __globals::fw_ver;
pub use __globals::mpcriteria;
use __globals::IC_X_CFG_SIZE;
use __globals::IC_Y_CFG_SIZE;
use __globals::IC_KEY_CFG_SIZE;
use __globals::PS_Config_Lmt_Short_Rawdata_P;
use __globals::X_Channel;
use __globals::Y_Channel;
use __globals::PS_Config_Lmt_Short_Rawdata_N;
use __globals::PS_Config_Lmt_Open_Rawdata_P;
use __globals::PS_Config_Lmt_Open_Rawdata_N;
use __globals::PS_Config_Lmt_FW_Rawdata_P;
use __globals::PS_Config_Lmt_FW_Rawdata_N;
use __globals::PS_Config_Lmt_FW_CC_P;
use __globals::PS_Config_Lmt_FW_CC_N;
use __globals::PS_Config_Lmt_FW_Diff_P;
use __globals::PS_Config_Lmt_FW_Diff_N;
use __globals::PS_Config_Diff_Test_Frame;
use __globals::AIN_Y;
use __globals::AIN_X;
pub use __globals::nvt_selftest_seq_ops;
use __globals::nvt_selftest_fops;
use __globals::Key_Channel;

// source line 90
unsafe extern "C" fn nvt_mp_buffer_init() -> i32 {
    let mut RecordResult_BufSize: u64 = ((((((IC_X_CFG_SIZE).wrapping_mul(IC_Y_CFG_SIZE))).wrapping_add(IC_KEY_CFG_SIZE))) as u64);
    let mut RawData_BufSize: u64 = ((((((((IC_X_CFG_SIZE).wrapping_mul(IC_Y_CFG_SIZE))).wrapping_add(IC_KEY_CFG_SIZE))) as u64)).wrapping_mul((4u64)));
    RecordResult_Short = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(RecordResult_Short).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RecordResult_Short failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (97 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RecordResult_Open = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(RecordResult_Open).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RecordResult_Open failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (103 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RecordResult_FWMutual = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(RecordResult_FWMutual).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RecordResult_FWMutual failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (109 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RecordResult_FW_CC = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(RecordResult_FW_CC).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RecordResult_FW_CC failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (115 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RecordResult_FW_DiffMax = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(RecordResult_FW_DiffMax).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RecordResult_FW_DiffMax failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (121 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RecordResult_FW_DiffMin = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RecordResult_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(RecordResult_FW_DiffMin).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RecordResult_FW_DiffMin failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (127 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RawData_Short = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
    if (!(!(RawData_Short).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RawData_Short failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (133 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RawData_Open = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
    if (!(!(RawData_Open).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RawData_Open failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (139 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RawData_Diff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
    if (!(!(RawData_Diff).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RawData_Diff failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (145 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RawData_Diff_Min = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
    if (!(!(RawData_Diff_Min).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RawData_Diff_Min failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (151 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RawData_Diff_Max = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
    if (!(!(RawData_Diff_Max).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RawData_Diff_Max failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (157 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RawData_FWMutual = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
    if (!(!(RawData_FWMutual).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RawData_FWMutual failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (163 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    RawData_FW_CC = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(RawData_BufSize, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
    if (!(!(RawData_FW_CC).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for RawData_FW_CC failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_buffer_init\0".as_ptr()) as *const u8), (169 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 183
unsafe extern "C" fn nvt_mp_buffer_deinit() {
    if !(RecordResult_Short).is_null() {
        kfree(((RecordResult_Short) as *const core::ffi::c_void));
        RecordResult_Short = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(RecordResult_Open).is_null() {
        kfree(((RecordResult_Open) as *const core::ffi::c_void));
        RecordResult_Open = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(RecordResult_FWMutual).is_null() {
        kfree(((RecordResult_FWMutual) as *const core::ffi::c_void));
        RecordResult_FWMutual = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(RecordResult_FW_CC).is_null() {
        kfree(((RecordResult_FW_CC) as *const core::ffi::c_void));
        RecordResult_FW_CC = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(RecordResult_FW_DiffMax).is_null() {
        kfree(((RecordResult_FW_DiffMax) as *const core::ffi::c_void));
        RecordResult_FW_DiffMax = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(RecordResult_FW_DiffMin).is_null() {
        kfree(((RecordResult_FW_DiffMin) as *const core::ffi::c_void));
        RecordResult_FW_DiffMin = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(RawData_Short).is_null() {
        kfree(((RawData_Short) as *const core::ffi::c_void));
        RawData_Short = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    }
    if !(RawData_Open).is_null() {
        kfree(((RawData_Open) as *const core::ffi::c_void));
        RawData_Open = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    }
    if !(RawData_Diff).is_null() {
        kfree(((RawData_Diff) as *const core::ffi::c_void));
        RawData_Diff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    }
    if !(RawData_Diff_Min).is_null() {
        kfree(((RawData_Diff_Min) as *const core::ffi::c_void));
        RawData_Diff_Min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    }
    if !(RawData_Diff_Max).is_null() {
        kfree(((RawData_Diff_Max) as *const core::ffi::c_void));
        RawData_Diff_Max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    }
    if !(RawData_FWMutual).is_null() {
        kfree(((RawData_FWMutual) as *const core::ffi::c_void));
        RawData_FWMutual = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    }
    if !(RawData_FW_CC).is_null() {
        kfree(((RawData_FW_CC) as *const core::ffi::c_void));
        RawData_FW_CC = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    }
}

// source line 251
unsafe extern "C" fn nvt_print_data_log_in_one_line(mut data: *mut i32, mut data_num: i32) {
    let mut tmp_log: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = (0 as i32);
    let mut count: i32 = ((((data_num).wrapping_mul((7 as i32)))).wrapping_add((1 as i32)));
    tmp_log = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(tmp_log).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for tmp_log failed!\n \0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_print_data_log_in_one_line\0".as_ptr()) as *const u8), (259 as i32)) };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (data_num))) { break '__kf_loop_1; }
            snprintf((tmp_log).wrapping_offset((((i).wrapping_mul((7 as i32)))) as isize), ((((count).wrapping_sub(((i).wrapping_mul((7 as i32)))))) as u64), ((b"%5d, \0".as_ptr()) as *const u8), (*(data).wrapping_offset((i) as isize)));
        }
    }
    (*(tmp_log).wrapping_offset((((data_num).wrapping_mul((7 as i32)))) as isize)) = (0 as u8);
    { {
}
_printk(((b"%s\0".as_ptr()) as *const u8), tmp_log) };
    if !(tmp_log).is_null() {
        kfree(((tmp_log) as *const core::ffi::c_void));
        tmp_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return;
}

// source line 276
unsafe extern "C" fn nvt_print_result_log_in_one_line(mut result: *mut u8, mut result_num: i32) {
    let mut tmp_log: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    count = ((((result_num).wrapping_mul((6 as i32)))).wrapping_add((1 as i32)));
    tmp_log = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(tmp_log).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for tmp_log failed!\n \0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_print_result_log_in_one_line\0".as_ptr()) as *const u8), (285 as i32)) };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (result_num))) { break '__kf_loop_1; }
            snprintf((tmp_log).wrapping_offset((((i).wrapping_mul((6 as i32)))) as isize), ((((count).wrapping_sub(((i).wrapping_mul((6 as i32)))))) as u64), ((b"0x%02X, \0".as_ptr()) as *const u8), (((*(result).wrapping_offset((i) as isize))) as i32));
        }
    }
    (*(tmp_log).wrapping_offset((((result_num).wrapping_mul((6 as i32)))) as isize)) = (0 as u8);
    { {
}
_printk(((b"%s\0".as_ptr()) as *const u8), tmp_log) };
    if !(tmp_log).is_null() {
        kfree(((tmp_log) as *const core::ffi::c_void));
        tmp_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return;
}

// source line 309
unsafe extern "C" fn nvt_print_lmt_array(mut array: *mut i32, mut x_ch: i32, mut y_ch: i32) {
    let mut j: i32 = (0 as i32);
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (y_ch))) { break '__kf_loop_1; }
            nvt_print_data_log_in_one_line((array).wrapping_offset((((j).wrapping_mul(x_ch))) as isize), x_ch);
            { {
}
_printk(((b"\n\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 323
unsafe extern "C" fn nvt_print_criteria() {
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_print_criteria\0".as_ptr()) as *const u8), (325 as i32)) };
    { {
}
_printk(((b"PS_Config_Lmt_Short_Rawdata_P:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_Short_Rawdata_P))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"PS_Config_Lmt_Short_Rawdata_N:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_Short_Rawdata_N))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"PS_Config_Lmt_Open_Rawdata_P:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_Open_Rawdata_P))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"PS_Config_Lmt_Open_Rawdata_N:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_Open_Rawdata_N))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"PS_Config_Lmt_FW_Rawdata_P:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_FW_Rawdata_P))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"PS_Config_Lmt_FW_Rawdata_N:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_FW_Rawdata_N))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"PS_Config_Lmt_FW_CC_P:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_FW_CC_P))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"PS_Config_Lmt_FW_CC_N:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_FW_CC_N))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"PS_Config_Lmt_FW_Diff_P:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_FW_Diff_P))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"PS_Config_Lmt_FW_Diff_N:\n\0".as_ptr()) as *const u8)) };
    nvt_print_lmt_array((((&raw mut (PS_Config_Lmt_FW_Diff_N))) as *mut i32), ((X_Channel) as i32), ((Y_Channel) as i32));
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_print_criteria\0".as_ptr()) as *const u8), (357 as i32)) };
}

// source line 360
unsafe extern "C" fn nvt_polling_hand_shake_status() -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = (0 as i32);
    let mut retry: i32 = (70 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (retry))) { break '__kf_loop_1; }
            nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((81 as i32)) as u32))));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((160 as i32)))) || ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((161 as i32))))) {
                break '__kf_loop_1;
            }
            usleep_range((((10000 as i32)) as u64), (((10000 as i32)) as u64));
        }
    }
    if ((i) >= (retry)) {
        { {
}
_printk(((b"\x013[%s] %s %d: polling hand shake status failed, buf[1]=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_polling_hand_shake_status\0".as_ptr()) as *const u8), (382 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
        nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
        CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((6 as i32)) as u16));
        { {
}
_printk(((b"\x013[%s] %s %d: Read back 5 bytes from offset EVENT_MAP_HOST_CMD: 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_polling_hand_shake_status\0".as_ptr()) as *const u8), (394 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) };
        return ((1 as i32)).wrapping_neg();
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 402
unsafe extern "C" fn nvt_switch_FreqHopEnDis(mut FreqHopEnDis: u8) -> i8 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut retry: u8 = (0 as u8);
    let mut ret: i8 = (0 as i8);
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_switch_FreqHopEnDis\0".as_ptr()) as *const u8), (408 as i32)) };
    {
        retry = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }; }
            if !(((((retry) as i32)) < ((20 as i32)))) { break '__kf_loop_1; }
            nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = FreqHopEnDis;
            CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            msleep((((35 as i32)) as u32));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
            CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if core::hint::unlikely(((((retry) as i32)) == ((20 as i32)))) {
        { {
}
_printk(((b"\x013[%s] %s %d: switch FreqHopEnDis 0x%02X failed, buf[1]=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_switch_FreqHopEnDis\0".as_ptr()) as *const u8), (430 as i32), ((FreqHopEnDis) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
        ret = ((((1 as i32)).wrapping_neg()) as i8);
    }
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_switch_FreqHopEnDis\0".as_ptr()) as *const u8), (434 as i32)) };
    return ret;
}

// source line 439
unsafe extern "C" fn nvt_read_baseline(mut xdata: *mut i32) -> i32 {
    let mut x_num: u8 = (0 as u8);
    let mut y_num: u8 = (0 as u8);
    let mut x: u32 = (0 as u32);
    let mut y: u32 = (0 as u32);
    let mut iArrayIndex: i32 = (0 as i32);
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_baseline\0".as_ptr()) as *const u8), (450 as i32)) };
    nvt_read_mdata((*((*(ts)).mmap)).BASELINE_ADDR, (*((*(ts)).mmap)).BASELINE_BTN_ADDR);
    nvt_get_mdata(xdata, (((&raw mut (x_num))) as *mut u8), (((&raw mut (y_num))) as *mut u8));
    {
        y = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = y; let __nv = (__old).wrapping_add(1); y = __nv; __old }; }
            if !(((y) < (((y_num) as u32)))) { break '__kf_loop_1; }
            {
                x = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = x; let __nv = (__old).wrapping_add(1); x = __nv; __old }; }
                    if !(((x) < (((x_num) as u32)))) { break '__kf_loop_2; }
                    iArrayIndex = ((((((y).wrapping_mul(((x_num) as u32)))).wrapping_add(x))) as i32);
                    (*(xdata).wrapping_offset((iArrayIndex) as isize)) = (((((*(xdata).wrapping_offset((iArrayIndex) as isize))) as i16)) as i32);
                }
            }
        }
    }
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_baseline\0".as_ptr()) as *const u8), (469 as i32)) };
    return (0 as i32);
}

// source line 474
unsafe extern "C" fn nvt_read_CC(mut xdata: *mut i32) -> i32 {
    let mut x_num: u8 = (0 as u8);
    let mut y_num: u8 = (0 as u8);
    let mut x: u32 = (0 as u32);
    let mut y: u32 = (0 as u32);
    let mut iArrayIndex: i32 = (0 as i32);
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_CC\0".as_ptr()) as *const u8), (485 as i32)) };
    if ((((nvt_get_fw_pipe()) as i32)) == ((0 as i32))) {
        nvt_read_mdata((*((*(ts)).mmap)).DIFF_PIPE1_ADDR, (*((*(ts)).mmap)).DIFF_BTN_PIPE1_ADDR);
    } else {
        nvt_read_mdata((*((*(ts)).mmap)).DIFF_PIPE0_ADDR, (*((*(ts)).mmap)).DIFF_BTN_PIPE0_ADDR);
    }
    nvt_get_mdata(xdata, (((&raw mut (x_num))) as *mut u8), (((&raw mut (y_num))) as *mut u8));
    {
        y = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = y; let __nv = (__old).wrapping_add(1); y = __nv; __old }; }
            if !(((y) < (((y_num) as u32)))) { break '__kf_loop_1; }
            {
                x = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = x; let __nv = (__old).wrapping_add(1); x = __nv; __old }; }
                    if !(((x) < (((x_num) as u32)))) { break '__kf_loop_2; }
                    iArrayIndex = ((((((y).wrapping_mul(((x_num) as u32)))).wrapping_add(x))) as i32);
                    (*(xdata).wrapping_offset((iArrayIndex) as isize)) = (((((*(xdata).wrapping_offset((iArrayIndex) as isize))) as i16)) as i32);
                }
            }
        }
    }
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_CC\0".as_ptr()) as *const u8), (507 as i32)) };
    return (0 as i32);
}

// source line 512
unsafe extern "C" fn nvt_enable_noise_collect(mut frame_num: i32) {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((71 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((170 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((frame_num) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
    CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((5 as i32)) as u16));
}

// source line 528
unsafe extern "C" fn nvt_read_fw_noise(mut xdata: *mut i32) -> i32 {
    let mut x_num: u8 = (0 as u8);
    let mut y_num: u8 = (0 as u8);
    let mut x: u32 = (0 as u32);
    let mut y: u32 = (0 as u32);
    let mut iArrayIndex: i32 = (0 as i32);
    let mut frame_num: i32 = (0 as i32);
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_fw_noise\0".as_ptr()) as *const u8), (540 as i32)) };
    if (nvt_clear_fw_status()) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    frame_num = { let __a: i32 = PS_Config_Diff_Test_Frame; let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    if ((frame_num) <= ((0 as i32))) {
        frame_num = (1 as i32);
    }
    { {
}
_printk(((b"%s: frame_num=%d\n\0".as_ptr()) as *const u8), ((b"nvt_read_fw_noise\0".as_ptr()) as *const u8), frame_num) };
    nvt_enable_noise_collect(frame_num);
    msleep(((((frame_num).wrapping_mul((83 as i32)))) as u32));
    if (nvt_polling_hand_shake_status()) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    if (nvt_get_fw_info()) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    if ((((nvt_get_fw_pipe()) as i32)) == ((0 as i32))) {
        nvt_read_mdata((*((*(ts)).mmap)).DIFF_PIPE0_ADDR, (*((*(ts)).mmap)).DIFF_BTN_PIPE0_ADDR);
    } else {
        nvt_read_mdata((*((*(ts)).mmap)).DIFF_PIPE1_ADDR, (*((*(ts)).mmap)).DIFF_BTN_PIPE1_ADDR);
    }
    nvt_get_mdata(xdata, (((&raw mut (x_num))) as *mut u8), (((&raw mut (y_num))) as *mut u8));
    {
        y = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = y; let __nv = (__old).wrapping_add(1); y = __nv; __old }; }
            if !(((y) < (((y_num) as u32)))) { break '__kf_loop_1; }
            {
                x = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = x; let __nv = (__old).wrapping_add(1); x = __nv; __old }; }
                    if !(((x) < (((x_num) as u32)))) { break '__kf_loop_2; }
                    iArrayIndex = ((((((y).wrapping_mul(((x_num) as u32)))).wrapping_add(x))) as i32);
                    (*(RawData_Diff_Max).wrapping_offset((iArrayIndex) as isize)) = (((((((((*(xdata).wrapping_offset((iArrayIndex) as isize))) >> (((8 as i32)) as u32))) & ((255 as i32)))) as i8)) as i32);
                    (*(RawData_Diff_Min).wrapping_offset((iArrayIndex) as isize)) = (((((((*(xdata).wrapping_offset((iArrayIndex) as isize))) & ((255 as i32)))) as i8)) as i32);
                }
            }
        }
    }
    nvt_change_mode((0 as u8));
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_fw_noise\0".as_ptr()) as *const u8), (588 as i32)) };
    return (0 as i32);
}

// source line 593
unsafe extern "C" fn nvt_enable_open_test() {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((69 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((170 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((2 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
    CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((5 as i32)) as u16));
}

// source line 609
unsafe extern "C" fn nvt_enable_short_test() {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((67 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((170 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((2 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
    CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((5 as i32)) as u16));
}

// source line 625
unsafe extern "C" fn nvt_read_fw_open(mut xdata: *mut i32) -> i32 {
    let mut raw_pipe_addr: u32 = (0 as u32);
    let mut rawdata_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut x: u32 = (0 as u32);
    let mut y: u32 = (0 as u32);
    let mut buf: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_fw_open\0".as_ptr()) as *const u8), (637 as i32)) };
    if (nvt_clear_fw_status()) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    nvt_enable_open_test();
    if (nvt_polling_hand_shake_status()) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    rawdata_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((((IC_X_CFG_SIZE).wrapping_mul(IC_Y_CFG_SIZE))).wrapping_mul((((2 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((((IC_X_CFG_SIZE).wrapping_mul(IC_Y_CFG_SIZE))).wrapping_mul((((2 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(rawdata_buf).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for rawdata_buf failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_fw_open\0".as_ptr()) as *const u8), (656 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    if ((((nvt_get_fw_pipe()) as i32)) == ((0 as i32))) {
        raw_pipe_addr = (*((*(ts)).mmap)).RAW_PIPE0_ADDR;
    } else {
        raw_pipe_addr = (*((*(ts)).mmap)).RAW_PIPE1_ADDR;
    }
    {
        y = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = y; let __nv = (__old).wrapping_add(1); y = __nv; __old }; }
            if !(((y) < (IC_Y_CFG_SIZE))) { break '__kf_loop_1; }
            nvt_set_page((((1 as i32)) as u16), ((raw_pipe_addr).wrapping_add(((((y).wrapping_mul(IC_X_CFG_SIZE))).wrapping_mul((((2 as i32)) as u32))))));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((raw_pipe_addr).wrapping_add(((((y).wrapping_mul(IC_X_CFG_SIZE))).wrapping_mul((((2 as i32)) as u32)))))) & ((((255 as i32)) as u32)))) as u8);
            CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), ((((((IC_X_CFG_SIZE).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) as u16));
            memcpy((((rawdata_buf).wrapping_offset((((((y).wrapping_mul(IC_X_CFG_SIZE))).wrapping_mul((((2 as i32)) as u32)))) as isize)) as *mut core::ffi::c_void), ((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((((IC_X_CFG_SIZE).wrapping_mul((((2 as i32)) as u32)))) as u64));
        }
    }
    {
        y = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = y; let __nv = (__old).wrapping_add(1); y = __nv; __old }; }
            if !(((y) < (IC_Y_CFG_SIZE))) { break '__kf_loop_2; }
            {
                x = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = x; let __nv = (__old).wrapping_add(1); x = __nv; __old }; }
                    if !(((x) < (IC_X_CFG_SIZE))) { break '__kf_loop_3; }
                    if (((((((*((((&raw mut (AIN_Y))) as *mut u8)).wrapping_offset((y) as isize))) as i32)) != ((255 as i32)))) && ((((((*((((&raw mut (AIN_X))) as *mut u8)).wrapping_offset((x) as isize))) as i32)) != ((255 as i32))))) {
                        (*(xdata).wrapping_offset(((((((((*((((&raw mut (AIN_Y))) as *mut u8)).wrapping_offset((y) as isize))) as u32)).wrapping_mul(X_Channel))).wrapping_add((((*((((&raw mut (AIN_X))) as *mut u8)).wrapping_offset((x) as isize))) as u32)))) as isize)) = (((((((((*(rawdata_buf).wrapping_offset((((((((y).wrapping_mul(IC_X_CFG_SIZE))).wrapping_add(x))).wrapping_mul((((2 as i32)) as u32)))) as isize))) as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*(rawdata_buf).wrapping_offset((((((((((y).wrapping_mul(IC_X_CFG_SIZE))).wrapping_add(x))).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)))))) as i16)) as i32);
                    }
                }
            }
        }
    }
    if !(rawdata_buf).is_null() {
        kfree(((rawdata_buf) as *const core::ffi::c_void));
        rawdata_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    nvt_change_mode((0 as u8));
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_fw_open\0".as_ptr()) as *const u8), (707 as i32)) };
    return (0 as i32);
}

// source line 712
unsafe extern "C" fn nvt_read_fw_short(mut xdata: *mut i32) -> i32 {
    let mut raw_pipe_addr: u32 = (0 as u32);
    let mut rawdata_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut x: u32 = (0 as u32);
    let mut y: u32 = (0 as u32);
    let mut buf: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut iArrayIndex: i32 = (0 as i32);
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_fw_short\0".as_ptr()) as *const u8), (725 as i32)) };
    if (nvt_clear_fw_status()) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    nvt_enable_short_test();
    if (nvt_polling_hand_shake_status()) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    rawdata_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_mul((((2 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_mul((((2 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(rawdata_buf).is_null())) {
        { {
}
_printk(((b"\x013[%s] %s %d: kzalloc for rawdata_buf failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_fw_short\0".as_ptr()) as *const u8), (744 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    if ((((nvt_get_fw_pipe()) as i32)) == ((0 as i32))) {
        raw_pipe_addr = (*((*(ts)).mmap)).RAW_PIPE0_ADDR;
    } else {
        raw_pipe_addr = (*((*(ts)).mmap)).RAW_PIPE1_ADDR;
    }
    {
        y = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = y; let __nv = (__old).wrapping_add(1); y = __nv; __old }; }
            if !(((y) < (Y_Channel))) { break '__kf_loop_1; }
            nvt_set_page((((1 as i32)) as u16), ((raw_pipe_addr).wrapping_add(((((y).wrapping_mul(X_Channel))).wrapping_mul((((2 as i32)) as u32))))));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((raw_pipe_addr).wrapping_add(((((y).wrapping_mul(X_Channel))).wrapping_mul((((2 as i32)) as u32)))))) & ((((255 as i32)) as u32)))) as u8);
            CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), ((((((X_Channel).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) as u16));
            memcpy((((rawdata_buf).wrapping_offset((((((y).wrapping_mul(X_Channel))).wrapping_mul((((2 as i32)) as u32)))) as isize)) as *mut core::ffi::c_void), ((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((((X_Channel).wrapping_mul((((2 as i32)) as u32)))) as u64));
        }
    }
    {
        y = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = y; let __nv = (__old).wrapping_add(1); y = __nv; __old }; }
            if !(((y) < (Y_Channel))) { break '__kf_loop_2; }
            {
                x = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = x; let __nv = (__old).wrapping_add(1); x = __nv; __old }; }
                    if !(((x) < (X_Channel))) { break '__kf_loop_3; }
                    iArrayIndex = ((((((y).wrapping_mul(X_Channel))).wrapping_add(x))) as i32);
                    (*(xdata).wrapping_offset((iArrayIndex) as isize)) = (((((((((*(rawdata_buf).wrapping_offset((((iArrayIndex).wrapping_mul((2 as i32)))) as isize))) as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*(rawdata_buf).wrapping_offset((((((iArrayIndex).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as i32)))))) as i16)) as i32);
                }
            }
        }
    }
    if !(rawdata_buf).is_null() {
        kfree(((rawdata_buf) as *const core::ffi::c_void));
        rawdata_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    nvt_change_mode((0 as u8));
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_fw_short\0".as_ptr()) as *const u8), (794 as i32)) };
    return (0 as i32);
}

// source line 806
unsafe extern "C" fn RawDataTest_SinglePoint_Sub(mut rawdata: *mut i32, mut RecordResult: *mut u8, mut x_ch: u8, mut y_ch: u8, mut Rawdata_Limit_Postive: *mut i32, mut Rawdata_Limit_Negative: *mut i32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut iArrayIndex: i32 = (0 as i32);
    let mut isPass: bool = ((1 as i32)) != 0;
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (((y_ch) as i32)))) { break '__kf_loop_1; }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((x_ch) as i32)))) { break '__kf_loop_2; }
                    iArrayIndex = ((((j).wrapping_mul(((x_ch) as i32)))).wrapping_add(i));
                    (*(RecordResult).wrapping_offset((iArrayIndex) as isize)) = (0 as u8);
                    if (((*(rawdata).wrapping_offset((iArrayIndex) as isize))) > ((*(Rawdata_Limit_Postive).wrapping_offset((iArrayIndex) as isize)))) {
                        { let __lp = (((RecordResult).wrapping_offset((iArrayIndex) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
                    }
                    if (((*(rawdata).wrapping_offset((iArrayIndex) as isize))) < ((*(Rawdata_Limit_Negative).wrapping_offset((iArrayIndex) as isize)))) {
                        { let __lp = (((RecordResult).wrapping_offset((iArrayIndex) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
    {
        j = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (((y_ch) as i32)))) { break '__kf_loop_3; }
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((x_ch) as i32)))) { break '__kf_loop_4; }
                    if (((((*(RecordResult).wrapping_offset((((((j).wrapping_mul(((x_ch) as i32)))).wrapping_add(i))) as isize))) as i32)) != ((0 as i32))) {
                        isPass = ((0 as i32)) != 0;
                        break '__kf_loop_4;
                    }
                }
            }
        }
    }
    if (!(isPass)) {
        return ((1 as i32)).wrapping_neg();
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_selftest_result(mut m: *mut seq_file, mut TestResult: i32, mut RecordResult: *mut u8, mut rawdata: *mut i32, mut x_len: u8, mut y_len: u8) {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut iArrayIndex: i32 = (0 as i32);
    match ((TestResult) as i128) {
        0 => '__kf_sw_1: {
            {
                seq_printf(m, ((b" PASS!\n\0".as_ptr()) as *const u8));
                if (!((nvt_mp_test_result_printed) != 0)) {
                    { {
}
_printk(((b" PASS!\n\0".as_ptr()) as *const u8)) };
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                seq_printf(m, ((b" ERROR! Read Data FAIL!\n\0".as_ptr()) as *const u8));
                if (!((nvt_mp_test_result_printed) != 0)) {
                    { {
}
_printk(((b" ERROR! Read Data FAIL!\n\0".as_ptr()) as *const u8)) };
                }
            }
            break '__kf_sw_1;
        },
        -1 => '__kf_sw_1: {
            {
                seq_printf(m, ((b" FAIL!\n\0".as_ptr()) as *const u8));
                if (!((nvt_mp_test_result_printed) != 0)) {
                    { {
}
_printk(((b" FAIL!\n\0".as_ptr()) as *const u8)) };
                }
            }
            {
                seq_printf(m, ((b"RecordResult:\n\0".as_ptr()) as *const u8));
                if (!((nvt_mp_test_result_printed) != 0)) {
                    { {
}
_printk(((b"RecordResult:\n\0".as_ptr()) as *const u8)) };
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((y_len) as i32)))) { break '__kf_loop_2; }
                    {
                        j = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (((x_len) as i32)))) { break '__kf_loop_3; }
                            iArrayIndex = ((((i).wrapping_mul(((x_len) as i32)))).wrapping_add(j));
                            seq_printf(m, ((b"0x%02X, \0".as_ptr()) as *const u8), (((*(RecordResult).wrapping_offset((iArrayIndex) as isize))) as i32));
                        }
                    }
                    if (!((nvt_mp_test_result_printed) != 0)) {
                        nvt_print_result_log_in_one_line((RecordResult).wrapping_offset((((i).wrapping_mul(((x_len) as i32)))) as isize), ((x_len) as i32));
                    }
                    {
                        seq_printf(m, ((b"\n\0".as_ptr()) as *const u8));
                        if (!((nvt_mp_test_result_printed) != 0)) {
                            { {
}
_printk(((b"\n\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            {
                seq_printf(m, ((b"ReadData:\n\0".as_ptr()) as *const u8));
                if (!((nvt_mp_test_result_printed) != 0)) {
                    { {
}
_printk(((b"ReadData:\n\0".as_ptr()) as *const u8)) };
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((y_len) as i32)))) { break '__kf_loop_4; }
                    {
                        j = (0 as i32);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (((x_len) as i32)))) { break '__kf_loop_5; }
                            iArrayIndex = ((((i).wrapping_mul(((x_len) as i32)))).wrapping_add(j));
                            seq_printf(m, ((b"%5d, \0".as_ptr()) as *const u8), (*(rawdata).wrapping_offset((iArrayIndex) as isize)));
                        }
                    }
                    if (!((nvt_mp_test_result_printed) != 0)) {
                        nvt_print_data_log_in_one_line((rawdata).wrapping_offset((((i).wrapping_mul(((x_len) as i32)))) as isize), ((x_len) as i32));
                    }
                    {
                        seq_printf(m, ((b"\n\0".as_ptr()) as *const u8));
                        if (!((nvt_mp_test_result_printed) != 0)) {
                            { {
}
_printk(((b"\n\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    {
        seq_printf(m, ((b"\n\0".as_ptr()) as *const u8));
        if (!((nvt_mp_test_result_printed) != 0)) {
            { {
}
_printk(((b"\n\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 947
unsafe extern "C" fn c_show_selftest(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"c_show_selftest\0".as_ptr()) as *const u8), (949 as i32)) };
    {
        seq_printf(m, ((b"FW Version: %d\n\n\0".as_ptr()) as *const u8), ((fw_ver) as i32));
        if (!((nvt_mp_test_result_printed) != 0)) {
            { {
}
_printk(((b"FW Version: %d\n\n\0".as_ptr()) as *const u8), ((fw_ver) as i32)) };
        }
    }
    {
        seq_printf(m, ((b"Short Test\0".as_ptr()) as *const u8));
        if (!((nvt_mp_test_result_printed) != 0)) {
            { {
}
_printk(((b"Short Test\0".as_ptr()) as *const u8)) };
        }
    }
    print_selftest_result(m, TestResult_Short, RecordResult_Short, RawData_Short, ((X_Channel) as u8), ((Y_Channel) as u8));
    {
        seq_printf(m, ((b"Open Test\0".as_ptr()) as *const u8));
        if (!((nvt_mp_test_result_printed) != 0)) {
            { {
}
_printk(((b"Open Test\0".as_ptr()) as *const u8)) };
        }
    }
    print_selftest_result(m, TestResult_Open, RecordResult_Open, RawData_Open, ((X_Channel) as u8), ((Y_Channel) as u8));
    {
        seq_printf(m, ((b"FW Rawdata Test\0".as_ptr()) as *const u8));
        if (!((nvt_mp_test_result_printed) != 0)) {
            { {
}
_printk(((b"FW Rawdata Test\0".as_ptr()) as *const u8)) };
        }
    }
    if ((((TestResult_FW_Rawdata) == ((0 as i32)))) || (((TestResult_FW_Rawdata) == ((1 as i32))))) {
        print_selftest_result(m, TestResult_FWMutual, RecordResult_FWMutual, RawData_FWMutual, ((X_Channel) as u8), ((Y_Channel) as u8));
    } else {
        {
            seq_printf(m, ((b" FAIL!\n\0".as_ptr()) as *const u8));
            if (!((nvt_mp_test_result_printed) != 0)) {
                { {
}
_printk(((b" FAIL!\n\0".as_ptr()) as *const u8)) };
            }
        }
        if ((TestResult_FWMutual) == (((1 as i32)).wrapping_neg())) {
            {
                seq_printf(m, ((b"FW Mutual\0".as_ptr()) as *const u8));
                if (!((nvt_mp_test_result_printed) != 0)) {
                    { {
}
_printk(((b"FW Mutual\0".as_ptr()) as *const u8)) };
                }
            }
            print_selftest_result(m, TestResult_FWMutual, RecordResult_FWMutual, RawData_FWMutual, ((X_Channel) as u8), ((Y_Channel) as u8));
        }
        if ((TestResult_FW_CC) == (((1 as i32)).wrapping_neg())) {
            {
                seq_printf(m, ((b"FW CC\0".as_ptr()) as *const u8));
                if (!((nvt_mp_test_result_printed) != 0)) {
                    { {
}
_printk(((b"FW CC\0".as_ptr()) as *const u8)) };
                }
            }
            print_selftest_result(m, TestResult_FW_CC, RecordResult_FW_CC, RawData_FW_CC, ((X_Channel) as u8), ((Y_Channel) as u8));
        }
    }
    {
        seq_printf(m, ((b"Noise Test\0".as_ptr()) as *const u8));
        if (!((nvt_mp_test_result_printed) != 0)) {
            { {
}
_printk(((b"Noise Test\0".as_ptr()) as *const u8)) };
        }
    }
    if ((((TestResult_Noise) == ((0 as i32)))) || (((TestResult_Noise) == ((1 as i32))))) {
        print_selftest_result(m, TestResult_FW_DiffMax, RecordResult_FW_DiffMax, RawData_Diff_Max, ((X_Channel) as u8), ((Y_Channel) as u8));
    } else {
        {
            seq_printf(m, ((b" FAIL!\n\0".as_ptr()) as *const u8));
            if (!((nvt_mp_test_result_printed) != 0)) {
                { {
}
_printk(((b" FAIL!\n\0".as_ptr()) as *const u8)) };
            }
        }
        if ((TestResult_FW_DiffMax) == (((1 as i32)).wrapping_neg())) {
            {
                seq_printf(m, ((b"FW Diff Max\0".as_ptr()) as *const u8));
                if (!((nvt_mp_test_result_printed) != 0)) {
                    { {
}
_printk(((b"FW Diff Max\0".as_ptr()) as *const u8)) };
                }
            }
            print_selftest_result(m, TestResult_FW_DiffMax, RecordResult_FW_DiffMax, RawData_Diff_Max, ((X_Channel) as u8), ((Y_Channel) as u8));
        }
        if ((TestResult_FW_DiffMin) == (((1 as i32)).wrapping_neg())) {
            {
                seq_printf(m, ((b"FW Diff Min\0".as_ptr()) as *const u8));
                if (!((nvt_mp_test_result_printed) != 0)) {
                    { {
}
_printk(((b"FW Diff Min\0".as_ptr()) as *const u8)) };
                }
            }
            print_selftest_result(m, TestResult_FW_DiffMin, RecordResult_FW_DiffMin, RawData_Diff_Min, ((X_Channel) as u8), ((Y_Channel) as u8));
        }
    }
    nvt_mp_test_result_printed = (((1 as i32)) as i8);
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"c_show_selftest\0".as_ptr()) as *const u8), (993 as i32)) };
    return (0 as i32);
}

// source line 1008
unsafe extern "C" fn c_start(mut m: *mut seq_file, mut pos: *mut i64) -> *mut core::ffi::c_void {
    return (if (((*(pos))) < ((((1 as i32)) as i64))) { (((1 as i32)) as *mut core::ffi::c_void) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) });
}

// source line 1022
unsafe extern "C" fn c_next(mut m: *mut seq_file, mut v: *mut core::ffi::c_void, mut pos: *mut i64) -> *mut core::ffi::c_void {
    { let __lp = (pos) as *mut i64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 1036
unsafe extern "C" fn c_stop(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) {
    return;
}

// source line 1055
unsafe extern "C" fn nvt_selftest_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut np: *mut device_node = ((*((*(ts)).client)).dev).of_node;
    memset((((((&raw mut (mpcriteria))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (4096 as u64));
    TestResult_Short = (0 as i32);
    TestResult_Open = (0 as i32);
    TestResult_FW_Rawdata = (0 as i32);
    TestResult_FWMutual = (0 as i32);
    TestResult_FW_CC = (0 as i32);
    TestResult_Noise = (0 as i32);
    TestResult_FW_DiffMax = (0 as i32);
    TestResult_FW_DiffMin = (0 as i32);
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_selftest_open\0".as_ptr()) as *const u8), (1069 as i32)) };
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((512 as i32)).wrapping_neg();
    }
    if (nvt_get_fw_info()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        { {
}
_printk(((b"\x013[%s] %s %d: get fw info failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_selftest_open\0".as_ptr()) as *const u8), (1081 as i32)) };
        return ((11 as i32)).wrapping_neg();
    }
    fw_ver = (*(ts)).fw_ver;
    if of_property_read_bool(((np) as *const device_node), ((b"novatek,mp-support-dt\0".as_ptr()) as *const u8)) {
        snprintf((((&raw mut (mpcriteria))) as *mut u8), (4096 as u64), ((b"novatek-mp-criteria-%04X\0".as_ptr()) as *const u8), (((*(ts)).nvt_pid) as i32));
        if (nvt_mp_parse_dt(np, (((((&raw mut (mpcriteria))) as *mut u8)) as *const u8))) != 0 {
            mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
            { {
}
_printk(((b"\x013[%s] %s %d: mp parse device tree failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_selftest_open\0".as_ptr()) as *const u8), (1101 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: Not found novatek,mp-support-dt, use default setting\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_selftest_open\0".as_ptr()) as *const u8), (1105 as i32)) };
        nvt_print_criteria();
    }
    if (nvt_switch_FreqHopEnDis((((102 as i32)) as u8))) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        { {
}
_printk(((b"\x013[%s] %s %d: switch frequency hopping disable failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_selftest_open\0".as_ptr()) as *const u8), (1112 as i32)) };
        return ((11 as i32)).wrapping_neg();
    }
    if (nvt_check_fw_reset_state((((163 as i32)) as u32))) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        { {
}
_printk(((b"\x013[%s] %s %d: check fw reset state failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_selftest_open\0".as_ptr()) as *const u8), (1118 as i32)) };
        return ((11 as i32)).wrapping_neg();
    }
    msleep((((100 as i32)) as u32));
    if (nvt_clear_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        { {
}
_printk(((b"\x013[%s] %s %d: clear fw status failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_selftest_open\0".as_ptr()) as *const u8), (1127 as i32)) };
        return ((11 as i32)).wrapping_neg();
    }
    nvt_change_mode((((65 as i32)) as u8));
    if (nvt_check_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        { {
}
_printk(((b"\x013[%s] %s %d: check fw status failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_selftest_open\0".as_ptr()) as *const u8), (1135 as i32)) };
        return ((11 as i32)).wrapping_neg();
    }
    if ((nvt_read_baseline(RawData_FWMutual)) != ((0 as i32))) {
        TestResult_FWMutual = (1 as i32);
    } else {
        TestResult_FWMutual = RawDataTest_SinglePoint_Sub(RawData_FWMutual, RecordResult_FWMutual, ((X_Channel) as u8), ((Y_Channel) as u8), (((&raw mut (PS_Config_Lmt_FW_Rawdata_P))) as *mut i32), (((&raw mut (PS_Config_Lmt_FW_Rawdata_N))) as *mut i32));
    }
    if ((nvt_read_CC(RawData_FW_CC)) != ((0 as i32))) {
        TestResult_FW_CC = (1 as i32);
    } else {
        TestResult_FW_CC = RawDataTest_SinglePoint_Sub(RawData_FW_CC, RecordResult_FW_CC, ((X_Channel) as u8), ((Y_Channel) as u8), (((&raw mut (PS_Config_Lmt_FW_CC_P))) as *mut i32), (((&raw mut (PS_Config_Lmt_FW_CC_N))) as *mut i32));
    }
    if ((((TestResult_FWMutual) == ((1 as i32)))) || (((TestResult_FW_CC) == ((1 as i32))))) {
        TestResult_FW_Rawdata = (1 as i32);
    } else {
        if ((((TestResult_FWMutual) == (((1 as i32)).wrapping_neg()))) || (((TestResult_FW_CC) == (((1 as i32)).wrapping_neg())))) {
            TestResult_FW_Rawdata = ((1 as i32)).wrapping_neg();
        } else {
            TestResult_FW_Rawdata = (0 as i32);
        }
    }
    nvt_change_mode((0 as u8));
    if ((nvt_read_fw_noise(RawData_Diff)) != ((0 as i32))) {
        TestResult_Noise = (1 as i32);
        TestResult_FW_DiffMax = (1 as i32);
        TestResult_FW_DiffMin = (1 as i32);
    } else {
        TestResult_FW_DiffMax = RawDataTest_SinglePoint_Sub(RawData_Diff_Max, RecordResult_FW_DiffMax, ((X_Channel) as u8), ((Y_Channel) as u8), (((&raw mut (PS_Config_Lmt_FW_Diff_P))) as *mut i32), (((&raw mut (PS_Config_Lmt_FW_Diff_N))) as *mut i32));
        TestResult_FW_DiffMin = RawDataTest_SinglePoint_Sub(RawData_Diff_Min, RecordResult_FW_DiffMin, ((X_Channel) as u8), ((Y_Channel) as u8), (((&raw mut (PS_Config_Lmt_FW_Diff_P))) as *mut i32), (((&raw mut (PS_Config_Lmt_FW_Diff_N))) as *mut i32));
        if ((((TestResult_FW_DiffMax) == (((1 as i32)).wrapping_neg()))) || (((TestResult_FW_DiffMin) == (((1 as i32)).wrapping_neg())))) {
            TestResult_Noise = ((1 as i32)).wrapping_neg();
        } else {
            TestResult_Noise = (0 as i32);
        }
    }
    if ((nvt_read_fw_short(RawData_Short)) != ((0 as i32))) {
        TestResult_Short = (1 as i32);
    } else {
        TestResult_Short = RawDataTest_SinglePoint_Sub(RawData_Short, RecordResult_Short, ((X_Channel) as u8), ((Y_Channel) as u8), (((&raw mut (PS_Config_Lmt_Short_Rawdata_P))) as *mut i32), (((&raw mut (PS_Config_Lmt_Short_Rawdata_N))) as *mut i32));
    }
    if ((nvt_read_fw_open(RawData_Open)) != ((0 as i32))) {
        TestResult_Open = (1 as i32);
    } else {
        TestResult_Open = RawDataTest_SinglePoint_Sub(RawData_Open, RecordResult_Open, ((X_Channel) as u8), ((Y_Channel) as u8), (((&raw mut (PS_Config_Lmt_Open_Rawdata_P))) as *mut i32), (((&raw mut (PS_Config_Lmt_Open_Rawdata_N))) as *mut i32));
    }
    nvt_bootloader_reset();
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_selftest_open\0".as_ptr()) as *const u8), (1206 as i32)) };
    nvt_mp_test_result_printed = (0 as i8);
    return seq_open(file, (((&raw const (nvt_selftest_seq_ops))) as *const seq_operations));
}

// source line 1228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_mp_parse_ain(mut np: *mut device_node, mut name: *const u8, mut array: *mut u8, mut size: i32) -> i32 {
    let mut data: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut tmp: [i32; 40] = core::mem::zeroed::<[i32; 40]>();
    let mut i: i32 = 0 as i32;
    data = of_find_property(((np) as *const device_node), name, (((&raw mut (len))) as *mut i32));
    { let __old = len; let __nv = { let __b: i32 = (((4u64)) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; len = __nv; __nv };
    if (((((!(!(data).is_null()))) || ((!((len) != 0))))) || (((len) != (size)))) {
        { {
}
_printk(((b"\x013[%s] %s %d: error find %s. len=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_ain\0".as_ptr()) as *const u8), (1238 as i32), name, len) };
        return ((1 as i32)).wrapping_neg();
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: %s. len=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_ain\0".as_ptr()) as *const u8), (1241 as i32), name, len) };
        ret = of_property_read_u32_array(((np) as *const device_node), name, (((((&raw mut (tmp))) as *mut i32)) as *mut u32), ((len) as u64));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[%s] %s %d: error reading %s. ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_ain\0".as_ptr()) as *const u8), (1244 as i32), name, ret) };
            return ((1 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_1; }
                (*(array).wrapping_offset((i) as isize)) = (((*((((&raw mut (tmp))) as *mut i32)).wrapping_offset((i) as isize))) as u8);
            }
        }
        { {
}
_printk(((b"[NVT-ts] %s = \0".as_ptr()) as *const u8), name) };
        nvt_print_result_log_in_one_line(array, len);
        { {
}
_printk(((b"\n\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 1268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_mp_parse_u32(mut np: *mut device_node, mut name: *const u8, mut para: *mut i32) -> i32 {
    let mut ret: i32 = of_property_read_u32(((np) as *const device_node), name, ((para) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[%s] %s %d: error reading %s. ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_u32\0".as_ptr()) as *const u8), (1274 as i32), name, ret) };
        return ((1 as i32)).wrapping_neg();
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: %s=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_u32\0".as_ptr()) as *const u8), (1278 as i32), name, (*(para))) };
    }
    return (0 as i32);
}

// source line 1292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_mp_parse_array(mut np: *mut device_node, mut name: *const u8, mut array: *mut i32, mut size: i32) -> i32 {
    let mut data: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    data = of_find_property(((np) as *const device_node), name, (((&raw mut (len))) as *mut i32));
    { let __old = len; let __nv = { let __b: i32 = (((4u64)) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; len = __nv; __nv };
    if (((((!(!(data).is_null()))) || ((!((len) != 0))))) || (((len) < (size)))) {
        { {
}
_printk(((b"\x013[%s] %s %d: error find %s. len=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_array\0".as_ptr()) as *const u8), (1304 as i32), name, len) };
        return ((1 as i32)).wrapping_neg();
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: %s. len=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_array\0".as_ptr()) as *const u8), (1307 as i32), name, len) };
        ret = of_property_read_u32_array(((np) as *const device_node), name, ((array) as *mut u32), ((len) as u64));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[%s] %s %d: error reading %s. ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_array\0".as_ptr()) as *const u8), (1310 as i32), name, ret) };
            return ((1 as i32)).wrapping_neg();
        }
        { {
}
_printk(((b"\x013[%s] %s %d: %s =\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_array\0".as_ptr()) as *const u8), (1315 as i32), name) };
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < (Y_Channel))) { break '__kf_loop_1; }
                nvt_print_data_log_in_one_line((array).wrapping_offset((((((j) as u32)).wrapping_mul(X_Channel))) as isize), ((X_Channel) as i32));
                { {
}
_printk(((b"\n\0".as_ptr()) as *const u8)) };
            }
        }
    }
    return (0 as i32);
}

// source line 1337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_mp_parse_dt(mut root: *mut device_node, mut node_compatible: *const u8) -> i32 {
    let mut np: *mut device_node = root;
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    { {
}
_printk(((b"\x013[%s] %s %d: Parse mp criteria for node %s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_dt\0".as_ptr()) as *const u8), (1342 as i32), node_compatible) };
    {
        child = of_get_next_child(((root) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((root) as *const device_node), child); child = __v; __v }; }
            if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            if (of_device_is_compatible(((child) as *const device_node), node_compatible)) != 0 {
                { {
}
_printk(((b"\x013[%s] %s %d: found child node %s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_dt\0".as_ptr()) as *const u8), (1348 as i32), node_compatible) };
                np = child;
                break '__kf_loop_1;
            }
        }
    }
    if ((child) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Not found compatible node %s!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_dt\0".as_ptr()) as *const u8), (1354 as i32), node_compatible) };
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_u32(np, ((b"IC_X_CFG_SIZE\0".as_ptr()) as *const u8), (((((&raw mut (IC_X_CFG_SIZE))) as *mut u32)) as *mut i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_u32(np, ((b"IC_Y_CFG_SIZE\0".as_ptr()) as *const u8), (((((&raw mut (IC_Y_CFG_SIZE))) as *mut u32)) as *mut i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_u32(np, ((b"X_Channel\0".as_ptr()) as *const u8), (((((&raw mut (X_Channel))) as *mut u32)) as *mut i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_u32(np, ((b"Y_Channel\0".as_ptr()) as *const u8), (((((&raw mut (Y_Channel))) as *mut u32)) as *mut i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_ain(np, ((b"AIN_X\0".as_ptr()) as *const u8), (((&raw mut (AIN_X))) as *mut u8), ((IC_X_CFG_SIZE) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_ain(np, ((b"AIN_Y\0".as_ptr()) as *const u8), (((&raw mut (AIN_Y))) as *mut u8), ((IC_Y_CFG_SIZE) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_Short_Rawdata_P\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_Short_Rawdata_P))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_Short_Rawdata_N\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_Short_Rawdata_N))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_Open_Rawdata_P\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_Open_Rawdata_P))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_Open_Rawdata_N\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_Open_Rawdata_N))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_FW_Rawdata_P\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_FW_Rawdata_P))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_FW_Rawdata_N\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_FW_Rawdata_N))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_FW_CC_P\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_FW_CC_P))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_FW_CC_N\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_FW_CC_N))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_FW_Diff_P\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_FW_Diff_P))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_array(np, ((b"PS_Config_Lmt_FW_Diff_N\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Lmt_FW_Diff_N))) as *mut i32), ((((((X_Channel).wrapping_mul(Y_Channel))).wrapping_add(Key_Channel))) as i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    if (nvt_mp_parse_u32(np, ((b"PS_Config_Diff_Test_Frame\0".as_ptr()) as *const u8), (((&raw mut (PS_Config_Diff_Test_Frame))) as *mut i32))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x013[%s] %s %d: Parse mp criteria done!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_parse_dt\0".as_ptr()) as *const u8), (1431 as i32)) };
    return (0 as i32);
}

// source line 1445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_mp_proc_init() -> i32 {
    NVT_proc_selftest_entry = proc_create(((b"nvt_selftest\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_selftest_fops))) as *const proc_ops));
    if ((NVT_proc_selftest_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        { {
}
_printk(((b"\x013[%s] %s %d: create /proc/nvt_selftest Failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_proc_init\0".as_ptr()) as *const u8), (1449 as i32)) };
        return ((1 as i32)).wrapping_neg();
    } else {
        if (nvt_mp_buffer_init()) != 0 {
            { {
}
_printk(((b"\x013[%s] %s %d: Allocate mp memory failed\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_proc_init\0".as_ptr()) as *const u8), (1453 as i32)) };
            return ((1 as i32)).wrapping_neg();
        } else {
            { {
}
_printk(((b"\x013[%s] %s %d: create /proc/nvt_selftest Succeeded!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_proc_init\0".as_ptr()) as *const u8), (1457 as i32)) };
        }
        return (0 as i32);
    }
    0 as i32
}

// source line 1471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_mp_proc_deinit() {
    nvt_mp_buffer_deinit();
    if ((NVT_proc_selftest_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_selftest\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_selftest_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        { {
}
_printk(((b"\x013[%s] %s %d: Removed /proc/%s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_mp_proc_deinit\0".as_ptr()) as *const u8), (1478 as i32), ((b"nvt_selftest\0".as_ptr()) as *mut u8)) };
    }
}

