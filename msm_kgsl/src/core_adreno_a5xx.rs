// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a5xx
// Source: qcom/opensource/graphics-kernel/adreno_a5xx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t21_trace_adreno_sp_tp"]
    fn trace_adreno_sp_tp(ip: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t21_trace_kgsl_a5xx_irq_status"]
    fn trace_kgsl_a5xx_irq_status(adreno_dev: *mut adreno_device, status: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t21_trace_kgsl_clock_throttling"]
    fn trace_kgsl_clock_throttling(idle_10pct: i32, crc_50pct: i32, crc_more50pct: i32, crc_less50pct: i32, adj: i64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut critical_packet_constructed: i32 = 0 as i32;
    pub static mut crit_pkts_dwords: u32 = 0 as u32;
    pub static mut _a5xx_critical_pkts: [u32; 573] = unsafe { { let mut __init: [u32; 573] = core::mem::zeroed();
__init[0] = (((1074660865 as i32)) as u32);
__init[1] = (((2 as i32)) as u32);
__init[2] = (((1088915969 as i32)) as u32);
__init[3] = (((1048575 as i32)) as u32);
__init[4] = (((1223132161 as i32)) as u32);
__init[5] = (((5 as i32)) as u32);
__init[6] = (((1088914689 as i32)) as u32);
__init[7] = (((9 as i32)) as u32);
__init[8] = (((1223134085 as i32)) as u32);
__init[9] = (((1 as i32)) as u32);
__init[10] = (((8325 as i32)) as u32);
__init[11] = (((8324 as i32)) as u32);
__init[12] = (((8324 as i32)) as u32);
__init[13] = (((8324 as i32)) as u32);
__init[14] = (((1088783493 as i32)) as u32);
__init[15] = (((1 as i32)) as u32);
__init[16] = (((8325 as i32)) as u32);
__init[17] = (((8324 as i32)) as u32);
__init[18] = (((8324 as i32)) as u32);
__init[19] = (((8324 as i32)) as u32);
__init[20] = (((1088917761 as i32)) as u32);
__init[21] = (((4 as i32)) as u32);
__init[22] = (((1088918017 as i32)) as u32);
__init[23] = (((2 as i32)) as u32);
__init[24] = (((1223000065 as i32)) as u32);
__init[25] = (((16 as i32)) as u32);
__init[26] = (((1890582595 as i32)) as u32);
__init[27] = (((10485760 as i32)) as u32);
__init[28] = (0 as u32);
__init[29] = (0 as u32);
__init[30] = (((537001987 as i32)) as u32);
__init[31] = (((1457002499 as i32)) as u32);
__init[32] = (((3 as i32)) as u32);
__init[33] = (((538247168 as i32)) as u32);
__init[34] = (0 as u32);
__init[35] = (((512 as i32)) as u32);
__init[36] = (0 as u32);
__init[37] = (((537985268 as i32)) as u32);
__init[38] = (0 as u32);
__init[39] = (((1280 as i32)) as u32);
__init[40] = (((3105 as i32)) as u32);
__init[41] = (((538263556 as i32)) as u32);
__init[42] = (((3104 as i32)) as u32);
__init[43] = (((538263555 as i32)) as u32);
__init[44] = (((3107 as i32)) as u32);
__init[45] = (((538263560 as i32)) as u32);
__init[46] = (((3106 as i32)) as u32);
__init[47] = (((538271751 as i32)) as u32);
__init[48] = (0 as u32);
__init[49] = (((542457861 as i32)) as u32);
__init[50] = (((1065353216 as i32)) as u32);
__init[51] = (((542457862 as i32)) as u32);
__init[52] = (0 as u32);
__init[53] = (((50331648 as i32)) as u32);
__init[54] = (((537198592 as i32)) as u32);
__init[55] = (((1190133769 as i32)) as u32);
__init[56] = (((538902528 as i32)) as u32);
__init[57] = (((1134034954 as i32)) as u32);
__init[58] = (((538902537 as i32)) as u32);
__init[59] = (((1134037001 as i32)) as u32);
__init[60] = (((538443785 as i32)) as u32);
__init[61] = (((1175455753 as i32)) as u32);
__init[62] = (((593940 as i32)) as u32);
__init[63] = (((1644494857 as i32)) as u32);
__init[64] = (0 as u32);
__init[65] = (((1280 as i32)) as u32);
__init[66] = (((75497478 as i32)) as u32);
__init[67] = (3267760896 as u32);
__init[68] = (((41943054 as i32)) as u32);
__init[69] = (3267760912 as u32);
__init[70] = (0 as u32);
__init[71] = (((75497472 as i32)) as u32);
__init[72] = (0 as u32);
__init[73] = (((83886080 as i32)) as u32);
__init[74] = (0 as u32);
__init[75] = (0 as u32);
__init[76] = (0 as u32);
__init[77] = (0 as u32);
__init[78] = (0 as u32);
__init[79] = (0 as u32);
__init[80] = (0 as u32);
__init[81] = (0 as u32);
__init[82] = (0 as u32);
__init[83] = (0 as u32);
__init[84] = (0 as u32);
__init[85] = (0 as u32);
__init[86] = (0 as u32);
__init[87] = (0 as u32);
__init[88] = (0 as u32);
__init[89] = (0 as u32);
__init[90] = (0 as u32);
__init[91] = (0 as u32);
__init[92] = (0 as u32);
__init[93] = (0 as u32);
__init[94] = (((1890582563 as i32)) as u32);
__init[95] = (((7340032 as i32)) as u32);
__init[96] = (0 as u32);
__init[97] = (0 as u32);
__init[98] = (0 as u32);
__init[99] = (((50331648 as i32)) as u32);
__init[100] = (0 as u32);
__init[101] = (0 as u32);
__init[102] = (0 as u32);
__init[103] = (0 as u32);
__init[104] = (0 as u32);
__init[105] = (0 as u32);
__init[106] = (0 as u32);
__init[107] = (0 as u32);
__init[108] = (0 as u32);
__init[109] = (0 as u32);
__init[110] = (0 as u32);
__init[111] = (0 as u32);
__init[112] = (0 as u32);
__init[113] = (0 as u32);
__init[114] = (0 as u32);
__init[115] = (0 as u32);
__init[116] = (0 as u32);
__init[117] = (0 as u32);
__init[118] = (0 as u32);
__init[119] = (0 as u32);
__init[120] = (0 as u32);
__init[121] = (0 as u32);
__init[122] = (0 as u32);
__init[123] = (0 as u32);
__init[124] = (0 as u32);
__init[125] = (0 as u32);
__init[126] = (0 as u32);
__init[127] = (0 as u32);
__init[128] = (0 as u32);
__init[129] = (0 as u32);
__init[130] = (((1890615299 as i32)) as u32);
__init[131] = (((6422528 as i32)) as u32);
__init[132] = (0 as u32);
__init[133] = (0 as u32);
__init[134] = (((1890615299 as i32)) as u32);
__init[135] = (((19005448 as i32)) as u32);
__init[136] = (0 as u32);
__init[137] = (0 as u32);
__init[138] = (((1890582539 as i32)) as u32);
__init[139] = (((18350080 as i32)) as u32);
__init[140] = (((1 as i32)) as u32);
__init[141] = (0 as u32);
__init[142] = (0 as u32);
__init[143] = (0 as u32);
__init[144] = (0 as u32);
__init[145] = (0 as u32);
__init[146] = (0 as u32);
__init[147] = (0 as u32);
__init[148] = (0 as u32);
__init[149] = (((20971520 as i32)) as u32);
__init[150] = (((1883635713 as i32)) as u32);
__init[151] = (((25 as i32)) as u32);
__init[152] = (((1883635716 as i32)) as u32);
__init[153] = (((29 as i32)) as u32);
__init[154] = (0 as u32);
__init[155] = (0 as u32);
__init[156] = (((1 as i32)) as u32);
__init[157] = (((1883635716 as i32)) as u32);
__init[158] = (((28 as i32)) as u32);
__init[159] = (0 as u32);
__init[160] = (0 as u32);
__init[161] = (((1 as i32)) as u32);
__init[162] = (((1208914309 as i32)) as u32);
__init[163] = (0 as u32);
__init[164] = (0 as u32);
__init[165] = (0 as u32);
__init[166] = (0 as u32);
__init[167] = (((18 as i32)) as u32);
__init[168] = (((1881571328 as i32)) as u32);
__init[169] = (((1088915969 as i32)) as u32);
__init[170] = (((1048575 as i32)) as u32);
__init[171] = (((1892712451 as i32)) as u32);
__init[172] = (0 as u32);
__init[173] = (0 as u32);
__init[174] = (0 as u32);
__init[175] = (((1892712451 as i32)) as u32);
__init[176] = (((16 as i32)) as u32);
__init[177] = (0 as u32);
__init[178] = (0 as u32);
__init[179] = (((1881571328 as i32)) as u32);
__init[180] = (((1222872065 as i32)) as u32);
__init[181] = (4294967295 as u32);
__init[182] = (((1088653313 as i32)) as u32);
__init[183] = (((18 as i32)) as u32);
__init[184] = (((1222676738 as i32)) as u32);
__init[185] = (4290773008 as u32);
__init[186] = (((8 as i32)) as u32);
__init[187] = (((1088461057 as i32)) as u32);
__init[188] = (0 as u32);
__init[189] = (((1222681601 as i32)) as u32);
__init[190] = (0 as u32);
__init[191] = (((1223002625 as i32)) as u32);
__init[192] = (0 as u32);
__init[193] = (((1088785153 as i32)) as u32);
__init[194] = (0 as u32);
__init[195] = (((1208796673 as i32)) as u32);
__init[196] = (((68 as i32)) as u32);
__init[197] = (((1074578433 as i32)) as u32);
__init[198] = (((1048576 as i32)) as u32);
__init[199] = (((1074676225 as i32)) as u32);
__init[200] = (0 as u32);
__init[201] = (((1208812033 as i32)) as u32);
__init[202] = (((31 as i32)) as u32);
__init[203] = (((1208926721 as i32)) as u32);
__init[204] = (((30 as i32)) as u32);
__init[205] = (((1074708481 as i32)) as u32);
__init[206] = (((1073743872 as i32)) as u32);
__init[207] = (((1074725377 as i32)) as u32);
__init[208] = (((1348 as i32)) as u32);
__init[209] = (((1074659330 as i32)) as u32);
__init[210] = (((128 as i32)) as u32);
__init[211] = (0 as u32);
__init[212] = (((1074683905 as i32)) as u32);
__init[213] = (((1024 as i32)) as u32);
__init[214] = (((1074660865 as i32)) as u32);
__init[215] = (((1 as i32)) as u32);
__init[216] = (((1208902145 as i32)) as u32);
__init[217] = (0 as u32);
__init[218] = (((1894547461 as i32)) as u32);
__init[219] = (((2 as i32)) as u32);
__init[220] = (0 as u32);
__init[221] = (0 as u32);
__init[222] = (((8 as i32)) as u32);
__init[223] = (((1 as i32)) as u32);
__init[224] = (((1088503809 as i32)) as u32);
__init[225] = (((516 as i32)) as u32);
__init[226] = (((1889337345 as i32)) as u32);
__init[227] = (0 as u32);
__init[228] = (((1222699522 as i32)) as u32);
__init[229] = (0 as u32);
__init[230] = (((2031731 as i32)) as u32);
__init[231] = (((1222775042 as i32)) as u32);
__init[232] = (0 as u32);
__init[233] = (0 as u32);
__init[234] = (((1208730243 as i32)) as u32);
__init[235] = (((516 as i32)) as u32);
__init[236] = (0 as u32);
__init[237] = (0 as u32);
__init[238] = (((1074513154 as i32)) as u32);
__init[239] = (0 as u32);
__init[240] = (0 as u32);
__init[241] = (((1208733697 as i32)) as u32);
__init[242] = (((17825792 as i32)) as u32);
__init[243] = (((1208737794 as i32)) as u32);
__init[244] = (0 as u32);
__init[245] = (0 as u32);
__init[246] = (((1208745985 as i32)) as u32);
__init[247] = (((32 as i32)) as u32);
__init[248] = (((1222881281 as i32)) as u32);
__init[249] = (((3 as i32)) as u32);
__init[250] = (((1222963201 as i32)) as u32);
__init[251] = (((3 as i32)) as u32);
__init[252] = (((1208902145 as i32)) as u32);
__init[253] = (((1 as i32)) as u32);
__init[254] = (((1883635713 as i32)) as u32);
__init[255] = (((44 as i32)) as u32);
__init[256] = (((1088540673 as i32)) as u32);
__init[257] = (0 as u32);
__init[258] = (((1891598339 as i32)) as u32);
__init[259] = (0 as u32);
__init[260] = (0 as u32);
__init[261] = (((160 as i32)) as u32);
__init[262] = (((1883635713 as i32)) as u32);
__init[263] = (((45 as i32)) as u32);
__init[264] = (((1883635716 as i32)) as u32);
__init[265] = (((4 as i32)) as u32);
__init[266] = (0 as u32);
__init[267] = (0 as u32);
__init[268] = (0 as u32);
__init[269] = (((1881571328 as i32)) as u32);
__init[270] = (((1208902145 as i32)) as u32);
__init[271] = (0 as u32);
__init[272] = (((1222881281 as i32)) as u32);
__init[273] = (((3 as i32)) as u32);
__init[274] = (((1222963201 as i32)) as u32);
__init[275] = (((3 as i32)) as u32);
__init[276] = (((1881571328 as i32)) as u32);
__init[277] = (((1074579201 as i32)) as u32);
__init[278] = (((2081669248 as i32)) as u32);
__init[279] = (((1894547461 as i32)) as u32);
__init[280] = (((1 as i32)) as u32);
__init[281] = (0 as u32);
__init[282] = (0 as u32);
__init[283] = (((16 as i32)) as u32);
__init[284] = (((1 as i32)) as u32);
__init[285] = (((1894383617 as i32)) as u32);
__init[286] = (0 as u32);
__init[287] = (((1222699522 as i32)) as u32);
__init[288] = (0 as u32);
__init[289] = (((2031731 as i32)) as u32);
__init[290] = (((1222775042 as i32)) as u32);
__init[291] = (0 as u32);
__init[292] = (((196615 as i32)) as u32);
__init[293] = (((1880326144 as i32)) as u32);
__init[294] = (((1885601793 as i32)) as u32);
__init[295] = (0 as u32);
__init[296] = (((1882161157 as i32)) as u32);
__init[297] = (((65536 as i32)) as u32);
__init[298] = (0 as u32);
__init[299] = (0 as u32);
__init[300] = (0 as u32);
__init[301] = (0 as u32);
__init[302] = (((1088540673 as i32)) as u32);
__init[303] = (0 as u32);
__init[304] = (((1088594433 as i32)) as u32);
__init[305] = (((1 as i32)) as u32);
__init[306] = (((1885601793 as i32)) as u32);
__init[307] = (0 as u32);
__init[308] = (((1222750853 as i32)) as u32);
__init[309] = (((1 as i32)) as u32);
__init[310] = (((16384 as i32)) as u32);
__init[311] = (0 as u32);
__init[312] = (((4 as i32)) as u32);
__init[313] = (((192 as i32)) as u32);
__init[314] = (((1222678529 as i32)) as u32);
__init[315] = (((1 as i32)) as u32);
__init[316] = (((1088569475 as i32)) as u32);
__init[317] = (0 as u32);
__init[318] = (0 as u32);
__init[319] = (0 as u32);
__init[320] = (((1088508549 as i32)) as u32);
__init[321] = (((4656 as i32)) as u32);
__init[322] = (((8 as i32)) as u32);
__init[323] = (((256 as i32)) as u32);
__init[324] = (0 as u32);
__init[325] = (0 as u32);
__init[326] = (((1088686081 as i32)) as u32);
__init[327] = (0 as u32);
__init[328] = (((1222904065 as i32)) as u32);
__init[329] = (0 as u32);
__init[330] = (((1891598339 as i32)) as u32);
__init[331] = (0 as u32);
__init[332] = (0 as u32);
__init[333] = (((274 as i32)) as u32);
__init[334] = (((1881341953 as i32)) as u32);
__init[335] = (0 as u32);
__init[336] = (((1891598339 as i32)) as u32);
__init[337] = (0 as u32);
__init[338] = (0 as u32);
__init[339] = (((27 as i32)) as u32);
__init[340] = (((1894547461 as i32)) as u32);
__init[341] = (((1 as i32)) as u32);
__init[342] = (0 as u32);
__init[343] = (0 as u32);
__init[344] = (0 as u32);
__init[345] = (((1 as i32)) as u32);
__init[346] = (((1883471875 as i32)) as u32);
__init[347] = (((524377 as i32)) as u32);
__init[348] = (0 as u32);
__init[349] = (0 as u32);
__init[350] = (((1882750979 as i32)) as u32);
__init[351] = (((2184 as i32)) as u32);
__init[352] = (0 as u32);
__init[353] = (((2 as i32)) as u32);
__init[354] = (((1890091011 as i32)) as u32);
__init[355] = (((2099332 as i32)) as u32);
__init[356] = (0 as u32);
__init[357] = (0 as u32);
__init[358] = (((1881767942 as i32)) as u32);
__init[359] = (((2098180 as i32)) as u32);
__init[360] = (0 as u32);
__init[361] = (0 as u32);
__init[362] = (((6 as i32)) as u32);
__init[363] = (0 as u32);
__init[364] = (0 as u32);
__init[365] = (((1088595843 as i32)) as u32);
__init[366] = (0 as u32);
__init[367] = (0 as u32);
__init[368] = (((4 as i32)) as u32);
__init[369] = (((1222814722 as i32)) as u32);
__init[370] = (0 as u32);
__init[371] = (0 as u32);
__init[372] = (((1883635713 as i32)) as u32);
__init[373] = (((17 as i32)) as u32);
__init[374] = (((1222705153 as i32)) as u32);
__init[375] = (((9 as i32)) as u32);
__init[376] = (((1883635713 as i32)) as u32);
__init[377] = (((38 as i32)) as u32);
__init[378] = (((1222705153 as i32)) as u32);
__init[379] = (((8 as i32)) as u32);
__init[380] = (((1088487813 as i32)) as u32);
__init[381] = (0 as u32);
__init[382] = (0 as u32);
__init[383] = (((1 as i32)) as u32);
__init[384] = (0 as u32);
__init[385] = (0 as u32);
__init[386] = (((1883635713 as i32)) as u32);
__init[387] = (((37 as i32)) as u32);
__init[388] = (((1883635713 as i32)) as u32);
__init[389] = (((25 as i32)) as u32);
__init[390] = (((1883635713 as i32)) as u32);
__init[391] = (((24 as i32)) as u32);
__init[392] = (((1894383617 as i32)) as u32);
__init[393] = (0 as u32);
__init[394] = (((1894514689 as i32)) as u32);
__init[395] = (((6 as i32)) as u32);
__init[396] = (((1883471875 as i32)) as u32);
__init[397] = (((524377 as i32)) as u32);
__init[398] = (0 as u32);
__init[399] = (0 as u32);
__init[400] = (((1893466114 as i32)) as u32);
__init[401] = (((58017 as i32)) as u32);
__init[402] = (((32769 as i32)) as u32);
__init[403] = (((1889337345 as i32)) as u32);
__init[404] = (0 as u32);
__init[405] = (((1880326144 as i32)) as u32);
__init[406] = (((1885601793 as i32)) as u32);
__init[407] = (((1 as i32)) as u32);
__init[408] = (((1882718215 as i32)) as u32);
__init[409] = (((2098438 as i32)) as u32);
__init[410] = (0 as u32);
__init[411] = (((4 as i32)) as u32);
__init[412] = (0 as u32);
__init[413] = (0 as u32);
__init[414] = (0 as u32);
__init[415] = (((4 as i32)) as u32);
__init[416] = (((1883078661 as i32)) as u32);
__init[417] = (0 as u32);
__init[418] = (0 as u32);
__init[419] = (((1 as i32)) as u32);
__init[420] = (((1 as i32)) as u32);
__init[421] = (((1 as i32)) as u32);
__init[422] = (((1888649216 as i32)) as u32);
__init[423] = (((1891598339 as i32)) as u32);
__init[424] = (0 as u32);
__init[425] = (0 as u32);
__init[426] = (((40 as i32)) as u32);
__init[427] = (((1891926022 as i32)) as u32);
__init[428] = (0 as u32);
__init[429] = (0 as u32);
__init[430] = (0 as u32);
__init[431] = (0 as u32);
__init[432] = (((1 as i32)) as u32);
__init[433] = (((2 as i32)) as u32);
__init[434] = (((1880096769 as i32)) as u32);
__init[435] = (0 as u32);
__init[436] = (((1891794947 as i32)) as u32);
__init[437] = (3221283499 as u32);
__init[438] = (0 as u32);
__init[439] = (0 as u32);
__init[440] = (((1881341953 as i32)) as u32);
__init[441] = (0 as u32);
__init[442] = (((1894318081 as i32)) as u32);
__init[443] = (0 as u32);
__init[444] = (((1891401734 as i32)) as u32);
__init[445] = (((16 as i32)) as u32);
__init[446] = (0 as u32);
__init[447] = (0 as u32);
__init[448] = (((1 as i32)) as u32);
__init[449] = (4294967295 as u32);
__init[450] = (((1 as i32)) as u32);
__init[451] = (((1886617609 as i32)) as u32);
__init[452] = (((536870916 as i32)) as u32);
__init[453] = (0 as u32);
__init[454] = (0 as u32);
__init[455] = (0 as u32);
__init[456] = (0 as u32);
__init[457] = (0 as u32);
__init[458] = (0 as u32);
__init[459] = (0 as u32);
__init[460] = (0 as u32);
__init[461] = (((1886617609 as i32)) as u32);
__init[462] = (3758096388 as u32);
__init[463] = (0 as u32);
__init[464] = (0 as u32);
__init[465] = (0 as u32);
__init[466] = (0 as u32);
__init[467] = (0 as u32);
__init[468] = (0 as u32);
__init[469] = (0 as u32);
__init[470] = (0 as u32);
__init[471] = (((1890910209 as i32)) as u32);
__init[472] = (((1 as i32)) as u32);
__init[473] = (((1088915969 as i32)) as u32);
__init[474] = (((1048575 as i32)) as u32);
__init[475] = (((1881571328 as i32)) as u32);
__init[476] = (((1074660865 as i32)) as u32);
__init[477] = (((1 as i32)) as u32);
__init[478] = (((1886257156 as i32)) as u32);
__init[479] = (0 as u32);
__init[480] = (0 as u32);
__init[481] = (((24 as i32)) as u32);
__init[482] = (((1 as i32)) as u32);
__init[483] = (((1088503809 as i32)) as u32);
__init[484] = (((131072 as i32)) as u32);
__init[485] = (((1088915969 as i32)) as u32);
__init[486] = (((32505856 as i32)) as u32);
__init[487] = (((1881571328 as i32)) as u32);
__init[488] = (((1222872065 as i32)) as u32);
__init[489] = (4294967295 as u32);
__init[490] = (((1208812033 as i32)) as u32);
__init[491] = (((31 as i32)) as u32);
__init[492] = (((1208926721 as i32)) as u32);
__init[493] = (((30 as i32)) as u32);
__init[494] = (((1223000065 as i32)) as u32);
__init[495] = (0 as u32);
__init[496] = (((1088594433 as i32)) as u32);
__init[497] = (((1 as i32)) as u32);
__init[498] = (((1885601793 as i32)) as u32);
__init[499] = (((1 as i32)) as u32);
__init[500] = (((1223132161 as i32)) as u32);
__init[501] = (((2177 as i32)) as u32);
__init[502] = (((1088811009 as i32)) as u32);
__init[503] = (((3078 as i32)) as u32);
__init[504] = (((1223135233 as i32)) as u32);
__init[505] = (((1 as i32)) as u32);
__init[506] = (((1223136769 as i32)) as u32);
__init[507] = (((5 as i32)) as u32);
__init[508] = (((1223002369 as i32)) as u32);
__init[509] = (((1 as i32)) as u32);
__init[510] = (((1088936961 as i32)) as u32);
__init[511] = (((48 as i32)) as u32);
__init[512] = (((1223154945 as i32)) as u32);
__init[513] = (((2 as i32)) as u32);
__init[514] = (((1088925697 as i32)) as u32);
__init[515] = (((3 as i32)) as u32);
__init[516] = (((1223145218 as i32)) as u32);
__init[517] = (((16564431 as i32)) as u32);
__init[518] = (0 as u32);
__init[519] = (((1088928131 as i32)) as u32);
__init[520] = (((1 as i32)) as u32);
__init[521] = (((1 as i32)) as u32);
__init[522] = (((1 as i32)) as u32);
__init[523] = (((1890615299 as i32)) as u32);
__init[524] = (((11927552 as i32)) as u32);
__init[525] = (0 as u32);
__init[526] = (0 as u32);
__init[527] = (((1890615299 as i32)) as u32);
__init[528] = (((20316168 as i32)) as u32);
__init[529] = (0 as u32);
__init[530] = (0 as u32);
__init[531] = (((1890582539 as i32)) as u32);
__init[532] = (((12320768 as i32)) as u32);
__init[533] = (0 as u32);
__init[534] = (0 as u32);
__init[535] = (0 as u32);
__init[536] = (0 as u32);
__init[537] = (0 as u32);
__init[538] = (0 as u32);
__init[539] = (0 as u32);
__init[540] = (0 as u32);
__init[541] = (0 as u32);
__init[542] = (0 as u32);
__init[543] = (((1890582535 as i32)) as u32);
__init[544] = (((12320768 as i32)) as u32);
__init[545] = (((1 as i32)) as u32);
__init[546] = (0 as u32);
__init[547] = (((262144 as i32)) as u32);
__init[548] = (0 as u32);
__init[549] = (((262144 as i32)) as u32);
__init[550] = (0 as u32);
__init[551] = (((1890582535 as i32)) as u32);
__init[552] = (((12320768 as i32)) as u32);
__init[553] = (((2 as i32)) as u32);
__init[554] = (0 as u32);
__init[555] = (0 as u32);
__init[556] = (0 as u32);
__init[557] = (0 as u32);
__init[558] = (0 as u32);
__init[559] = (((1223143814 as i32)) as u32);
__init[560] = (((1 as i32)) as u32);
__init[561] = (0 as u32);
__init[562] = (((1 as i32)) as u32);
__init[563] = (0 as u32);
__init[564] = (((1 as i32)) as u32);
__init[565] = (0 as u32);
__init[566] = (((1890779140 as i32)) as u32);
__init[567] = (0 as u32);
__init[568] = (((1 as i32)) as u32);
__init[569] = (((1 as i32)) as u32);
__init[570] = (((1 as i32)) as u32);
__init[571] = (((1208902145 as i32)) as u32);
__init[572] = (((1 as i32)) as u32);
__init } };
    pub static critical_pkt_fixups: [adreno_critical_fixup; 44] = unsafe { { let mut __init: [adreno_critical_fixup; 44] = core::mem::zeroed();
__init[0].lo_offset = (((132 as i32)) as u32);
__init[0].hi_offset = (((133 as i32)) as u32);
__init[0].buffer = (2 as i32);
__init[0].mem_offset = (0 as u64);
__init[1].lo_offset = (((136 as i32)) as u32);
__init[1].hi_offset = (((137 as i32)) as u32);
__init[1].buffer = (2 as i32);
__init[1].mem_offset = (((1 as i32)) as u64);
__init[2].lo_offset = (((154 as i32)) as u32);
__init[2].hi_offset = (((155 as i32)) as u32);
__init[2].buffer = (2 as i32);
__init[2].mem_offset = (((256 as i32)) as u64);
__init[3].lo_offset = (((159 as i32)) as u32);
__init[3].hi_offset = (((160 as i32)) as u32);
__init[3].buffer = (2 as i32);
__init[3].mem_offset = (((260 as i32)) as u64);
__init[4].lo_offset = (((173 as i32)) as u32);
__init[4].hi_offset = (((174 as i32)) as u32);
__init[4].buffer = (2 as i32);
__init[4].mem_offset = (((512 as i32)) as u64);
__init[5].lo_offset = (((177 as i32)) as u32);
__init[5].hi_offset = (((178 as i32)) as u32);
__init[5].buffer = (2 as i32);
__init[5].mem_offset = (((768 as i32)) as u64);
__init[6].lo_offset = (((236 as i32)) as u32);
__init[6].hi_offset = (((237 as i32)) as u32);
__init[6].buffer = (0 as i32);
__init[6].mem_offset = (0 as u64);
__init[7].lo_offset = (((244 as i32)) as u32);
__init[7].hi_offset = (((245 as i32)) as u32);
__init[7].buffer = (0 as i32);
__init[7].mem_offset = (((64 as i32)) as u64);
__init[8].lo_offset = (((259 as i32)) as u32);
__init[8].hi_offset = (((260 as i32)) as u32);
__init[8].buffer = (3 as i32);
__init[8].mem_offset = (0 as u64);
__init[9].lo_offset = (((266 as i32)) as u32);
__init[9].hi_offset = (((267 as i32)) as u32);
__init[9].buffer = (2 as i32);
__init[9].mem_offset = (((264 as i32)) as u64);
__init[10].lo_offset = (((298 as i32)) as u32);
__init[10].hi_offset = (((299 as i32)) as u32);
__init[10].buffer = (0 as i32);
__init[10].mem_offset = (((64 as i32)) as u64);
__init[11].lo_offset = (((300 as i32)) as u32);
__init[11].hi_offset = (((301 as i32)) as u32);
__init[11].buffer = (2 as i32);
__init[11].mem_offset = (((128 as i32)) as u64);
__init[12].lo_offset = (((331 as i32)) as u32);
__init[12].hi_offset = (((332 as i32)) as u32);
__init[12].buffer = (3 as i32);
__init[12].mem_offset = (((672 as i32)) as u64);
__init[13].lo_offset = (((337 as i32)) as u32);
__init[13].hi_offset = (((338 as i32)) as u32);
__init[13].buffer = (3 as i32);
__init[13].mem_offset = (((1792 as i32)) as u64);
__init[14].lo_offset = (((348 as i32)) as u32);
__init[14].hi_offset = (((349 as i32)) as u32);
__init[14].buffer = (3 as i32);
__init[14].mem_offset = (((2336 as i32)) as u64);
__init[15].lo_offset = (((356 as i32)) as u32);
__init[15].hi_offset = (((357 as i32)) as u32);
__init[15].buffer = (1 as i32);
__init[15].mem_offset = (((140 as i32)) as u64);
__init[16].lo_offset = (((360 as i32)) as u32);
__init[16].hi_offset = (((361 as i32)) as u32);
__init[16].buffer = (1 as i32);
__init[16].mem_offset = (((128 as i32)) as u64);
__init[17].lo_offset = (((363 as i32)) as u32);
__init[17].hi_offset = (((364 as i32)) as u32);
__init[17].buffer = (1 as i32);
__init[17].mem_offset = (((140 as i32)) as u64);
__init[18].lo_offset = (((366 as i32)) as u32);
__init[18].hi_offset = (((367 as i32)) as u32);
__init[18].buffer = (0 as i32);
__init[18].mem_offset = (((256 as i32)) as u64);
__init[19].lo_offset = (((370 as i32)) as u32);
__init[19].hi_offset = (((371 as i32)) as u32);
__init[19].buffer = (0 as i32);
__init[19].mem_offset = (((288 as i32)) as u64);
__init[20].lo_offset = (((381 as i32)) as u32);
__init[20].hi_offset = (((382 as i32)) as u32);
__init[20].buffer = (1 as i32);
__init[20].mem_offset = (((1152 as i32)) as u64);
__init[21].lo_offset = (((384 as i32)) as u32);
__init[21].hi_offset = (((385 as i32)) as u32);
__init[21].buffer = (1 as i32);
__init[21].mem_offset = (((1024 as i32)) as u64);
__init[22].lo_offset = (((398 as i32)) as u32);
__init[22].hi_offset = (((399 as i32)) as u32);
__init[22].buffer = (3 as i32);
__init[22].mem_offset = (((2336 as i32)) as u64);
__init[23].lo_offset = (((413 as i32)) as u32);
__init[23].hi_offset = (((414 as i32)) as u32);
__init[23].buffer = (1 as i32);
__init[23].mem_offset = (((128 as i32)) as u64);
__init[24].lo_offset = (((417 as i32)) as u32);
__init[24].hi_offset = (((418 as i32)) as u32);
__init[24].buffer = (1 as i32);
__init[24].mem_offset = (((768 as i32)) as u64);
__init[25].lo_offset = (((424 as i32)) as u32);
__init[25].hi_offset = (((425 as i32)) as u32);
__init[25].buffer = (3 as i32);
__init[25].mem_offset = (((2176 as i32)) as u64);
__init[26].lo_offset = (((428 as i32)) as u32);
__init[26].hi_offset = (((429 as i32)) as u32);
__init[26].buffer = (1 as i32);
__init[26].mem_offset = (((768 as i32)) as u64);
__init[27].lo_offset = (((430 as i32)) as u32);
__init[27].hi_offset = (((431 as i32)) as u32);
__init[27].buffer = (1 as i32);
__init[27].mem_offset = (((768 as i32)) as u64);
__init[28].lo_offset = (((438 as i32)) as u32);
__init[28].hi_offset = (((439 as i32)) as u32);
__init[28].buffer = (1 as i32);
__init[28].mem_offset = (((768 as i32)) as u64);
__init[29].lo_offset = (((446 as i32)) as u32);
__init[29].hi_offset = (((447 as i32)) as u32);
__init[29].buffer = (1 as i32);
__init[29].mem_offset = (((768 as i32)) as u64);
__init[30].lo_offset = (((453 as i32)) as u32);
__init[30].hi_offset = (((454 as i32)) as u32);
__init[30].buffer = (1 as i32);
__init[30].mem_offset = (((800 as i32)) as u64);
__init[31].lo_offset = (((455 as i32)) as u32);
__init[31].hi_offset = (((456 as i32)) as u32);
__init[31].buffer = (1 as i32);
__init[31].mem_offset = (((768 as i32)) as u64);
__init[32].lo_offset = (((457 as i32)) as u32);
__init[32].hi_offset = (((458 as i32)) as u32);
__init[32].buffer = (1 as i32);
__init[32].mem_offset = (((772 as i32)) as u64);
__init[33].lo_offset = (((459 as i32)) as u32);
__init[33].hi_offset = (((460 as i32)) as u32);
__init[33].buffer = (1 as i32);
__init[33].mem_offset = (((776 as i32)) as u64);
__init[34].lo_offset = (((463 as i32)) as u32);
__init[34].hi_offset = (((464 as i32)) as u32);
__init[34].buffer = (1 as i32);
__init[34].mem_offset = (((800 as i32)) as u64);
__init[35].lo_offset = (((465 as i32)) as u32);
__init[35].hi_offset = (((466 as i32)) as u32);
__init[35].buffer = (1 as i32);
__init[35].mem_offset = (((768 as i32)) as u64);
__init[36].lo_offset = (((467 as i32)) as u32);
__init[36].hi_offset = (((468 as i32)) as u32);
__init[36].buffer = (1 as i32);
__init[36].mem_offset = (((772 as i32)) as u64);
__init[37].lo_offset = (((469 as i32)) as u32);
__init[37].hi_offset = (((470 as i32)) as u32);
__init[37].buffer = (1 as i32);
__init[37].mem_offset = (((776 as i32)) as u64);
__init[38].lo_offset = (((525 as i32)) as u32);
__init[38].hi_offset = (((526 as i32)) as u32);
__init[38].buffer = (1 as i32);
__init[38].mem_offset = (((352 as i32)) as u64);
__init[39].lo_offset = (((529 as i32)) as u32);
__init[39].hi_offset = (((530 as i32)) as u32);
__init[39].buffer = (1 as i32);
__init[39].mem_offset = (((257 as i32)) as u64);
__init[40].lo_offset = (((535 as i32)) as u32);
__init[40].hi_offset = (((536 as i32)) as u32);
__init[40].buffer = (1 as i32);
__init[40].mem_offset = (((320 as i32)) as u64);
__init[41].lo_offset = (((539 as i32)) as u32);
__init[41].hi_offset = (((540 as i32)) as u32);
__init[41].buffer = (0 as i32);
__init[41].mem_offset = (((2048 as i32)) as u64);
__init[42].lo_offset = (((555 as i32)) as u32);
__init[42].hi_offset = (((556 as i32)) as u32);
__init[42].buffer = (1 as i32);
__init[42].mem_offset = (((320 as i32)) as u64);
__init[43].lo_offset = (((557 as i32)) as u32);
__init[43].hi_offset = (((558 as i32)) as u32);
__init[43].buffer = (0 as i32);
__init[43].mem_offset = (((2048 as i32)) as u64);
__init } };
    pub static mut _a5xx_critical_pkts_mem01: [u32; 152] = unsafe { { let mut __init: [u32; 152] = core::mem::zeroed();
__init[0] = (3201092813 as u32);
__init[1] = (0 as u32);
__init[2] = (((1053609165 as i32)) as u32);
__init[3] = (0 as u32);
__init[4] = (((1053609165 as i32)) as u32);
__init[5] = (((1053609165 as i32)) as u32);
__init[6] = (3201092813 as u32);
__init[7] = (0 as u32);
__init[8] = (3201092813 as u32);
__init[9] = (((1053609165 as i32)) as u32);
__init[10] = (((1053609165 as i32)) as u32);
__init[11] = (0 as u32);
__init[12] = (3201092813 as u32);
__init[13] = (0 as u32);
__init[14] = (((1053609165 as i32)) as u32);
__init[15] = (0 as u32);
__init[16] = (((1053609165 as i32)) as u32);
__init[17] = (3201092813 as u32);
__init[18] = (3201092813 as u32);
__init[19] = (0 as u32);
__init[20] = (3201092813 as u32);
__init[21] = (3201092813 as u32);
__init[22] = (((1053609165 as i32)) as u32);
__init[23] = (0 as u32);
__init[24] = (((1053609165 as i32)) as u32);
__init[25] = (0 as u32);
__init[26] = (((1053609165 as i32)) as u32);
__init[27] = (0 as u32);
__init[28] = (((1053609165 as i32)) as u32);
__init[29] = (0 as u32);
__init[30] = (0 as u32);
__init[31] = (0 as u32);
__init[32] = (((262147 as i32)) as u32);
__init[33] = (((589829 as i32)) as u32);
__init[34] = (((720906 as i32)) as u32);
__init[35] = (0 as u32);
__init[36] = (0 as u32);
__init[37] = (0 as u32);
__init[38] = (0 as u32);
__init[39] = (0 as u32);
__init[40] = (((3 as i32)) as u32);
__init[41] = (((1 as i32)) as u32);
__init[42] = (((6 as i32)) as u32);
__init[43] = (0 as u32);
__init[44] = (0 as u32);
__init[45] = (0 as u32);
__init[46] = (0 as u32);
__init[47] = (0 as u32);
__init[48] = (((3 as i32)) as u32);
__init[49] = (((1 as i32)) as u32);
__init[50] = (((3 as i32)) as u32);
__init[51] = (0 as u32);
__init[52] = (0 as u32);
__init[53] = (0 as u32);
__init[54] = (0 as u32);
__init[55] = (0 as u32);
__init[56] = (0 as u32);
__init[57] = (0 as u32);
__init[58] = (0 as u32);
__init[59] = (0 as u32);
__init[60] = (0 as u32);
__init[61] = (0 as u32);
__init[62] = (0 as u32);
__init[63] = (0 as u32);
__init[64] = (((1 as i32)) as u32);
__init[65] = (0 as u32);
__init[66] = (0 as u32);
__init[67] = (0 as u32);
__init[68] = (0 as u32);
__init[69] = (0 as u32);
__init[70] = (0 as u32);
__init[71] = (0 as u32);
__init[72] = (0 as u32);
__init[73] = (0 as u32);
__init[74] = (0 as u32);
__init[75] = (0 as u32);
__init[76] = (0 as u32);
__init[77] = (0 as u32);
__init[78] = (0 as u32);
__init[79] = (0 as u32);
__init[80] = (((1056293519 as i32)) as u32);
__init[81] = (((1053944709 as i32)) as u32);
__init[82] = (((1046562734 as i32)) as u32);
__init[83] = (((1065353216 as i32)) as u32);
__init[84] = (((1049918177 as i32)) as u32);
__init[85] = (((1046562734 as i32)) as u32);
__init[86] = (((1028443341 as i32)) as u32);
__init[87] = (((1065353216 as i32)) as u32);
__init[88] = (0 as u32);
__init[89] = (((542457858 as i32)) as u32);
__init[90] = (((1065353216 as i32)) as u32);
__init[91] = (((541343747 as i32)) as u32);
__init[92] = (((207 as i32)) as u32);
__init[93] = (((537151748 as i32)) as u32);
__init[94] = (0 as u32);
__init[95] = (((512 as i32)) as u32);
__init[96] = (((327681 as i32)) as u32);
__init[97] = (((1110441985 as i32)) as u32);
__init[98] = (((2 as i32)) as u32);
__init[99] = (((538263557 as i32)) as u32);
__init[100] = (((32 as i32)) as u32);
__init[101] = (((539246598 as i32)) as u32);
__init[102] = (0 as u32);
__init[103] = (0 as u32);
__init[104] = (((270532609 as i32)) as u32);
__init[105] = (((1179648007 as i32)) as u32);
__init[106] = (((537067524 as i32)) as u32);
__init[107] = (((1188036612 as i32)) as u32);
__init[108] = (0 as u32);
__init[109] = (((542457864 as i32)) as u32);
__init[110] = (((458753 as i32)) as u32);
__init[111] = (((1635977222 as i32)) as u32);
__init[112] = (((397344 as i32)) as u32);
__init[113] = (((1635811329 as i32)) as u32);
__init[114] = (((262144 as i32)) as u32);
__init[115] = (((1110968320 as i32)) as u32);
__init[116] = (((65536 as i32)) as u32);
__init[117] = (((1110968320 as i32)) as u32);
__init[118] = (((537133056 as i32)) as u32);
__init[119] = (((1188562944 as i32)) as u32);
__init[120] = (0 as u32);
__init[121] = (((538263559 as i32)) as u32);
__init[122] = (((537001984 as i32)) as u32);
__init[123] = (((1190658048 as i32)) as u32);
__init[124] = (((7 as i32)) as u32);
__init[125] = (((538263553 as i32)) as u32);
__init[126] = (0 as u32);
__init[127] = (((512 as i32)) as u32);
__init[128] = (((1610809345 as i32)) as u32);
__init[129] = (((1133510660 as i32)) as u32);
__init[130] = (((1610809345 as i32)) as u32);
__init[131] = (((1133510657 as i32)) as u32);
__init[132] = (0 as u32);
__init[133] = (((1024 as i32)) as u32);
__init[134] = (((79360 as i32)) as u32);
__init[135] = (3336699908 as u32);
__init[136] = (((1074003971 as i32)) as u32);
__init[137] = (((1343750404 as i32)) as u32);
__init[138] = (((1074135043 as i32)) as u32);
__init[139] = (((1075316739 as i32)) as u32);
__init[140] = (((3 as i32)) as u32);
__init[141] = (((537149446 as i32)) as u32);
__init[142] = (0 as u32);
__init[143] = (((1280 as i32)) as u32);
__init[144] = (((13833 as i32)) as u32);
__init[145] = (3341156865 as u32);
__init[146] = (0 as u32);
__init[147] = (((50331648 as i32)) as u32);
__init[148] = (0 as u32);
__init[149] = (0 as u32);
__init[150] = (0 as u32);
__init[151] = (0 as u32);
__init } };
    pub static mut _a5xx_critical_pkts_mem02: [u32; 48] = unsafe { { let mut __init: [u32; 48] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((50331648 as i32)) as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init[8] = (0 as u32);
__init[9] = (0 as u32);
__init[10] = (0 as u32);
__init[11] = (0 as u32);
__init[12] = (0 as u32);
__init[13] = (0 as u32);
__init[14] = (0 as u32);
__init[15] = (0 as u32);
__init[16] = (0 as u32);
__init[17] = (0 as u32);
__init[18] = (0 as u32);
__init[19] = (0 as u32);
__init[20] = (0 as u32);
__init[21] = (0 as u32);
__init[22] = (0 as u32);
__init[23] = (0 as u32);
__init[24] = (0 as u32);
__init[25] = (0 as u32);
__init[26] = (0 as u32);
__init[27] = (0 as u32);
__init[28] = (0 as u32);
__init[29] = (0 as u32);
__init[30] = (0 as u32);
__init[31] = (0 as u32);
__init[32] = (((12 as i32)) as u32);
__init[33] = (0 as u32);
__init[34] = (0 as u32);
__init[35] = (0 as u32);
__init[36] = (0 as u32);
__init[37] = (0 as u32);
__init[38] = (0 as u32);
__init[39] = (0 as u32);
__init[40] = (2328881139 as u32);
__init[41] = (0 as u32);
__init[42] = (0 as u32);
__init[43] = (0 as u32);
__init[44] = (0 as u32);
__init[45] = (0 as u32);
__init[46] = (0 as u32);
__init[47] = (0 as u32);
__init } };
    pub static mut _a5xx_critical_pkts_mem03: [u32; 673] = unsafe { { let mut __init: [u32; 673] = core::mem::zeroed();
__init[0] = (((1883471875 as i32)) as u32);
__init[1] = (((524346 as i32)) as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (((1890615299 as i32)) as u32);
__init[5] = (((6422528 as i32)) as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init[8] = (((1088591873 as i32)) as u32);
__init[9] = (((65535 as i32)) as u32);
__init[10] = (((1222811649 as i32)) as u32);
__init[11] = (((255 as i32)) as u32);
__init[12] = (((1088684421 as i32)) as u32);
__init[13] = (((16579836 as i32)) as u32);
__init[14] = (((64764 as i32)) as u32);
__init[15] = (((64764 as i32)) as u32);
__init[16] = (((252 as i32)) as u32);
__init[17] = (0 as u32);
__init[18] = (((1222872833 as i32)) as u32);
__init[19] = (0 as u32);
__init[20] = (((1223000065 as i32)) as u32);
__init[21] = (((16 as i32)) as u32);
__init[22] = (((1088421889 as i32)) as u32);
__init[23] = (((128 as i32)) as u32);
__init[24] = (((1088460163 as i32)) as u32);
__init[25] = (0 as u32);
__init[26] = (0 as u32);
__init[27] = (0 as u32);
__init[28] = (((1088458753 as i32)) as u32);
__init[29] = (((16 as i32)) as u32);
__init[30] = (((1088465410 as i32)) as u32);
__init[31] = (0 as u32);
__init[32] = (((2031731 as i32)) as u32);
__init[33] = (((1222643846 as i32)) as u32);
__init[34] = (((1114112000 as i32)) as u32);
__init[35] = (((1114112000 as i32)) as u32);
__init[36] = (((1098907648 as i32)) as u32);
__init[37] = (3246391296 as u32);
__init[38] = (((1056964320 as i32)) as u32);
__init[39] = (((1056964320 as i32)) as u32);
__init[40] = (((1088473602 as i32)) as u32);
__init[41] = (0 as u32);
__init[42] = (((2031731 as i32)) as u32);
__init[43] = (((1088423425 as i32)) as u32);
__init[44] = (((523775 as i32)) as u32);
__init[45] = (((1088881665 as i32)) as u32);
__init[46] = (0 as u32);
__init[47] = (((1223099649 as i32)) as u32);
__init[48] = (((4 as i32)) as u32);
__init[49] = (((1222722049 as i32)) as u32);
__init[50] = (0 as u32);
__init[51] = (((1088504577 as i32)) as u32);
__init[52] = (((4 as i32)) as u32);
__init[53] = (((1088915075 as i32)) as u32);
__init[54] = (4244438268 as u32);
__init[55] = (4244438268 as u32);
__init[56] = (4244438268 as u32);
__init[57] = (((1222681089 as i32)) as u32);
__init[58] = (0 as u32);
__init[59] = (((1088463617 as i32)) as u32);
__init[60] = (((4 as i32)) as u32);
__init[61] = (((1222721793 as i32)) as u32);
__init[62] = (((49289 as i32)) as u32);
__init[63] = (((1088462849 as i32)) as u32);
__init[64] = (((9 as i32)) as u32);
__init[65] = (((1088585729 as i32)) as u32);
__init[66] = (((65540 as i32)) as u32);
__init[67] = (((1088652289 as i32)) as u32);
__init[68] = (((1028 as i32)) as u32);
__init[69] = (((1088914689 as i32)) as u32);
__init[70] = (((63 as i32)) as u32);
__init[71] = (((1223021313 as i32)) as u32);
__init[72] = (((48 as i32)) as u32);
__init[73] = (((1223019265 as i32)) as u32);
__init[74] = (((256 as i32)) as u32);
__init[75] = (((1088801281 as i32)) as u32);
__init[76] = (((2072449 as i32)) as u32);
__init[77] = (((1088505345 as i32)) as u32);
__init[78] = (((1 as i32)) as u32);
__init[79] = (((1088654849 as i32)) as u32);
__init[80] = (0 as u32);
__init[81] = (((1088588289 as i32)) as u32);
__init[82] = (0 as u32);
__init[83] = (((1222748417 as i32)) as u32);
__init[84] = (4294902016 as u32);
__init[85] = (((1088801025 as i32)) as u32);
__init[86] = (((256 as i32)) as u32);
__init[87] = (((1088906241 as i32)) as u32);
__init[88] = (0 as u32);
__init[89] = (((1222677505 as i32)) as u32);
__init[90] = (0 as u32);
__init[91] = (((1088532481 as i32)) as u32);
__init[92] = (0 as u32);
__init[93] = (((1222750465 as i32)) as u32);
__init[94] = (0 as u32);
__init[95] = (((1222901761 as i32)) as u32);
__init[96] = (((1 as i32)) as u32);
__init[97] = (((1222904324 as i32)) as u32);
__init[98] = (0 as u32);
__init[99] = (0 as u32);
__init[100] = (((120 as i32)) as u32);
__init[101] = (((8 as i32)) as u32);
__init[102] = (((1088719362 as i32)) as u32);
__init[103] = (3329228800 as u32);
__init[104] = (((1 as i32)) as u32);
__init[105] = (((1222953473 as i32)) as u32);
__init[106] = (((15 as i32)) as u32);
__init[107] = (((1222705153 as i32)) as u32);
__init[108] = (((8 as i32)) as u32);
__init[109] = (((1222680833 as i32)) as u32);
__init[110] = (((4 as i32)) as u32);
__init[111] = (((1088487813 as i32)) as u32);
__init[112] = (0 as u32);
__init[113] = (0 as u32);
__init[114] = (((1 as i32)) as u32);
__init[115] = (0 as u32);
__init[116] = (0 as u32);
__init[117] = (((1882750979 as i32)) as u32);
__init[118] = (((2099332 as i32)) as u32);
__init[119] = (((1 as i32)) as u32);
__init[120] = (((3 as i32)) as u32);
__init[121] = (((1882718215 as i32)) as u32);
__init[122] = (((2098180 as i32)) as u32);
__init[123] = (((1 as i32)) as u32);
__init[124] = (((3 as i32)) as u32);
__init[125] = (0 as u32);
__init[126] = (0 as u32);
__init[127] = (0 as u32);
__init[128] = (((6 as i32)) as u32);
__init[129] = (((1883635716 as i32)) as u32);
__init[130] = (((4 as i32)) as u32);
__init[131] = (0 as u32);
__init[132] = (0 as u32);
__init[133] = (((1 as i32)) as u32);
__init[134] = (((1881571328 as i32)) as u32);
__init[135] = (((1890091011 as i32)) as u32);
__init[136] = (((2099332 as i32)) as u32);
__init[137] = (0 as u32);
__init[138] = (0 as u32);
__init[139] = (((1883635716 as i32)) as u32);
__init[140] = (((4 as i32)) as u32);
__init[141] = (0 as u32);
__init[142] = (0 as u32);
__init[143] = (((1 as i32)) as u32);
__init[144] = (((1881571328 as i32)) as u32);
__init[145] = (((1881767942 as i32)) as u32);
__init[146] = (((2098180 as i32)) as u32);
__init[147] = (0 as u32);
__init[148] = (0 as u32);
__init[149] = (((6 as i32)) as u32);
__init[150] = (0 as u32);
__init[151] = (0 as u32);
__init[152] = (((1088686081 as i32)) as u32);
__init[153] = (((13 as i32)) as u32);
__init[154] = (((1222904065 as i32)) as u32);
__init[155] = (0 as u32);
__init[156] = (((1882750979 as i32)) as u32);
__init[157] = (((2099332 as i32)) as u32);
__init[158] = (((1 as i32)) as u32);
__init[159] = (((3 as i32)) as u32);
__init[160] = (0 as u32);
__init[161] = (0 as u32);
__init[162] = (0 as u32);
__init[163] = (0 as u32);
__init[164] = (0 as u32);
__init[165] = (0 as u32);
__init[166] = (0 as u32);
__init[167] = (0 as u32);
__init[168] = (((1223132161 as i32)) as u32);
__init[169] = (((2177 as i32)) as u32);
__init[170] = (((1088798721 as i32)) as u32);
__init[171] = (((262174 as i32)) as u32);
__init[172] = (((1883471875 as i32)) as u32);
__init[173] = (((58 as i32)) as u32);
__init[174] = (0 as u32);
__init[175] = (0 as u32);
__init[176] = (((1890582563 as i32)) as u32);
__init[177] = (((6291456 as i32)) as u32);
__init[178] = (0 as u32);
__init[179] = (0 as u32);
__init[180] = (0 as u32);
__init[181] = (((50331648 as i32)) as u32);
__init[182] = (0 as u32);
__init[183] = (0 as u32);
__init[184] = (0 as u32);
__init[185] = (0 as u32);
__init[186] = (0 as u32);
__init[187] = (0 as u32);
__init[188] = (0 as u32);
__init[189] = (0 as u32);
__init[190] = (0 as u32);
__init[191] = (0 as u32);
__init[192] = (0 as u32);
__init[193] = (0 as u32);
__init[194] = (0 as u32);
__init[195] = (0 as u32);
__init[196] = (0 as u32);
__init[197] = (0 as u32);
__init[198] = (0 as u32);
__init[199] = (0 as u32);
__init[200] = (0 as u32);
__init[201] = (0 as u32);
__init[202] = (0 as u32);
__init[203] = (0 as u32);
__init[204] = (0 as u32);
__init[205] = (0 as u32);
__init[206] = (0 as u32);
__init[207] = (0 as u32);
__init[208] = (0 as u32);
__init[209] = (0 as u32);
__init[210] = (0 as u32);
__init[211] = (0 as u32);
__init[212] = (((1088459521 as i32)) as u32);
__init[213] = (0 as u32);
__init[214] = (((1088654593 as i32)) as u32);
__init[215] = (0 as u32);
__init[216] = (((1088591873 as i32)) as u32);
__init[217] = (((65535 as i32)) as u32);
__init[218] = (((1222803969 as i32)) as u32);
__init[219] = (3941264106 as u32);
__init[220] = (((1088590852 as i32)) as u32);
__init[221] = (4294967295 as u32);
__init[222] = (4294967295 as u32);
__init[223] = (4294967295 as u32);
__init[224] = (4294967295 as u32);
__init[225] = (((1088805633 as i32)) as u32);
__init[226] = (0 as u32);
__init[227] = (((1222723329 as i32)) as u32);
__init[228] = (((15 as i32)) as u32);
__init[229] = (((1890582563 as i32)) as u32);
__init[230] = (((7340032 as i32)) as u32);
__init[231] = (0 as u32);
__init[232] = (0 as u32);
__init[233] = (((15360 as i32)) as u32);
__init[234] = (((541065216 as i32)) as u32);
__init[235] = (0 as u32);
__init[236] = (((541065217 as i32)) as u32);
__init[237] = (0 as u32);
__init[238] = (((541065218 as i32)) as u32);
__init[239] = (((15360 as i32)) as u32);
__init[240] = (((541065219 as i32)) as u32);
__init[241] = (0 as u32);
__init[242] = (((50331648 as i32)) as u32);
__init[243] = (0 as u32);
__init[244] = (0 as u32);
__init[245] = (0 as u32);
__init[246] = (0 as u32);
__init[247] = (0 as u32);
__init[248] = (0 as u32);
__init[249] = (0 as u32);
__init[250] = (0 as u32);
__init[251] = (0 as u32);
__init[252] = (0 as u32);
__init[253] = (0 as u32);
__init[254] = (0 as u32);
__init[255] = (0 as u32);
__init[256] = (0 as u32);
__init[257] = (0 as u32);
__init[258] = (0 as u32);
__init[259] = (0 as u32);
__init[260] = (0 as u32);
__init[261] = (0 as u32);
__init[262] = (0 as u32);
__init[263] = (0 as u32);
__init[264] = (0 as u32);
__init[265] = (((1222811649 as i32)) as u32);
__init[266] = (((255 as i32)) as u32);
__init[267] = (((1088684421 as i32)) as u32);
__init[268] = (((16579836 as i32)) as u32);
__init[269] = (((64764 as i32)) as u32);
__init[270] = (((64764 as i32)) as u32);
__init[271] = (((252 as i32)) as u32);
__init[272] = (0 as u32);
__init[273] = (((1222872833 as i32)) as u32);
__init[274] = (0 as u32);
__init[275] = (((1223000065 as i32)) as u32);
__init[276] = (((16 as i32)) as u32);
__init[277] = (((1088530433 as i32)) as u32);
__init[278] = (((3584 as i32)) as u32);
__init[279] = (((1222725633 as i32)) as u32);
__init[280] = (((2016 as i32)) as u32);
__init[281] = (((1088508161 as i32)) as u32);
__init[282] = (0 as u32);
__init[283] = (((1088421889 as i32)) as u32);
__init[284] = (((128 as i32)) as u32);
__init[285] = (((1088460163 as i32)) as u32);
__init[286] = (0 as u32);
__init[287] = (0 as u32);
__init[288] = (0 as u32);
__init[289] = (((1088458753 as i32)) as u32);
__init[290] = (((16 as i32)) as u32);
__init[291] = (((1088465410 as i32)) as u32);
__init[292] = (0 as u32);
__init[293] = (((2031731 as i32)) as u32);
__init[294] = (((1222643846 as i32)) as u32);
__init[295] = (((1114112000 as i32)) as u32);
__init[296] = (((1114112000 as i32)) as u32);
__init[297] = (((1098907648 as i32)) as u32);
__init[298] = (3246391296 as u32);
__init[299] = (((1056964320 as i32)) as u32);
__init[300] = (((1056964320 as i32)) as u32);
__init[301] = (((1088473602 as i32)) as u32);
__init[302] = (0 as u32);
__init[303] = (((2031731 as i32)) as u32);
__init[304] = (((1088423425 as i32)) as u32);
__init[305] = (((523775 as i32)) as u32);
__init[306] = (((1088881665 as i32)) as u32);
__init[307] = (0 as u32);
__init[308] = (((1223099649 as i32)) as u32);
__init[309] = (((4 as i32)) as u32);
__init[310] = (((1222722049 as i32)) as u32);
__init[311] = (0 as u32);
__init[312] = (((1088504577 as i32)) as u32);
__init[313] = (((4 as i32)) as u32);
__init[314] = (((1088915075 as i32)) as u32);
__init[315] = (4244438268 as u32);
__init[316] = (4244438268 as u32);
__init[317] = (4244438268 as u32);
__init[318] = (((1222681089 as i32)) as u32);
__init[319] = (0 as u32);
__init[320] = (((1088463617 as i32)) as u32);
__init[321] = (((4 as i32)) as u32);
__init[322] = (((1222750853 as i32)) as u32);
__init[323] = (((1 as i32)) as u32);
__init[324] = (((16384 as i32)) as u32);
__init[325] = (0 as u32);
__init[326] = (((4 as i32)) as u32);
__init[327] = (((192 as i32)) as u32);
__init[328] = (((1222678529 as i32)) as u32);
__init[329] = (((1 as i32)) as u32);
__init[330] = (((1222640641 as i32)) as u32);
__init[331] = (0 as u32);
__init[332] = (((1208802562 as i32)) as u32);
__init[333] = (((2097268 as i32)) as u32);
__init[334] = (0 as u32);
__init[335] = (((1088508549 as i32)) as u32);
__init[336] = (((2608 as i32)) as u32);
__init[337] = (((8 as i32)) as u32);
__init[338] = (((256 as i32)) as u32);
__init[339] = (0 as u32);
__init[340] = (0 as u32);
__init[341] = (((1222721793 as i32)) as u32);
__init[342] = (((49160 as i32)) as u32);
__init[343] = (((1088462849 as i32)) as u32);
__init[344] = (((8 as i32)) as u32);
__init[345] = (((1088585729 as i32)) as u32);
__init[346] = (((65540 as i32)) as u32);
__init[347] = (((1088652289 as i32)) as u32);
__init[348] = (((1028 as i32)) as u32);
__init[349] = (((1088914689 as i32)) as u32);
__init[350] = (((63 as i32)) as u32);
__init[351] = (((1223021313 as i32)) as u32);
__init[352] = (((48 as i32)) as u32);
__init[353] = (((1223019265 as i32)) as u32);
__init[354] = (((256 as i32)) as u32);
__init[355] = (((1088801281 as i32)) as u32);
__init[356] = (((2072449 as i32)) as u32);
__init[357] = (((1088505345 as i32)) as u32);
__init[358] = (((1 as i32)) as u32);
__init[359] = (((1088654849 as i32)) as u32);
__init[360] = (0 as u32);
__init[361] = (((1088588289 as i32)) as u32);
__init[362] = (0 as u32);
__init[363] = (((1222748417 as i32)) as u32);
__init[364] = (4294902016 as u32);
__init[365] = (((1088801025 as i32)) as u32);
__init[366] = (((256 as i32)) as u32);
__init[367] = (((1088906241 as i32)) as u32);
__init[368] = (0 as u32);
__init[369] = (((1222677505 as i32)) as u32);
__init[370] = (0 as u32);
__init[371] = (((1088532481 as i32)) as u32);
__init[372] = (0 as u32);
__init[373] = (((1222750465 as i32)) as u32);
__init[374] = (((6 as i32)) as u32);
__init[375] = (((1222901761 as i32)) as u32);
__init[376] = (((1 as i32)) as u32);
__init[377] = (((1222904324 as i32)) as u32);
__init[378] = (0 as u32);
__init[379] = (0 as u32);
__init[380] = (((120 as i32)) as u32);
__init[381] = (((8 as i32)) as u32);
__init[382] = (((1088719362 as i32)) as u32);
__init[383] = (3329228800 as u32);
__init[384] = (((1 as i32)) as u32);
__init[385] = (((1222953473 as i32)) as u32);
__init[386] = (((15 as i32)) as u32);
__init[387] = (((1222705153 as i32)) as u32);
__init[388] = (((8 as i32)) as u32);
__init[389] = (((1222680833 as i32)) as u32);
__init[390] = (0 as u32);
__init[391] = (((1088487813 as i32)) as u32);
__init[392] = (0 as u32);
__init[393] = (0 as u32);
__init[394] = (((1 as i32)) as u32);
__init[395] = (0 as u32);
__init[396] = (0 as u32);
__init[397] = (((1881341953 as i32)) as u32);
__init[398] = (0 as u32);
__init[399] = (((1882750979 as i32)) as u32);
__init[400] = (((2099588 as i32)) as u32);
__init[401] = (((1 as i32)) as u32);
__init[402] = (((3 as i32)) as u32);
__init[403] = (((1882718215 as i32)) as u32);
__init[404] = (((2098436 as i32)) as u32);
__init[405] = (((1 as i32)) as u32);
__init[406] = (((3 as i32)) as u32);
__init[407] = (0 as u32);
__init[408] = (0 as u32);
__init[409] = (0 as u32);
__init[410] = (((6 as i32)) as u32);
__init[411] = (((1883635716 as i32)) as u32);
__init[412] = (((4 as i32)) as u32);
__init[413] = (0 as u32);
__init[414] = (0 as u32);
__init[415] = (0 as u32);
__init[416] = (((1881571328 as i32)) as u32);
__init[417] = (((1890091011 as i32)) as u32);
__init[418] = (((2099588 as i32)) as u32);
__init[419] = (0 as u32);
__init[420] = (0 as u32);
__init[421] = (((1883635716 as i32)) as u32);
__init[422] = (((4 as i32)) as u32);
__init[423] = (0 as u32);
__init[424] = (0 as u32);
__init[425] = (((1 as i32)) as u32);
__init[426] = (((1881571328 as i32)) as u32);
__init[427] = (((1881767942 as i32)) as u32);
__init[428] = (((2098436 as i32)) as u32);
__init[429] = (0 as u32);
__init[430] = (0 as u32);
__init[431] = (((6 as i32)) as u32);
__init[432] = (0 as u32);
__init[433] = (0 as u32);
__init[434] = (((1088686081 as i32)) as u32);
__init[435] = (((13 as i32)) as u32);
__init[436] = (((1222904065 as i32)) as u32);
__init[437] = (0 as u32);
__init[438] = (((1882750979 as i32)) as u32);
__init[439] = (((2099588 as i32)) as u32);
__init[440] = (((1 as i32)) as u32);
__init[441] = (((3 as i32)) as u32);
__init[442] = (0 as u32);
__init[443] = (0 as u32);
__init[444] = (0 as u32);
__init[445] = (0 as u32);
__init[446] = (0 as u32);
__init[447] = (0 as u32);
__init[448] = (((1894383617 as i32)) as u32);
__init[449] = (0 as u32);
__init[450] = (((1088915969 as i32)) as u32);
__init[451] = (((1048575 as i32)) as u32);
__init[452] = (((1088458753 as i32)) as u32);
__init[453] = (0 as u32);
__init[454] = (((1088423169 as i32)) as u32);
__init[455] = (0 as u32);
__init[456] = (((1088421889 as i32)) as u32);
__init[457] = (((385 as i32)) as u32);
__init[458] = (((1222705153 as i32)) as u32);
__init[459] = (0 as u32);
__init[460] = (((1088557957 as i32)) as u32);
__init[461] = (((4 as i32)) as u32);
__init[462] = (0 as u32);
__init[463] = (0 as u32);
__init[464] = (((1 as i32)) as u32);
__init[465] = (((1 as i32)) as u32);
__init[466] = (((1088560129 as i32)) as u32);
__init[467] = (0 as u32);
__init[468] = (((1088557057 as i32)) as u32);
__init[469] = (0 as u32);
__init[470] = (((1883635716 as i32)) as u32);
__init[471] = (((30 as i32)) as u32);
__init[472] = (0 as u32);
__init[473] = (0 as u32);
__init[474] = (((1 as i32)) as u32);
__init[475] = (0 as u32);
__init[476] = (0 as u32);
__init[477] = (0 as u32);
__init[478] = (0 as u32);
__init[479] = (0 as u32);
__init[480] = (((1088915969 as i32)) as u32);
__init[481] = (((34603007 as i32)) as u32);
__init[482] = (((1223134085 as i32)) as u32);
__init[483] = (((1 as i32)) as u32);
__init[484] = (((16133 as i32)) as u32);
__init[485] = (((16132 as i32)) as u32);
__init[486] = (((16132 as i32)) as u32);
__init[487] = (((16132 as i32)) as u32);
__init[488] = (((1223135233 as i32)) as u32);
__init[489] = (0 as u32);
__init[490] = (((1088917761 as i32)) as u32);
__init[491] = (((2 as i32)) as u32);
__init[492] = (((1088918017 as i32)) as u32);
__init[493] = (((2 as i32)) as u32);
__init[494] = (((1088783493 as i32)) as u32);
__init[495] = (((1 as i32)) as u32);
__init[496] = (((16133 as i32)) as u32);
__init[497] = (((16132 as i32)) as u32);
__init[498] = (((16132 as i32)) as u32);
__init[499] = (((16132 as i32)) as u32);
__init[500] = (((1223002369 as i32)) as u32);
__init[501] = (0 as u32);
__init[502] = (((1223148290 as i32)) as u32);
__init[503] = (((2 as i32)) as u32);
__init[504] = (((1 as i32)) as u32);
__init[505] = (((1223153410 as i32)) as u32);
__init[506] = (((2 as i32)) as u32);
__init[507] = (((1 as i32)) as u32);
__init[508] = (((1088931842 as i32)) as u32);
__init[509] = (0 as u32);
__init[510] = (0 as u32);
__init[511] = (((1088933122 as i32)) as u32);
__init[512] = (0 as u32);
__init[513] = (0 as u32);
__init[514] = (((1223152130 as i32)) as u32);
__init[515] = (0 as u32);
__init[516] = (0 as u32);
__init[517] = (((1088936962 as i32)) as u32);
__init[518] = (0 as u32);
__init[519] = (0 as u32);
__init[520] = (((1222871297 as i32)) as u32);
__init[521] = (0 as u32);
__init[522] = (((1222810113 as i32)) as u32);
__init[523] = (((16776960 as i32)) as u32);
__init[524] = (((1222639873 as i32)) as u32);
__init[525] = (0 as u32);
__init[526] = (((1088593153 as i32)) as u32);
__init[527] = (((65280 as i32)) as u32);
__init[528] = (((1088786433 as i32)) as u32);
__init[529] = (((1030 as i32)) as u32);
__init[530] = (((1223004673 as i32)) as u32);
__init[531] = (((1 as i32)) as u32);
__init[532] = (((1088787201 as i32)) as u32);
__init[533] = (((3840 as i32)) as u32);
__init[534] = (((1088791297 as i32)) as u32);
__init[535] = (0 as u32);
__init[536] = (((1222870273 as i32)) as u32);
__init[537] = (0 as u32);
__init[538] = (0 as u32);
__init[539] = (0 as u32);
__init[540] = (0 as u32);
__init[541] = (0 as u32);
__init[542] = (0 as u32);
__init[543] = (0 as u32);
__init[544] = (((1210122241 as i32)) as u32);
__init[545] = (2248146944 as u32);
__init[546] = (((1075937281 as i32)) as u32);
__init[547] = (2248146944 as u32);
__init[548] = (((1075908745 as i32)) as u32);
__init[549] = (((4913 as i32)) as u32);
__init[550] = (0 as u32);
__init[551] = (0 as u32);
__init[552] = (((131073 as i32)) as u32);
__init[553] = (0 as u32);
__init[554] = (0 as u32);
__init[555] = (0 as u32);
__init[556] = (0 as u32);
__init[557] = (0 as u32);
__init[558] = (((1210155521 as i32)) as u32);
__init[559] = (((4913 as i32)) as u32);
__init[560] = (((1075921795 as i32)) as u32);
__init[561] = (0 as u32);
__init[562] = (0 as u32);
__init[563] = (((1 as i32)) as u32);
__init[564] = (((1075906441 as i32)) as u32);
__init[565] = (((33 as i32)) as u32);
__init[566] = (0 as u32);
__init[567] = (0 as u32);
__init[568] = (((131073 as i32)) as u32);
__init[569] = (0 as u32);
__init[570] = (0 as u32);
__init[571] = (0 as u32);
__init[572] = (0 as u32);
__init[573] = (0 as u32);
__init[574] = (((1210155265 as i32)) as u32);
__init[575] = (((33 as i32)) as u32);
__init[576] = (((1210156033 as i32)) as u32);
__init[577] = (((1 as i32)) as u32);
__init[578] = (((1881964549 as i32)) as u32);
__init[579] = (((2 as i32)) as u32);
__init[580] = (0 as u32);
__init[581] = (((65537 as i32)) as u32);
__init[582] = (0 as u32);
__init[583] = (((65537 as i32)) as u32);
__init[584] = (((1890582563 as i32)) as u32);
__init[585] = (((6291456 as i32)) as u32);
__init[586] = (0 as u32);
__init[587] = (0 as u32);
__init[588] = (0 as u32);
__init[589] = (((50331648 as i32)) as u32);
__init[590] = (0 as u32);
__init[591] = (0 as u32);
__init[592] = (0 as u32);
__init[593] = (0 as u32);
__init[594] = (0 as u32);
__init[595] = (0 as u32);
__init[596] = (0 as u32);
__init[597] = (0 as u32);
__init[598] = (0 as u32);
__init[599] = (0 as u32);
__init[600] = (0 as u32);
__init[601] = (0 as u32);
__init[602] = (0 as u32);
__init[603] = (0 as u32);
__init[604] = (0 as u32);
__init[605] = (0 as u32);
__init[606] = (0 as u32);
__init[607] = (0 as u32);
__init[608] = (0 as u32);
__init[609] = (0 as u32);
__init[610] = (0 as u32);
__init[611] = (0 as u32);
__init[612] = (0 as u32);
__init[613] = (0 as u32);
__init[614] = (0 as u32);
__init[615] = (0 as u32);
__init[616] = (0 as u32);
__init[617] = (0 as u32);
__init[618] = (0 as u32);
__init[619] = (0 as u32);
__init[620] = (((1088459521 as i32)) as u32);
__init[621] = (0 as u32);
__init[622] = (((1088654593 as i32)) as u32);
__init[623] = (0 as u32);
__init[624] = (((1088591873 as i32)) as u32);
__init[625] = (((65535 as i32)) as u32);
__init[626] = (((1222803969 as i32)) as u32);
__init[627] = (3941264106 as u32);
__init[628] = (((1088590852 as i32)) as u32);
__init[629] = (4294967295 as u32);
__init[630] = (4294967295 as u32);
__init[631] = (4294967295 as u32);
__init[632] = (4294967295 as u32);
__init[633] = (((1088805633 as i32)) as u32);
__init[634] = (0 as u32);
__init[635] = (((1222723329 as i32)) as u32);
__init[636] = (((15 as i32)) as u32);
__init[637] = (((1890582563 as i32)) as u32);
__init[638] = (((7340032 as i32)) as u32);
__init[639] = (0 as u32);
__init[640] = (0 as u32);
__init[641] = (((15360 as i32)) as u32);
__init[642] = (((541065216 as i32)) as u32);
__init[643] = (0 as u32);
__init[644] = (((541065217 as i32)) as u32);
__init[645] = (0 as u32);
__init[646] = (((541065218 as i32)) as u32);
__init[647] = (((15360 as i32)) as u32);
__init[648] = (((541065219 as i32)) as u32);
__init[649] = (0 as u32);
__init[650] = (((50331648 as i32)) as u32);
__init[651] = (0 as u32);
__init[652] = (0 as u32);
__init[653] = (0 as u32);
__init[654] = (0 as u32);
__init[655] = (0 as u32);
__init[656] = (0 as u32);
__init[657] = (0 as u32);
__init[658] = (0 as u32);
__init[659] = (0 as u32);
__init[660] = (0 as u32);
__init[661] = (0 as u32);
__init[662] = (0 as u32);
__init[663] = (0 as u32);
__init[664] = (0 as u32);
__init[665] = (0 as u32);
__init[666] = (0 as u32);
__init[667] = (0 as u32);
__init[668] = (0 as u32);
__init[669] = (0 as u32);
__init[670] = (0 as u32);
__init[671] = (0 as u32);
__init[672] = (0 as u32);
__init } };
    pub static critical_pkt_mem03_fixups: [adreno_critical_fixup; 26] = unsafe { { let mut __init: [adreno_critical_fixup; 26] = core::mem::zeroed();
__init[0].lo_offset = (((2 as i32)) as u32);
__init[0].hi_offset = (((3 as i32)) as u32);
__init[0].buffer = (3 as i32);
__init[0].mem_offset = (((1920 as i32)) as u64);
__init[1].lo_offset = (((6 as i32)) as u32);
__init[1].hi_offset = (((7 as i32)) as u32);
__init[1].buffer = (2 as i32);
__init[1].mem_offset = (0 as u64);
__init[2].lo_offset = (((98 as i32)) as u32);
__init[2].hi_offset = (((99 as i32)) as u32);
__init[2].buffer = (1 as i32);
__init[2].mem_offset = (0 as u64);
__init[3].lo_offset = (((112 as i32)) as u32);
__init[3].hi_offset = (((113 as i32)) as u32);
__init[3].buffer = (1 as i32);
__init[3].mem_offset = (((1152 as i32)) as u64);
__init[4].lo_offset = (((115 as i32)) as u32);
__init[4].hi_offset = (((116 as i32)) as u32);
__init[4].buffer = (1 as i32);
__init[4].mem_offset = (((1024 as i32)) as u64);
__init[5].lo_offset = (((126 as i32)) as u32);
__init[5].hi_offset = (((127 as i32)) as u32);
__init[5].buffer = (1 as i32);
__init[5].mem_offset = (((128 as i32)) as u64);
__init[6].lo_offset = (((131 as i32)) as u32);
__init[6].hi_offset = (((132 as i32)) as u32);
__init[6].buffer = (2 as i32);
__init[6].mem_offset = (((264 as i32)) as u64);
__init[7].lo_offset = (((137 as i32)) as u32);
__init[7].hi_offset = (((138 as i32)) as u32);
__init[7].buffer = (1 as i32);
__init[7].mem_offset = (((160 as i32)) as u64);
__init[8].lo_offset = (((141 as i32)) as u32);
__init[8].hi_offset = (((142 as i32)) as u32);
__init[8].buffer = (2 as i32);
__init[8].mem_offset = (((264 as i32)) as u64);
__init[9].lo_offset = (((147 as i32)) as u32);
__init[9].hi_offset = (((148 as i32)) as u32);
__init[9].buffer = (1 as i32);
__init[9].mem_offset = (((128 as i32)) as u64);
__init[10].lo_offset = (((150 as i32)) as u32);
__init[10].hi_offset = (((151 as i32)) as u32);
__init[10].buffer = (1 as i32);
__init[10].mem_offset = (((192 as i32)) as u64);
__init[11].lo_offset = (((174 as i32)) as u32);
__init[11].hi_offset = (((175 as i32)) as u32);
__init[11].buffer = (3 as i32);
__init[11].mem_offset = (((1920 as i32)) as u64);
__init[12].lo_offset = (((378 as i32)) as u32);
__init[12].hi_offset = (((379 as i32)) as u32);
__init[12].buffer = (1 as i32);
__init[12].mem_offset = (0 as u64);
__init[13].lo_offset = (((392 as i32)) as u32);
__init[13].hi_offset = (((393 as i32)) as u32);
__init[13].buffer = (1 as i32);
__init[13].mem_offset = (((1152 as i32)) as u64);
__init[14].lo_offset = (((395 as i32)) as u32);
__init[14].hi_offset = (((396 as i32)) as u32);
__init[14].buffer = (1 as i32);
__init[14].mem_offset = (((1024 as i32)) as u64);
__init[15].lo_offset = (((408 as i32)) as u32);
__init[15].hi_offset = (((409 as i32)) as u32);
__init[15].buffer = (1 as i32);
__init[15].mem_offset = (((128 as i32)) as u64);
__init[16].lo_offset = (((413 as i32)) as u32);
__init[16].hi_offset = (((414 as i32)) as u32);
__init[16].buffer = (2 as i32);
__init[16].mem_offset = (((264 as i32)) as u64);
__init[17].lo_offset = (((419 as i32)) as u32);
__init[17].hi_offset = (((420 as i32)) as u32);
__init[17].buffer = (1 as i32);
__init[17].mem_offset = (((160 as i32)) as u64);
__init[18].lo_offset = (((423 as i32)) as u32);
__init[18].hi_offset = (((424 as i32)) as u32);
__init[18].buffer = (2 as i32);
__init[18].mem_offset = (((264 as i32)) as u64);
__init[19].lo_offset = (((429 as i32)) as u32);
__init[19].hi_offset = (((430 as i32)) as u32);
__init[19].buffer = (1 as i32);
__init[19].mem_offset = (((128 as i32)) as u64);
__init[20].lo_offset = (((432 as i32)) as u32);
__init[20].hi_offset = (((433 as i32)) as u32);
__init[20].buffer = (1 as i32);
__init[20].mem_offset = (((192 as i32)) as u64);
__init[21].lo_offset = (((462 as i32)) as u32);
__init[21].hi_offset = (((463 as i32)) as u32);
__init[21].buffer = (0 as i32);
__init[21].mem_offset = (((1792 as i32)) as u64);
__init[22].lo_offset = (((472 as i32)) as u32);
__init[22].hi_offset = (((473 as i32)) as u32);
__init[22].buffer = (2 as i32);
__init[22].mem_offset = (((272 as i32)) as u64);
__init[23].lo_offset = (((550 as i32)) as u32);
__init[23].hi_offset = (((551 as i32)) as u32);
__init[23].buffer = (1 as i32);
__init[23].mem_offset = (((1280 as i32)) as u64);
__init[24].lo_offset = (((561 as i32)) as u32);
__init[24].hi_offset = (((562 as i32)) as u32);
__init[24].buffer = (1 as i32);
__init[24].mem_offset = (((1536 as i32)) as u64);
__init[25].lo_offset = (((566 as i32)) as u32);
__init[25].hi_offset = (((567 as i32)) as u32);
__init[25].buffer = (1 as i32);
__init[25].mem_offset = (((1792 as i32)) as u64);
__init } };
    pub static a5xx_protected_blocks: [__anon_rec_eaca0bba397b; 17] = unsafe { { let mut __init: [__anon_rec_eaca0bba397b; 17] = core::mem::zeroed();
__init[0].reg = (((2176 as i32)) as u32);
__init[0].base = (((4 as i32)) as u32);
__init[0].count = (((2 as i32)) as u32);
__init[1].reg = (((2177 as i32)) as u32);
__init[1].base = (((8 as i32)) as u32);
__init[1].count = (((3 as i32)) as u32);
__init[2].reg = (((2178 as i32)) as u32);
__init[2].base = (((16 as i32)) as u32);
__init[2].count = (((4 as i32)) as u32);
__init[3].reg = (((2179 as i32)) as u32);
__init[3].base = (((32 as i32)) as u32);
__init[3].count = (((5 as i32)) as u32);
__init[4].reg = (((2180 as i32)) as u32);
__init[4].base = (((64 as i32)) as u32);
__init[4].count = (((6 as i32)) as u32);
__init[5].reg = (((2181 as i32)) as u32);
__init[5].base = (((128 as i32)) as u32);
__init[5].count = (((6 as i32)) as u32);
__init[6].reg = (((2182 as i32)) as u32);
__init[6].base = (((63488 as i32)) as u32);
__init[6].count = (((4 as i32)) as u32);
__init[7].reg = (((2183 as i32)) as u32);
__init[7].base = (((62464 as i32)) as u32);
__init[7].count = (((1 as i32)) as u32);
__init[8].reg = (((2184 as i32)) as u32);
__init[8].base = (((2048 as i32)) as u32);
__init[8].count = (((6 as i32)) as u32);
__init[9].reg = (((2185 as i32)) as u32);
__init[9].base = (((2112 as i32)) as u32);
__init[9].count = (((3 as i32)) as u32);
__init[10].reg = (((2186 as i32)) as u32);
__init[10].base = (((2176 as i32)) as u32);
__init[10].count = (((5 as i32)) as u32);
__init[11].reg = (((2187 as i32)) as u32);
__init[11].base = (((2720 as i32)) as u32);
__init[11].count = (0 as u32);
__init[12].reg = (((2188 as i32)) as u32);
__init[12].base = (((3264 as i32)) as u32);
__init[12].count = (0 as u32);
__init[13].reg = (((2189 as i32)) as u32);
__init[13].base = (((3312 as i32)) as u32);
__init[13].count = (((1 as i32)) as u32);
__init[14].reg = (((2190 as i32)) as u32);
__init[14].base = (((3688 as i32)) as u32);
__init[14].count = (((3 as i32)) as u32);
__init[15].reg = (((2191 as i32)) as u32);
__init[15].base = (((3696 as i32)) as u32);
__init[15].count = (((4 as i32)) as u32);
__init[16].reg = (((2192 as i32)) as u32);
__init[16].base = (((3712 as i32)) as u32);
__init[16].count = (((4 as i32)) as u32);
__init } };
    pub static mut a5xx_register_offsets: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((2048 as i32)) as u32);
__init[1] = (((2049 as i32)) as u32);
__init[4] = (((2054 as i32)) as u32);
__init[5] = (((2055 as i32)) as u32);
__init[6] = (((2098 as i32)) as u32);
__init[7] = (((2050 as i32)) as u32);
__init[8] = (((2847 as i32)) as u32);
__init[9] = (((2848 as i32)) as u32);
__init[10] = (((2849 as i32)) as u32);
__init[11] = (((2850 as i32)) as u32);
__init[12] = (((2851 as i32)) as u32);
__init[13] = (((2852 as i32)) as u32);
__init[14] = (((1269 as i32)) as u32);
__init[15] = (((1328 as i32)) as u32);
__init[16] = (((56 as i32)) as u32);
__init[17] = (((67 as i32)) as u32);
__init } };
    pub static mut gpmu_int_msg: [*const u8; 32] = unsafe { { let mut __init: [*const u8; 32] = core::mem::zeroed();
__init[0] = ((b"FW_INTR_INFO\0".as_ptr()) as *const u8);
__init[1] = ((b"LLM_ACK_ERR_INTR\0".as_ptr()) as *const u8);
__init[2] = ((b"ISENS_TRIM_ERR_INTR\0".as_ptr()) as *const u8);
__init[3] = ((b"ISENS_ERR_INTR\0".as_ptr()) as *const u8);
__init[4] = ((b"ISENS_IDLE_ERR_INTR\0".as_ptr()) as *const u8);
__init[5] = ((b"ISENS_PWR_ON_ERR_INTR\0".as_ptr()) as *const u8);
{ let mut __ri_1: usize = 6; while __ri_1 <= 30 {
__init[__ri_1] = ((b"\0".as_ptr()) as *const u8);
__ri_1 += 1; } }
__init[31] = ((b"WDOG_EXPITED\0".as_ptr()) as *const u8);
__init } };
    pub static a5xx_irq_funcs: [adreno_irq_funcs; 32] = unsafe { { let mut __init: [adreno_irq_funcs; 32] = core::mem::zeroed();
__init[0].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[1].func = Some(a5xx_err_callback);
__init[2].func = Some(a5xx_err_callback);
__init[3].func = Some(a5xx_err_callback);
__init[4].func = Some(a5xx_err_callback);
__init[5].func = Some(a5xx_err_callback);
__init[6].func = Some(a5xx_err_callback);
__init[7].func = Some(a5x_gpc_err_int_callback);
__init[8].func = Some(a5xx_preempt_callback);
__init[9].func = Some(a5xx_cp_hw_err_callback);
__init[10].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[11].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[12].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[13].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[14].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[15].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[16].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[17].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[18].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[19].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[20].func = Some(a5xx_cp_callback);
__init[21].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[22].func = Some(a5xx_err_callback);
__init[23].func = Some(adreno_hang_int_callback);
__init[24].func = Some(a5xx_err_callback);
__init[25].func = Some(a5xx_err_callback);
__init[26].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[27].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[28].func = Some(a5xx_err_callback);
__init[29].func = Some(a5xx_gpmu_int_callback);
__init[30].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[31].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_a5xx_gpudev: adreno_gpudev = unsafe { { let mut __init: adreno_gpudev = core::mem::zeroed();
__init.reg_offsets = (((&raw mut (a5xx_register_offsets))) as *mut u32);
__init.probe = Some(a5xx_probe);
__init.start = Some(a5xx_start);
__init.snapshot = Some(a5xx_snapshot);
__init.init = Some(a5xx_init);
__init.irq_handler = Some(a5xx_irq_handler);
__init.rb_start = Some(a5xx_rb_start);
__init.regulator_enable = Some(a5xx_regulator_enable);
__init.regulator_disable = Some(a5xx_regulator_disable);
__init.pwrlevel_change_settings = Some(a5xx_pwrlevel_change_settings);
__init.preemption_schedule = Some(a5xx_preemption_schedule);
__init.read_alwayson = Some(a5xx_read_alwayson);
__init.hw_isidle = Some(a5xx_hw_isidle);
__init.power_ops = (((&raw const (adreno_power_operations))) as *const adreno_power_ops);
__init.clear_pending_transactions = Some(a5xx_clear_pending_transactions);
__init.remove = Some(a5xx_remove);
__init.ringbuffer_submitcmd = Some(a5xx_ringbuffer_submitcmd);
__init.is_hw_collapsible = Some(a5xx_is_hw_collapsible);
__init.power_stats = Some(a5xx_power_stats);
__init } };
}
use __globals::critical_packet_constructed;
use __globals::crit_pkts_dwords;
use __globals::_a5xx_critical_pkts;
use __globals::critical_pkt_fixups;
use __globals::_a5xx_critical_pkts_mem01;
use __globals::_a5xx_critical_pkts_mem02;
use __globals::_a5xx_critical_pkts_mem03;
use __globals::critical_pkt_mem03_fixups;
use __globals::a5xx_protected_blocks;
use __globals::a5xx_register_offsets;
use __globals::gpmu_int_msg;
use __globals::a5xx_irq_funcs;
pub use __globals::adreno_a5xx_gpudev;

// source line 70
unsafe extern "C" fn a5xx_probe(mut pdev: *mut platform_device, mut chipid: u32, mut gpucore: *const adreno_gpu_core) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    adreno_dev = ((of_device_get_match_data((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut adreno_device);
    memset(((adreno_dev) as *mut core::ffi::c_void), (0 as i32), (14560u64));
    (*(adreno_dev)).gpucore = gpucore;
    (*(adreno_dev)).chipid = chipid;
    adreno_reg_offset_init((*((*(gpucore)).gpudev)).reg_offsets);
    (*(adreno_dev)).sptp_pc_enabled = ((((*((*(adreno_dev)).gpucore)).features) & ((1 as u64)))) != 0;
    if (adreno_is_a540(adreno_dev)) != 0 {
        (*(adreno_dev)).throttling_enabled = ((1 as i32)) != 0;
    }
    (*(adreno_dev)).hwcg_enabled = ((1 as i32)) != 0;
    (*(adreno_dev)).lm_enabled = ((((*((*(adreno_dev)).gpucore)).features) & ((8 as u64)))) != 0;
    (*(adreno_dev)).lm_leakage = (((5111834 as i32)) as u32);
    device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    timer_init_key((((&raw mut (*(device)).idle_timer)) as *mut timer_list), Some(kgsl_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).func = Some(kgsl_idle_check);
        }
    }
    (*(adreno_dev)).irq_mask = (((869270526 as i32)) as u32);
    ret = adreno_device_probe(pdev, adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    a5xx_coresight_init(adreno_dev);
    return adreno_dispatcher_init(adreno_dev);
}

// source line 117
unsafe extern "C" fn _do_fixup(mut fixups: *const adreno_critical_fixup, mut count: i32, mut gpuaddrs: *mut u64, mut buffer: *mut u32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            (*(buffer).wrapping_offset((((*(fixups).wrapping_offset((i) as isize))).lo_offset) as isize)) = (((((((((((*(gpuaddrs).wrapping_offset((((*(fixups).wrapping_offset((i) as isize))).buffer) as isize))) & ((((4294967295 as u32)) as u64)))) as u32)) as u64)) | (((*(fixups).wrapping_offset((i) as isize))).mem_offset))) as u32);
            (*(buffer).wrapping_offset((((*(fixups).wrapping_offset((i) as isize))).hi_offset) as isize)) = (((((((*(gpuaddrs).wrapping_offset((((*(fixups).wrapping_offset((i) as isize))).buffer) as isize))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        }
    }
}

// source line 132
unsafe extern "C" fn a5xx_critical_packet_construct(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut gpuaddrs: [u64; 4] = core::mem::zeroed::<[u64; 4]>();
    (*(adreno_dev)).critpkts = kgsl_allocate_global(device, (16384 as u64), (0 as u32), (0 as u64), (0 as u32), ((b"crit_pkts\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(adreno_dev)).critpkts) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((*(adreno_dev)).critpkts) as *const core::ffi::c_void))) as i32);
    }
    (*(adreno_dev)).critpkts_secure = kgsl_allocate_global(device, (4096 as u64), (0 as u32), (8 as u64), (0 as u32), ((b"crit_pkts_secure\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(adreno_dev)).critpkts_secure) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((*(adreno_dev)).critpkts_secure) as *const core::ffi::c_void))) as i32);
    }
    cmds = (((*((*(adreno_dev)).critpkts)).hostptr) as *mut u32);
    (*((((&raw mut (gpuaddrs))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (*((*(adreno_dev)).critpkts_secure)).gpuaddr;
    (*((((&raw mut (gpuaddrs))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (((*((*(adreno_dev)).critpkts)).gpuaddr).wrapping_add((4096 as u64)));
    (*((((&raw mut (gpuaddrs))) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = (((*((*(adreno_dev)).critpkts)).gpuaddr).wrapping_add((8192 as u64)));
    (*((((&raw mut (gpuaddrs))) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = (((*((*(adreno_dev)).critpkts)).gpuaddr).wrapping_add((12288 as u64)));
    crit_pkts_dwords = (((573 as u64)) as u32);
    memcpy(((cmds) as *mut core::ffi::c_void), (((((&raw mut (_a5xx_critical_pkts))) as *mut u32)) as *const core::ffi::c_void), ((((crit_pkts_dwords) << (((2 as i32)) as u32))) as u64));
    _do_fixup((((&raw const (critical_pkt_fixups))) as *const adreno_critical_fixup), (((44 as u64)) as i32), (((&raw mut (gpuaddrs))) as *mut u64), cmds);
    cmds = ((((((*((*(adreno_dev)).critpkts)).hostptr) as *mut u8).wrapping_offset(((4096 as u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
    memcpy(((cmds) as *mut core::ffi::c_void), (((((&raw mut (_a5xx_critical_pkts_mem01))) as *mut u32)) as *const core::ffi::c_void), (608 as u64));
    cmds = ((((((*((*(adreno_dev)).critpkts)).hostptr) as *mut u8).wrapping_offset(((8192 as u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
    memcpy(((cmds) as *mut core::ffi::c_void), (((((&raw mut (_a5xx_critical_pkts_mem02))) as *mut u32)) as *const core::ffi::c_void), (192 as u64));
    cmds = ((((((*((*(adreno_dev)).critpkts)).hostptr) as *mut u8).wrapping_offset(((12288 as u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
    memcpy(((cmds) as *mut core::ffi::c_void), (((((&raw mut (_a5xx_critical_pkts_mem03))) as *mut u32)) as *const core::ffi::c_void), (2692 as u64));
    _do_fixup((((&raw const (critical_pkt_mem03_fixups))) as *const adreno_critical_fixup), (((26 as u64)) as i32), (((&raw mut (gpuaddrs))) as *mut u64), cmds);
    critical_packet_constructed = (1 as i32);
    return (0 as i32);
}

// source line 184
unsafe extern "C" fn a5xx_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut a5xx_core: *const adreno_a5xx_core = to_a5xx_core(adreno_dev);
    let mut ret: i32 = a5xx_ringbuffer_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a5xx_microcode_read(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    if a5xx_has_gpmu(adreno_dev) {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(adreno_dev)).gpmu_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(adreno_dev)).gpmu_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(adreno_dev)).gpmu_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(adreno_dev)).gpmu_work)) as *mut work_struct))).func = Some(a5xx_gpmu_reset);
        }
    }
    (*(adreno_dev)).highest_bank_bit = (*(a5xx_core)).highest_bank_bit;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(adreno_dev)).irq_storm_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(adreno_dev)).irq_storm_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(adreno_dev)).irq_storm_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(adreno_dev)).irq_storm_work)) as *mut work_struct))).func = Some(a5xx_irq_storm_worker);
        }
    }
    if ((((((*(adreno_dev)).quirks) as u64)) & ((2 as u64)))) != 0 {
        a5xx_critical_packet_construct(adreno_dev);
    }
    adreno_create_profile_buffer(adreno_dev);
    a5xx_crashdump_init(adreno_dev);
    return (0 as i32);
}

// source line 245
unsafe extern "C" fn _setprotectreg(mut device: *mut kgsl_device, mut offset: u32, mut base: u32, mut count: u32) {
    kgsl_regwrite(device, offset, (((((((1610612736 as i32)) as u32)) | (((count) << (((24 as i32)) as u32))))) | (((base) << (((2 as i32)) as u32)))));
}

// source line 251
unsafe extern "C" fn a5xx_protect_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut reg: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    kgsl_regwrite(device, (((2208 as i32)) as u32), (((7 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((17 as u64)))) { break '__kf_loop_1; }
            reg = ((*((((&raw const (a5xx_protected_blocks))) as *const __anon_rec_eaca0bba397b)).wrapping_offset((i) as isize))).reg;
            _setprotectreg(device, reg, ((*((((&raw const (a5xx_protected_blocks))) as *const __anon_rec_eaca0bba397b)).wrapping_offset((i) as isize))).base, ((*((((&raw const (a5xx_protected_blocks))) as *const __anon_rec_eaca0bba397b)).wrapping_offset((i) as isize))).count);
        }
    }
    if (((adreno_is_a530(adreno_dev)) != 0) || ((adreno_is_a540(adreno_dev)) != 0)) {
        _setprotectreg(device, ((reg).wrapping_add((((1 as i32)) as u32))), (((262144 as i32)) as u32), (((17 as i32)) as u32));
    } else {
        _setprotectreg(device, ((reg).wrapping_add((((1 as i32)) as u32))), (((262144 as i32)) as u32), (((16 as i32)) as u32));
    }
}

// source line 287
unsafe extern "C" fn _poll_gdsc_status(mut adreno_dev: *mut adreno_device, mut status_reg: u32, mut status_value: u32) -> i32 {
    let mut reg: u32 = 0 as u32;
    let mut retry: u32 = (((100 as i32)) as u32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            udelay((((1 as i32)) as u64));
            kgsl_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), status_reg, (((&raw mut (reg))) as *mut u32));
        }
        if !(((((((((reg) as u64)) & ((1048576 as u64)))) != (((((status_value) << (((20 as i32)) as u32))) as u64)))) && (({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0))) { break '__kf_loop_1; }
    }
    if ((((((reg) as u64)) & ((1048576 as u64)))) != (((((status_value) << (((20 as i32)) as u32))) as u64))) {
        return ((110 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 303
unsafe extern "C" fn a5xx_restore_isense_regs(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut reg: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ramp: u32 = (((38962 as i32)) as u32);
    static mut isense_regs: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((65535 as i32)) as u32);
__init } };
    static mut isense_reg_addr: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((49514 as i32)) as u32);
__init[1] = (((49446 as i32)) as u32);
__init[2] = (((49447 as i32)) as u32);
__init[3] = (((49512 as i32)) as u32);
__init[4] = (((50518 as i32)) as u32);
__init[5] = (((44033 as i32)) as u32);
__init } };
    if (!((adreno_is_a540(adreno_dev)) != 0)) {
        return;
    }
    kgsl_regread(device, { let __old = ramp; let __nv = (__old).wrapping_add(1); ramp = __nv; __old }, (((&raw mut (reg))) as *mut u32));
    if ((reg) == ((3133078222 as u32))) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
                kgsl_regread(device, ((ramp).wrapping_add(i)), ((((&raw mut (isense_regs))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
        kgsl_regwrite(device, (((38962 as i32)) as u32), (0 as u32));
    }
    if (((*((((&raw mut (isense_regs))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((((65535 as i32)) as u32))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_2; }
            kgsl_regwrite(device, (*((((&raw mut (isense_reg_addr))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (isense_regs))) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 347
unsafe extern "C" fn a5xx_regulator_enable(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: u32 = 0 as u32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    if (!((((adreno_is_a530(adreno_dev)) != 0) || ((adreno_is_a540(adreno_dev)) != 0)))) {
        kgsl_regwrite(device, (((103 as i32)) as u32), (((85 as i32)) as u32));
        a5xx_hwcg_set(adreno_dev, ((1 as i32)) != 0);
        kgsl_regrmw(device, (((103 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
        set_bit((((8 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
        return (0 as i32);
    }
    kgsl_regwrite(device, (((43143 as i32)) as u32), (((7831552 as i32)) as u32));
    udelay((((3 as i32)) as u64));
    ret = ((_poll_gdsc_status(adreno_dev, (((43149 as i32)) as u32), (((1 as i32)) as u32))) as u32);
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"RBCCU GDSC enable failed\n\0".as_ptr()) as *const u8));
 };
        return ((ret) as i32);
    }
    kgsl_regwrite(device, (((43137 as i32)) as u32), (((7831552 as i32)) as u32));
    ret = ((_poll_gdsc_status(adreno_dev, (((43147 as i32)) as u32), (((1 as i32)) as u32))) as u32);
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"SPTP GDSC enable failed\n\0".as_ptr()) as *const u8));
 };
        return ((ret) as i32);
    }
    kgsl_regrmw(device, (((43136 as i32)) as u32), (((1 as u64)) as u32), (0 as u32));
    a5xx_hwcg_set(adreno_dev, ((1 as i32)) != 0);
    kgsl_regrmw(device, (((43136 as i32)) as u32), (((1 as u64)) as u32), (((1 as i32)) as u32));
    a5xx_restore_isense_regs(adreno_dev);
    set_bit((((8 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 411
unsafe extern "C" fn a5xx_regulator_disable(mut adreno_dev: *mut adreno_device) {
    let mut reg: u32 = 0 as u32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (((adreno_is_a512(adreno_dev)) != 0) || ((adreno_is_a508(adreno_dev)) != 0)) {
        return;
    }
    if (!(test_and_clear_bit((((8 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64)))) {
        return;
    }
    if (!((*(adreno_dev)).sptp_pc_enabled)) {
        kgsl_regwrite(device, (((43137 as i32)) as u32), (((7831553 as i32)) as u32));
        udelay((((3 as i32)) as u64));
        if (_poll_gdsc_status(adreno_dev, (((43147 as i32)) as u32), (0 as u32))) != 0 {
            { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"SPTP GDSC disable failed\n\0".as_ptr()) as *const u8));
 };
        }
        kgsl_regwrite(device, (((43143 as i32)) as u32), (((7831553 as i32)) as u32));
        if (_poll_gdsc_status(adreno_dev, (((43149 as i32)) as u32), (0 as u32))) != 0 {
            { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"RBCCU GDSC disable failed\n\0".as_ptr()) as *const u8));
 };
        }
    } else {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            kgsl_regread(device, (((43147 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
            if (((((reg) as u64)) & ((1048576 as u64)))) != 0 {
                { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"SPTP GDSC is not disabled\n\0".as_ptr()) as *const u8));
 };
            }
            kgsl_regread(device, (((43149 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
            if (((((reg) as u64)) & ((1048576 as u64)))) != 0 {
                { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"RBCCU GDSC is not disabled\n\0".as_ptr()) as *const u8));
 };
            }
            kgsl_regread(device, (((43142 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
            if (((((reg) as u64)) & ((16384 as u64)))) != 0 {
                { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"GMEM is forced on\n\0".as_ptr()) as *const u8));
 };
            }
        }
    }
    if (adreno_is_a530(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((69 as i32)) as u32), (((3932160 as i32)) as u32));
        kgsl_regwrite(device, (((69 as i32)) as u32), (0 as u32));
    }
}

// source line 471
unsafe extern "C" fn a5xx_enable_pc(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (!((*(adreno_dev)).sptp_pc_enabled)) {
        return;
    }
    kgsl_regwrite(device, (((43154 as i32)) as u32), (((127 as i32)) as u32));
    kgsl_regwrite(device, (((43156 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((43155 as i32)) as u32), (((655488 as i32)) as u32));
    kgsl_regwrite(device, (((43153 as i32)) as u32), (((6291520 as i32)) as u32));
    trace_adreno_sp_tp(((core::ptr::null_mut::<core::ffi::c_void>()) as u64));
}

// source line 492
unsafe extern "C" fn _gpmu_create_load_cmds(mut adreno_dev: *mut adreno_device, mut ucode: *mut u32, mut size: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut offset: u32 = (0 as u32);
    let mut cmds_size: u32 = size;
    { let __old = cmds_size; let __nv = __old.wrapping_add((({ let __a: u32 = size; let __b: u32 = (((127 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32)))); cmds_size = __nv; __nv };
    { let __old = cmds_size; let __nv = __old.wrapping_add((((4 as i32)) as u32)); cmds_size = __nv; __nv };
    if (((*(adreno_dev)).gpmu_cmds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        return (0 as i32);
    }
    (*(adreno_dev)).gpmu_cmds = ((devm_kmalloc((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((((cmds_size) << (((2 as i32)) as u32))) as u64), (3264 as u32))) as *mut u32);
    if (((*(adreno_dev)).gpmu_cmds) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        return ((12 as i32)).wrapping_neg();
    }
    cmds = (*(adreno_dev)).gpmu_cmds;
    start = cmds;
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_protected_mode(adreno_dev, cmds, (0 as i32))) as isize); cmds = __nv; __nv };
    '__kf_loop_1: while ((size) > ((0 as u32))) {
        let mut tmp_size: i32 = ((size) as i32);
        if ((size) >= ((((127 as i32)) as u32))) {
            tmp_size = (127 as i32);
        }
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type4_packet((((((34816 as i32)) as u32)).wrapping_add(offset)), ((tmp_size) as u32));
        memcpy(((cmds) as *mut core::ffi::c_void), ((((((ucode).wrapping_offset((offset) as isize))) as *mut u32)) as *const core::ffi::c_void), ((((tmp_size) << (((2 as i32)) as u32))) as u64));
        { let __old = cmds; let __nv = __old.wrapping_offset((tmp_size) as isize); cmds = __nv; __nv };
        { let __old = offset; let __nv = __old.wrapping_add(((tmp_size) as u32)); offset = __nv; __nv };
        { let __old = size; let __nv = __old.wrapping_sub(((tmp_size) as u32)); size = __nv; __nv };
    }
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_protected_mode(adreno_dev, cmds, (1 as i32))) as isize); cmds = __nv; __nv };
    (*(adreno_dev)).gpmu_cmds_size = ((((((((cmds) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u64);
    return (0 as i32);
}

// source line 554
unsafe extern "C" fn _load_gpmu_firmware(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut a5xx_core: *const adreno_a5xx_core = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_a5xx_core);
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cmd_size: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut gmu_major: u32 = 0 as u32;
    '__lbl_err: {
        fw = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        a5xx_core = to_a5xx_core(adreno_dev);
        ret = ((22 as i32)).wrapping_neg();
        gmu_major = (((1 as i32)) as u32);
        if (!(a5xx_has_gpmu(adreno_dev))) {
            return (0 as i32);
        }
        if (adreno_is_a540(adreno_dev)) != 0 {
            gmu_major = (((3 as i32)) as u32);
        }
        if (((*(adreno_dev)).gpmu_cmds_size) != ((0 as u64))) {
            return (0 as i32);
        }
        if (((*(a5xx_core)).gpmufw_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
            return (0 as i32);
        }
        ret = request_firmware((((&raw mut (fw))) as *mut *const firmware), (*(a5xx_core)).gpmufw_name, (((&raw mut (*((*(device)).pdev)).dev)) as *mut device));
        if (((ret) != 0) || (((fw) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const firmware))))) {
            { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"request_firmware (%s) failed: %d\n\0".as_ptr()) as *const u8), (*(a5xx_core)).gpmufw_name, ret);
 };
            return ret;
        }
        data = (((*(fw)).data) as *mut u32);
        if (((((((*(data).wrapping_offset(((0 as i32)) as isize))) as u64)) >= ({ let __a: u64 = (*(fw)).size; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) || ((((*(data).wrapping_offset(((0 as i32)) as isize))) < ((((2 as i32)) as u32))))) {
            break '__lbl_err;
        }
        if (((*(data).wrapping_offset(((1 as i32)) as isize))) != ((((2 as i32)) as u32))) {
            break '__lbl_err;
        }
        ret = _read_fw2_block_header(device, ((((data).wrapping_offset(((2 as i32)) as isize))) as *mut u32), (((*(data).wrapping_offset(((0 as i32)) as isize))).wrapping_sub((((2 as i32)) as u32))), (((2 as i32)) as u32), gmu_major, (0 as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        if (((*(data).wrapping_offset(((2 as i32)) as isize))) > ((((*(data).wrapping_offset(((0 as i32)) as isize))).wrapping_sub((((2 as i32)) as u32))))) {
            break '__lbl_err;
        }
        cmds = ((data).wrapping_offset(((*(data).wrapping_offset(((2 as i32)) as isize))) as isize)).wrapping_offset(((3 as i32)) as isize);
        cmd_size = (((((*(data).wrapping_offset(((0 as i32)) as isize))).wrapping_sub((*(data).wrapping_offset(((2 as i32)) as isize))))).wrapping_sub((((2 as i32)) as u32)));
        if ((cmd_size) > ((((4095 as i32)) as u32))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPMU firmware block size is larger than RAM size\n\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        ret = _gpmu_create_load_cmds(adreno_dev, cmds, cmd_size);
    } // label: err
    if !(fw).is_null() {
        release_firmware(fw);
    }
    return ret;
    0 as i32
}

// source line 620
unsafe extern "C" fn a5xx_spin_idle_debug(mut adreno_dev: *mut adreno_device, mut str: *const u8) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rptr: u32 = 0 as u32;
    let mut wptr: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut status3: u32 = 0 as u32;
    let mut intstatus: u32 = 0 as u32;
    let mut hwfault: u32 = 0 as u32;
    { {
}
_dev_err((((*(device)).dev) as *const device), str);
 };
    kgsl_regread(device, (((2054 as i32)) as u32), (((&raw mut (rptr))) as *mut u32));
    kgsl_regread(device, (((2055 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
    kgsl_regread(device, (((1269 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regread(device, (((1328 as i32)) as u32), (((&raw mut (status3))) as *mut u32));
    kgsl_regread(device, (((1249 as i32)) as u32), (((&raw mut (intstatus))) as *mut u32));
    kgsl_regread(device, (((2842 as i32)) as u32), (((&raw mut (hwfault))) as *mut u32));
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"rb=%d pos=%X/%X rbbm_status=%8.8X/%8.8X int_0_status=%8.8X\n\0".as_ptr()) as *const u8), (*((*(adreno_dev)).cur_rb)).id, rptr, wptr, status, status3, intstatus);
 };
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b" hwfault=%8.8X\n\0".as_ptr()) as *const u8), hwfault);
 };
    kgsl_device_snapshot(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((0 as i32)) != 0);
}

// source line 648
unsafe extern "C" fn _gpmu_send_init_cmds(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut rb: *mut adreno_ringbuffer = (*(adreno_dev)).cur_rb;
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut size: u32 = (((*(adreno_dev)).gpmu_cmds_size) as u32);
    let mut ret: i32 = 0 as i32;
    if ((((size) == ((0 as u32)))) || ((((*(adreno_dev)).gpmu_cmds) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    cmds = adreno_ringbuffer_allocspace(rb, size);
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    if ((cmds) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        return ((28 as i32)).wrapping_neg();
    }
    memcpy(((cmds) as *mut core::ffi::c_void), (((*(adreno_dev)).gpmu_cmds) as *const core::ffi::c_void), ((((size) << (((2 as i32)) as u32))) as u64));
    ret = a5xx_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time), ((1 as i32)) != 0);
    if (!((ret) != 0)) {
        ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
        if (ret) != 0 {
            a5xx_spin_idle_debug(adreno_dev, ((b"gpmu initialization failed to idle\n\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 684
unsafe extern "C" fn a5xx_gpmu_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut reg: u32 = 0 as u32;
    let mut retry: u32 = (((5000 as i32)) as u32);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (!(a5xx_has_gpmu(adreno_dev))) {
        return (0 as i32);
    }
    ret = _gpmu_send_init_cmds(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    if (adreno_is_a530(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((43201 as i32)) as u32), (((16404 as i32)) as u32));
    }
    kgsl_regwrite(device, (((43224 as i32)) as u32), (0 as u32));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            udelay((((1 as i32)) as u64));
            kgsl_regread(device, (((43232 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
        }
        if !(((((reg) != ((3133078222 as u32)))) && (({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0))) { break '__kf_loop_1; }
    }
    if ((reg) != ((3133078222 as u32))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPMU firmware initialization timed out\n\0".as_ptr()) as *const u8));
 };
        return ((110 as i32)).wrapping_neg();
    }
    if (!((adreno_is_a530(adreno_dev)) != 0)) {
        kgsl_regread(device, (((43233 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
        if (reg) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPMU firmware initialization failed: %d\n\0".as_ptr()) as *const u8), reg);
 };
            return ((5 as i32)).wrapping_neg();
        }
    }
    set_bit((((11 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    kgsl_regread(device, (((43222 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    if (reg) != 0 {
        kgsl_regwrite(device, (((55 as i32)) as u32), (((536870912 as i32)) as u32));
    }
    return ret;
}

// source line 746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_hwcg_set(mut adreno_dev: *mut adreno_device, mut on: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut a5xx_core: *const adreno_a5xx_core = to_a5xx_core(adreno_dev);
    let mut i: i32 = 0 as i32;
    if (!((*(adreno_dev)).hwcg_enabled)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(a5xx_core)).hwcg_count))) { break '__kf_loop_1; }
            kgsl_regwrite(device, ((*((*(a5xx_core)).hwcg).wrapping_offset((i) as isize))).offset, (if (((on) as i32)) != 0 { ((*((*(a5xx_core)).hwcg).wrapping_offset((i) as isize))).val } else { (0 as u32) }));
        }
    }
    kgsl_regwrite(device, (((103 as i32)) as u32), (if (((on) as i32)) != 0 { (2863180288 as u32) } else { (0 as u32) }));
    kgsl_regwrite(device, (((1331 as i32)) as u32), (((if (((on) as i32)) != 0 { (386 as i32) } else { (384 as i32) })) as u32));
}

// source line 764
unsafe extern "C" fn _read_fw2_block_header(mut device: *mut kgsl_device, mut header: *mut u32, mut remain: u32, mut id: u32, mut major: u32, mut minor: u32) -> i32 {
    let mut header_size: u32 = 0 as u32;
    let mut i: i32 = (1 as i32);
    if ((header) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        return ((12 as i32)).wrapping_neg();
    }
    header_size = (*(header).wrapping_offset(((0 as i32)) as isize));
    if ((((((((header_size) > ((((10 as i32)) as u32)))) || (((header_size) >= (remain))))) || (({ let __a: u32 = header_size; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || (((header_size) == ((0 as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((id) == ((((3 as i32)) as u32))) {
        if (((((*(header).wrapping_offset((i) as isize))) != ((((5 as i32)) as u32)))) || ((((*(header).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) >= ((((3 as i32)) as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv };
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
            if !(((((i) as u32)) < (header_size))) { break '__kf_loop_1; }
            match (((*(header).wrapping_offset((i) as isize))) as i128) {
                1 => '__kf_sw_2: {
                    if ((((major) > ((*(header).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))))) && (((*(header).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) != 0)) {
                        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPMU major version mis-match %d, %d\n\0".as_ptr()) as *const u8), major, (*(header).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    if ((minor) > ((*(header).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)))) {
                        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPMU minor version mis-match %d %d\n\0".as_ptr()) as *const u8), minor, (*(header).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)));
 };
                    }
                    break '__kf_sw_2;
                },
                3 | 4 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPMU unknown header ID %d\n\0".as_ptr()) as *const u8), (*(header).wrapping_offset((i) as isize)));
 };
                },
            }
        }
    }
    return (0 as i32);
}

// source line 837
unsafe extern "C" fn _load_regfile(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut a5xx_core: *const adreno_a5xx_core = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_a5xx_core);
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut block_size: u64 = 0 as u64;
    let mut block_total: u64 = 0 as u64;
    let mut fw_size: u32 = 0 as u32;
    let mut block: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    let mut lm_major: u32 = 0 as u32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        a5xx_core = to_a5xx_core(adreno_dev);
        block_size = (0 as u64);
        block_total = (0 as u64);
        ret = ((22 as i32)).wrapping_neg();
        lm_major = (((1 as i32)) as u32);
        if (!(!((*(a5xx_core)).regfw_name).is_null())) {
            return;
        }
        ret = request_firmware((((&raw mut (fw))) as *mut *const firmware), (*(a5xx_core)).regfw_name, (((&raw mut (*((*(device)).pdev)).dev)) as *mut device));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"request firmware failed %d, %s\n\0".as_ptr()) as *const u8), ret, (*(a5xx_core)).regfw_name);
 };
            return;
        }
        if (adreno_is_a530v2(adreno_dev)) != 0 {
            lm_major = (((3 as i32)) as u32);
        }
        fw_size = (({ let __a: u64 = (*(fw)).size; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        if ((fw_size) < ((((6 as i32)) as u32))) {
            break '__lbl_err;
        }
        block = (((*(fw)).data) as *mut u32);
        '__kf_loop_1: while ((block_total) < (((fw_size) as u64))) {
            block_size = (((*(block).wrapping_offset(((0 as i32)) as isize))) as u64);
            if ((((((block_total).wrapping_add(block_size))) >= (((fw_size) as u64)))) || (((block_size) < ((((5 as i32)) as u64))))) {
                break '__lbl_err;
            }
            if (((*(block).wrapping_offset(((1 as i32)) as isize))) != ((((3 as i32)) as u32))) {
                break '__lbl_err;
            }
            if (((*(block).wrapping_offset(((4 as i32)) as isize))) == ((((1 as i32)) as u32))) {
                ret = _read_fw2_block_header(device, ((((block).wrapping_offset(((2 as i32)) as isize))) as *mut u32), ((((block_size).wrapping_sub((((2 as i32)) as u64)))) as u32), (((3 as i32)) as u32), lm_major, (0 as u32));
                if (ret) != 0 {
                    break '__lbl_err;
                }
                if (((((*(block).wrapping_offset(((2 as i32)) as isize))) as u64)) > (((block_size).wrapping_sub((((2 as i32)) as u64))))) {
                    break '__lbl_err;
                }
                (*(adreno_dev)).lm_sequence = ((block).wrapping_offset(((*(block).wrapping_offset(((2 as i32)) as isize))) as isize)).wrapping_offset(((3 as i32)) as isize);
                (*(adreno_dev)).lm_size = ((((((block_size).wrapping_sub((((*(block).wrapping_offset(((2 as i32)) as isize))) as u64)))).wrapping_sub((((2 as i32)) as u64)))) as u32);
            }
            { let __old = block_total; let __nv = __old.wrapping_add(((block_size).wrapping_add((((1 as i32)) as u64)))); block_total = __nv; __nv };
            { let __old = block; let __nv = __old.wrapping_offset((((block_size).wrapping_add((((1 as i32)) as u64)))) as isize); block = __nv; __nv };
        }
        if !((*(adreno_dev)).lm_sequence).is_null() {
            return;
        }
    } // label: err
    release_firmware(fw);
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Register file failed to load sz=%d bsz=%llu header=%d\n\0".as_ptr()) as *const u8), fw_size, block_size, ret);
 };
}

// source line 901
unsafe extern "C" fn _execute_reg_sequence(mut adreno_dev: *mut adreno_device, mut opcode: *mut u32, mut length: u32) -> i32 {
    let mut cur: *mut u32 = opcode;
    let mut reg: u64 = 0 as u64;
    let mut val: u64 = 0 as u64;
    '__kf_loop_1: while ((((((((cur) as usize as isize).wrapping_sub((opcode) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) < (((length) as i64))) {
        if (((((*(cur).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32)))) && (((((((length) as i64)).wrapping_sub(((((((cur) as usize as isize).wrapping_sub((opcode) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))) >= ((((4 as i32)) as i64))))) {
            reg = (((*(cur).wrapping_offset(((2 as i32)) as isize))) as u64);
            reg = ((((reg) << (((32 as i32)) as u32))) | ((((*(cur).wrapping_offset(((1 as i32)) as isize))) as u64)));
            kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), ((reg) as u32), (*(cur).wrapping_offset(((3 as i32)) as isize)));
            { let __old = cur; let __nv = __old.wrapping_offset(((4 as i32)) as isize); cur = __nv; __nv };
        } else {
            if (((((*(cur).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32)))) && (((((((length) as i64)).wrapping_sub(((((((cur) as usize as isize).wrapping_sub((opcode) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))) >= ((((5 as i32)) as i64))))) {
                reg = (((*(cur).wrapping_offset(((2 as i32)) as isize))) as u64);
                reg = ((((reg) << (((32 as i32)) as u32))) | ((((*(cur).wrapping_offset(((1 as i32)) as isize))) as u64)));
                val = (((*(cur).wrapping_offset(((4 as i32)) as isize))) as u64);
                val = ((((val) << (((32 as i32)) as u32))) | ((((*(cur).wrapping_offset(((3 as i32)) as isize))) as u64)));
                kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), ((reg) as u32), ((val) as u32));
                { let __old = cur; let __nv = __old.wrapping_offset(((5 as i32)) as isize); cur = __nv; __nv };
            } else {
                if (((((*(cur).wrapping_offset(((0 as i32)) as isize))) == ((((3 as i32)) as u32)))) && (((((((length) as i64)).wrapping_sub(((((((cur) as usize as isize).wrapping_sub((opcode) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))) >= ((((2 as i32)) as i64))))) {
                    udelay((((*(cur).wrapping_offset(((1 as i32)) as isize))) as u64));
                    { let __old = cur; let __nv = __old.wrapping_offset(((2 as i32)) as isize); cur = __nv; __nv };
                } else {
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 933
unsafe extern "C" fn _write_voltage_table(mut adreno_dev: *mut adreno_device, mut addr: u32) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut a5xx_core: *const adreno_a5xx_core = to_a5xx_core(adreno_dev);
    let mut i: i32 = 0 as i32;
    let mut opp: *mut dev_pm_opp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_pm_opp);
    let mut mvolt: u32 = (0 as u32);
    kgsl_regwrite(device, { let __old = addr; let __nv = (__old).wrapping_add(1); addr = __nv; __old }, (*(a5xx_core)).max_power);
    kgsl_regwrite(device, { let __old = addr; let __nv = (__old).wrapping_add(1); addr = __nv; __old }, (*(pwr)).num_pwrlevels);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
            opp = dev_pm_opp_find_freq_exact((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq) as u64), ((1 as i32)) != 0);
            if (!(__kforge_is_err(((opp) as *const core::ffi::c_void)))) {
                mvolt = (({ let __a: u64 = dev_pm_opp_get_voltage(opp); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                dev_pm_opp_put(opp);
            }
            kgsl_regwrite(device, { let __old = addr; let __nv = (__old).wrapping_add(1); addr = __nv; __old }, mvolt);
            kgsl_regwrite(device, { let __old = addr; let __nv = (__old).wrapping_add(1); addr = __nv; __old }, { let __a: u32 = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq; let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
        }
    }
    return (((((*(pwr)).num_pwrlevels).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((2 as i32)) as u32)));
}

// source line 962
unsafe extern "C" fn lm_limit(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if ((*(adreno_dev)).lm_limit) != 0 {
        return (*(adreno_dev)).lm_limit;
    }
    if (of_property_read_u32(((((*((*(device)).pdev)).dev).of_node) as *const device_node), ((b"qcom,lm-limit\0".as_ptr()) as *const u8), (((&raw mut (*(adreno_dev)).lm_limit)) as *mut u32))) != 0 {
        (*(adreno_dev)).lm_limit = (((6000 as i32)) as u32);
    }
    return (*(adreno_dev)).lm_limit;
}

// source line 979
unsafe extern "C" fn a530_lm_init(mut adreno_dev: *mut adreno_device) {
    let mut length: u32 = 0 as u32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut a5xx_core: *const adreno_a5xx_core = to_a5xx_core(adreno_dev);
    if (!((*(adreno_dev)).lm_enabled)) {
        return;
    }
    if (((*(adreno_dev)).lm_sequence) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        return;
    }
    if (_execute_reg_sequence(adreno_dev, (*(adreno_dev)).lm_sequence, (*(adreno_dev)).lm_size)) != 0 {
        (*(adreno_dev)).lm_sequence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"Invalid LM sequence\n\0".as_ptr()) as *const u8));
 };
        return;
    }
    kgsl_regwrite(device, (((44032 as i32)) as u32), (*(a5xx_core)).gpmu_tsens);
    kgsl_regwrite(device, (((44035 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((44033 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((44128 as i32)) as u32), (((2147483648 as u32)) | (((*(device)).pwrctrl).active_pwrlevel)));
    kgsl_regwrite(device, (((44102 as i32)) as u32), (*(adreno_dev)).lm_leakage);
    kgsl_regwrite(device, (((44160 as i32)) as u32), (((2147483648 as u32)) | (lm_limit(adreno_dev))));
    kgsl_regwrite(device, (((47520 as i32)) as u32), (((268443647 as i32)) as u32));
    kgsl_regwrite(device, (((47116 as i32)) as u32), (((2105329 as i32)) as u32));
    kgsl_regwrite(device, (((38919 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((38920 as i32)) as u32), (((1 as i32)) as u32));
    length = _write_voltage_table(adreno_dev, (((38924 as i32)) as u32));
    kgsl_regwrite(device, (((38922 as i32)) as u32), ((((((length) as u64)).wrapping_mul((4u64)))) as u32));
    kgsl_regwrite(device, (((38917 as i32)) as u32), (3133078222 as u32));
}

// source line 1031
unsafe extern "C" fn a530_lm_enable(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (!((*(adreno_dev)).lm_enabled)) {
        return;
    }
    if (((*(adreno_dev)).lm_sequence) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        return;
    }
    kgsl_regwrite(device, (((47121 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((47119 as i32)) as u32), (((10 as i32)) as u32));
    kgsl_regwrite(device, (((44130 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((44038 as i32)) as u32), (((327680 as i32)) as u32));
    kgsl_regwrite(device, (((43176 as i32)) as u32), (((196608 as i32)) as u32));
    if (adreno_is_a530(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((43171 as i32)) as u32), (((if (adreno_is_a530v2(adreno_dev)) != 0 { (393233 as i32) } else { (17 as i32) })) as u32));
    }
}

// source line 1056
unsafe extern "C" fn a540_lm_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut agc_lm_config: u32 = (((((((16777216 as i32)) as u64)) | ((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((*(adreno_dev)).chipid) as u64)) & ((255 as u64))) } }) & ((((3 as i32)) as u64)))) << (((17 as i32)) as u32))))) as u32);
    let mut r: u32 = 0 as u32;
    if (!((*(adreno_dev)).throttling_enabled)) {
        { let __old = agc_lm_config; let __nv = (__old | ((((512 as i32)) as u32))); agc_lm_config = __nv; __nv };
    }
    if (*(adreno_dev)).lm_enabled {
        { let __old = agc_lm_config; let __nv = (__old | ((((17 as i32)) as u32))); agc_lm_config = __nv; __nv };
        kgsl_regread(device, (((44033 as i32)) as u32), (((&raw mut (r))) as *mut u32));
        if ((((((r) as u64)) & ((15 as u64)))) == ((1 as u64))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPMU: ISENSE end point calibration failure\n\0".as_ptr()) as *const u8));
 };
            { let __old = agc_lm_config; let __nv = (__old | ((((48 as i32)) as u32))); agc_lm_config = __nv; __nv };
        }
    }
    kgsl_regwrite(device, (((38919 as i32)) as u32), (2147483649 as u32));
    kgsl_regwrite(device, (((38920 as i32)) as u32), (((1 as i32)) as u32));
    _write_voltage_table(adreno_dev, (((38924 as i32)) as u32));
    kgsl_regwrite(device, (((38958 as i32)) as u32), agc_lm_config);
    kgsl_regwrite(device, (((38959 as i32)) as u32), (((!((196611 as u64)))) as u32));
    kgsl_regwrite(device, (((38922 as i32)) as u32), (((144 as u64)) as u32));
    kgsl_regwrite(device, (((38917 as i32)) as u32), (3133078222 as u32));
    kgsl_regwrite(device, (((44128 as i32)) as u32), (((2147483648 as u32)) | (((*(device)).pwrctrl).active_pwrlevel)));
    kgsl_regwrite(device, (((44160 as i32)) as u32), (((2147483648 as u32)) | (lm_limit(adreno_dev))));
    kgsl_regwrite(device, (((44130 as i32)) as u32), (((1 as u64)) as u32));
}

// source line 1104
unsafe extern "C" fn a5xx_lm_enable(mut adreno_dev: *mut adreno_device) {
    if (adreno_is_a530(adreno_dev)) != 0 {
        a530_lm_enable(adreno_dev);
    }
}

// source line 1110
unsafe extern "C" fn a5xx_lm_init(mut adreno_dev: *mut adreno_device) {
    if (adreno_is_a530(adreno_dev)) != 0 {
        a530_lm_init(adreno_dev);
    } else {
        if (adreno_is_a540(adreno_dev)) != 0 {
            a540_lm_init(adreno_dev);
        }
    }
}

// source line 1118
unsafe extern "C" fn gpmu_set_level(mut adreno_dev: *mut adreno_device, mut val: u32) -> i32 {
    let mut reg: u32 = 0 as u32;
    let mut retry: i32 = (100 as i32);
    kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((44128 as i32)) as u32), val);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            kgsl_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((44128 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
        }
        if !((((((reg) & ((2147483648 as u32)))) != 0) && (({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0))) { break '__kf_loop_1; }
    }
    return (if (((reg) & ((2147483648 as u32)))) != 0 { ((110 as i32)).wrapping_neg() } else { (0 as i32) });
}

// source line 1141
unsafe extern "C" fn a5xx_pwrlevel_change_settings(mut adreno_dev: *mut adreno_device, mut prelevel: u32, mut postlevel: u32, mut post: bool) {
    if (((!((adreno_is_a540(adreno_dev)) != 0))) && ((!((*(adreno_dev)).lm_enabled)))) {
        return;
    }
    if (!(post)) {
        if (gpmu_set_level(adreno_dev, (((2147483664 as u32)) | (postlevel)))) != 0 {
            { {
}
_dev_err((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).dev) as *const device), ((b"GPMU pre powerlevel did not stabilize\n\0".as_ptr()) as *const u8));
 };
        }
    } else {
        if (gpmu_set_level(adreno_dev, (((2147483648 as u32)) | (postlevel)))) != 0 {
            { {
}
_dev_err((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).dev) as *const device), ((b"GPMU post powerlevel did not stabilize\n\0".as_ptr()) as *const u8));
 };
        }
    }
}

// source line 1172
unsafe extern "C" fn a5xx_read_throttling_counters(mut adreno_dev: *mut adreno_device) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut adj: i64 = 0 as i64;
    let mut th: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut busy: *mut adreno_busy_data = (((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data);
    if (!((*(adreno_dev)).throttling_enabled)) {
        return (0 as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(adreno_dev)).gpmu_throttle_counters)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                return (0 as i64);
            }
            (*((((&raw mut (th))) as *mut u32)).wrapping_offset((i) as isize)) = counter_delta((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (*((((&raw mut (*(adreno_dev)).gpmu_throttle_counters)) as *mut u32)).wrapping_offset((i) as isize)), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
        }
    }
    adj = (((((*((((&raw mut (th))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_sub((*((((&raw mut (th))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))) as i64);
    adj = (((((((*((((&raw mut (th))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add({ let __a: u32 = (*((((&raw mut (th))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as i64)).wrapping_add((((if ((adj) < ((0 as i64))) { (0 as i64) } else { adj })).wrapping_mul((((3 as i32)) as i64)))));
    trace_kgsl_clock_throttling((((*((((&raw mut (th))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (th))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (th))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (th))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32), adj);
    return adj;
}

// source line 1207
unsafe extern "C" fn a5xx_gpmu_reset(mut work: *mut work_struct) {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    '__lbl_out: {
        adreno_dev = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((12968 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return;
        }
        if (((((*(device)).state) != ((((32 as i32)) as u32)))) && ((((*(device)).state) != ((((2 as i32)) as u32))))) {
            return;
        }
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        if (a5xx_regulator_enable(adreno_dev)) != 0 {
            break '__lbl_out;
        }
        kgsl_regwrite(device, (((69 as i32)) as u32), (((65536 as u64)) as u32));
        if (!(((((*((*(adreno_dev)).gpucore)).features) & ((2 as u64)))) != 0)) {
            kgsl_regwrite(device, (((62464 as i32)) as u32), (0 as u32));
        }
        a5xx_gpmu_init(adreno_dev);
    } // label: out
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 1243
unsafe extern "C" fn _setup_throttling_counters(mut adreno_dev: *mut adreno_device) {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (!((adreno_is_a540(adreno_dev)) != 0)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(adreno_dev)).busy_data).throttle_cycles)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
            { let __old = ret; let __nv = (__old | (adreno_perfcounter_kernel_get(adreno_dev, (34 as i32), (((43 as i32)).wrapping_add(i)), (((((((&raw mut (*(adreno_dev)).gpmu_throttle_counters)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))); ret = __nv; __nv };
        }
    }
    { let mut __ret_do_once: bool = (!((!((ret) != 0))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Unable to get one or more clock throttling registers\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_a5xx_85();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
}

// source line 1269
unsafe extern "C" fn a5xx_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut a5xx_core: *const adreno_a5xx_core = to_a5xx_core(adreno_dev);
    let mut bit: u32 = 0 as u32;
    let mut ret: i32 = kgsl_mmu_start(device);
    if (ret) != 0 {
        return ret;
    }
    adreno_get_bus_counters(adreno_dev);
    adreno_perfcounter_restore(adreno_dev);
    if (((adreno_is_a530(adreno_dev)) != 0) && (((((*((*(adreno_dev)).gpucore)).features) & ((8 as u64)))) != 0)) {
        adreno_perfcounter_kernel_get(adreno_dev, (34 as i32), (27 as i32), (((&raw mut (*(adreno_dev)).lm_threshold_count)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    }
    kgsl_regwrite(device, (((2144 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3009 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3201 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3269 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3329 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3589 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3649 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3681 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3712 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3777 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3841 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((63504 as i32)) as u32), (((1 as i32)) as u32));
    _setup_throttling_counters(adreno_dev);
    kgsl_regmap_multi_write((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*(a5xx_core)).vbif, (((*(a5xx_core)).vbif_count) as i32));
    kgsl_regwrite(device, (((1135 as i32)) as u32), (4294967295 as u32));
    kgsl_regwrite(device, (((1131 as i32)) as u32), (((6 as i32)) as u32));
    kgsl_regwrite(device, (((147 as i32)) as u32), (((1 as i32)) as u32));
    if ((((((*(adreno_dev)).quirks) as u64)) & ((4 as u64)))) != 0 {
        kgsl_regwrite(device, (((156 as i32)) as u32), (4026531840 as u32));
        kgsl_regwrite(device, (((157 as i32)) as u32), (4294967295 as u32));
        kgsl_regwrite(device, (((158 as i32)) as u32), (4294967295 as u32));
        kgsl_regwrite(device, (((159 as i32)) as u32), (4294967295 as u32));
        kgsl_regwrite(device, (((160 as i32)) as u32), (4294967295 as u32));
        kgsl_regwrite(device, (((161 as i32)) as u32), (4294967295 as u32));
        kgsl_regwrite(device, (((162 as i32)) as u32), (4294967295 as u32));
        kgsl_regwrite(device, (((163 as i32)) as u32), (4294967295 as u32));
    }
    kgsl_regwrite(device, (((47 as i32)) as u32), (((1074003967 as i32)) as u32));
    kgsl_regwrite(device, (((1124 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3734 as i32)) as u32), (((2 as i32)) as u32));
    kgsl_regwrite(device, (((3721 as i32)) as u32), (4294901760 as u32));
    kgsl_regwrite(device, (((3722 as i32)) as u32), (((131071 as i32)) as u32));
    kgsl_regwrite(device, (((3719 as i32)) as u32), (4294901760 as u32));
    kgsl_regwrite(device, (((3720 as i32)) as u32), (((131071 as i32)) as u32));
    kgsl_regwrite(device, (((3723 as i32)) as u32), (((*(adreno_dev)).uche_gmem_base) as u32));
    kgsl_regwrite(device, (((3724 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((3725 as i32)) as u32), (((((((*(adreno_dev)).uche_gmem_base).wrapping_add((*((*(adreno_dev)).gpucore)).gmem_size))).wrapping_sub((((1 as i32)) as u64)))) as u32));
    kgsl_regwrite(device, (((3726 as i32)) as u32), (0 as u32));
    if (((adreno_is_a505_or_a506(adreno_dev)) != 0) || ((adreno_is_a508(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((2085 as i32)) as u32), (((32 as i32)) as u32));
        kgsl_regwrite(device, (((2086 as i32)) as u32), (((1024 as i32)) as u32));
        kgsl_regwrite(device, (((2080 as i32)) as u32), (((1073741872 as i32)) as u32));
        kgsl_regwrite(device, (((2079 as i32)) as u32), (((537922826 as i32)) as u32));
    } else {
        if (adreno_is_a510(adreno_dev)) != 0 {
            kgsl_regwrite(device, (((2085 as i32)) as u32), (((32 as i32)) as u32));
            kgsl_regwrite(device, (((2086 as i32)) as u32), (((32 as i32)) as u32));
            kgsl_regwrite(device, (((2080 as i32)) as u32), (((1073741872 as i32)) as u32));
            kgsl_regwrite(device, (((2079 as i32)) as u32), (((537922826 as i32)) as u32));
        } else {
            if (((adreno_is_a540(adreno_dev)) != 0) || ((adreno_is_a512(adreno_dev)) != 0)) {
                kgsl_regwrite(device, (((2085 as i32)) as u32), (((64 as i32)) as u32));
                kgsl_regwrite(device, (((2086 as i32)) as u32), (((1024 as i32)) as u32));
                kgsl_regwrite(device, (((2080 as i32)) as u32), (2147483744 as u32));
                kgsl_regwrite(device, (((2079 as i32)) as u32), (((1075845910 as i32)) as u32));
            } else {
                kgsl_regwrite(device, (((2085 as i32)) as u32), (((64 as i32)) as u32));
                kgsl_regwrite(device, (((2086 as i32)) as u32), (((64 as i32)) as u32));
                kgsl_regwrite(device, (((2080 as i32)) as u32), (2147483744 as u32));
                kgsl_regwrite(device, (((2079 as i32)) as u32), (((1075845910 as i32)) as u32));
            }
        }
    }
    if (((adreno_is_a505_or_a506(adreno_dev)) != 0) || ((adreno_is_a508(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((3328 as i32)) as u32), (((1074266112 as i32)) as u32));
    } else {
        if (((adreno_is_a510(adreno_dev)) != 0) || ((adreno_is_a512(adreno_dev)) != 0)) {
            kgsl_regwrite(device, (((3328 as i32)) as u32), ((((-2146435072i128) as i32)) as u32));
        } else {
            kgsl_regwrite(device, (((3328 as i32)) as u32), ((((-1071644672i128) as i32)) as u32));
        }
    }
    if ((((((*(adreno_dev)).quirks) as u64)) & ((1 as u64)))) != 0 {
        if ((adreno_compare_pfp_version(adreno_dev, (((6287479 as i32)) as u32))) >= ((0 as i32))) {
            kgsl_regrmw(device, (((3328 as i32)) as u32), (0 as u32), (((256 as i32)) as u32));
        }
    }
    if ((((((*(adreno_dev)).quirks) as u64)) & ((8 as u64)))) != 0 {
        kgsl_regrmw(device, (((3268 as i32)) as u32), (0 as u32), (((512 as i32)) as u32));
    }
    kgsl_regwrite(device, (((3713 as i32)) as u32), (((536870912 as u64)) as u32));
    kgsl_regwrite(device, (((2099 as i32)) as u32), (((33554432 as i32)) as u32));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if (!((adreno_active_count_get(adreno_dev)) != 0)) {
            kgsl_regwrite(device, (((148 as i32)) as u32), (((117440511 as i32)) as u32));
            kgsl_regwrite(device, (((104 as i32)) as u32), (0 as u32));
            kgsl_regwrite(device, (((105 as i32)) as u32), (0 as u32));
            kgsl_regwrite(device, (((106 as i32)) as u32), (0 as u32));
            kgsl_regwrite(device, (((107 as i32)) as u32), (0 as u32));
            kgsl_regwrite(device, (((108 as i32)) as u32), (0 as u32));
            kgsl_regwrite(device, (((109 as i32)) as u32), (0 as u32));
            kgsl_regwrite(device, (((110 as i32)) as u32), (0 as u32));
            kgsl_regwrite(device, (((111 as i32)) as u32), (0 as u32));
            kgsl_regwrite(device, (((103 as i32)) as u32), (0 as u32));
            kgsl_regwrite(device, (((1331 as i32)) as u32), (0 as u32));
        } else {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Active count failed while turning on ISDB\n\0".as_ptr()) as *const u8));
 };
        }
    } else {
        kgsl_regwrite(device, (((148 as i32)) as u32), (2801795071 as u32));
    }
    kgsl_regwrite(device, (((149 as i32)) as u32), (((63 as i32)) as u32));
    bit = (if ((*(adreno_dev)).highest_bank_bit) != 0 { (((((*(adreno_dev)).highest_bank_bit).wrapping_sub((((13 as i32)) as u32)))) & ((((3 as i32)) as u32))) } else { (0 as u32) });
    kgsl_regwrite(device, (((3842 as i32)) as u32), ((bit) << (((7 as i32)) as u32)));
    kgsl_regwrite(device, (((3270 as i32)) as u32), ((bit) << (((1 as i32)) as u32)));
    if (((adreno_is_a540(adreno_dev)) != 0) || ((adreno_is_a512(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((3727 as i32)) as u32), bit);
    }
    kgsl_regrmw(device, (((3680 as i32)) as u32), (0 as u32), (((1024 as i32)) as u32));
    if ((((((*(adreno_dev)).quirks) as u64)) & ((16 as u64)))) != 0 {
        kgsl_regrmw(device, (((3680 as i32)) as u32), (0 as u32), (((8388608 as i32)) as u32));
        kgsl_regrmw(device, (((3588 as i32)) as u32), (((262144 as i32)) as u32), (0 as u32));
    }
    if ((*(device)).mmu).secured {
        kgsl_regwrite(device, (((63491 as i32)) as u32), (0 as u32));
        kgsl_regwrite(device, (((63488 as i32)) as u32), (((4026531840 as u64)) as u32));
        kgsl_regwrite(device, (((63489 as i32)) as u32), (0 as u32));
        kgsl_regwrite(device, (((63490 as i32)) as u32), (({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((({ let __a: u32 = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu))).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu))).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu))).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (4294963200 as u32) } else { (((268435456 as i32)) as u32) }); let __b: u32 = (((4096 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)) << (((12 as i32)) as u32))) & ((4294963200 as u64))) } }) as u32));
    }
    a5xx_preemption_start(adreno_dev);
    a5xx_protect_init(adreno_dev);
    return (0 as i32);
}

// source line 1525
unsafe extern "C" fn _preemption_init(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut cmds: *mut u32, mut context: *mut kgsl_context) -> i32 {
    let mut cmds_orig: *mut u32 = cmds;
    let mut gpuaddr: u64 = (*((*(rb)).preemption_desc)).gpuaddr;
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_protected_mode(adreno_dev, cmds, (0 as i32))) as isize); cmds = __nv; __nv };
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type4_packet((((2110 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type4_packet((((2111 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_protected_mode(adreno_dev, cmds, (1 as i32))) as isize); cmds = __nv; __nv };
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((105 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((106 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((1 as i32)) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((28 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((1 as i32)) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((107 as i32)) as u32), (((4 as i32)) as u32));
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, (0 as u64))) as isize); cmds = __nv; __nv };
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((1 as i32)) as u32);
    return ((((((((cmds) as usize as isize).wrapping_sub((cmds_orig) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as i32);
}

// source line 1566
unsafe extern "C" fn a5xx_post_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rb: *mut adreno_ringbuffer = (*(adreno_dev)).cur_rb;
    if (((!((adreno_is_a530(adreno_dev)) != 0))) && ((!(adreno_is_preemption_enabled(adreno_dev))))) {
        return (0 as i32);
    }
    cmds = adreno_ringbuffer_allocspace(rb, (((42 as i32)) as u32));
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"error allocating preemtion init cmds\n\0".as_ptr()) as *const u8));
 };
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    start = cmds;
    if (adreno_is_a530(adreno_dev)) != 0 {
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_packet(adreno_dev, (70 as i32), (((1 as i32)) as u32));
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((15 as i32)) as u32);
    }
    if adreno_is_preemption_enabled(adreno_dev) {
        { let __old = cmds; let __nv = __old.wrapping_offset((_preemption_init(adreno_dev, rb, cmds, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) as isize); cmds = __nv; __nv };
        (*(rb))._wptr = (((((((*(rb))._wptr) as i64)).wrapping_sub((((((42 as i32)) as i64)).wrapping_sub(((((((cmds) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))))) as u32);
        ret = a5xx_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time), ((0 as i32)) != 0);
    } else {
        (*(rb))._wptr = (((((((*(rb))._wptr) as i64)).wrapping_sub((((((42 as i32)) as i64)).wrapping_sub(((((((cmds) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))))) as u32);
        ret = a5xx_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time), ((1 as i32)) != 0);
    }
    if (!((ret) != 0)) {
        ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
        if (ret) != 0 {
            a5xx_spin_idle_debug(adreno_dev, ((b"hw initialization failed to idle\n\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 1614
unsafe extern "C" fn a5xx_gpmu_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    a5xx_lm_init(adreno_dev);
    a5xx_enable_pc(adreno_dev);
    ret = a5xx_gpmu_start(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    a5xx_lm_enable(adreno_dev);
    return (0 as i32);
}

// source line 1633
unsafe extern "C" fn a5xx_zap_shader_resume(mut device: *mut kgsl_device) -> i32 {
    let mut ret: i32 = qcom_scm_set_remote_state((0 as u32), (((13 as i32)) as u32));
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"SCM zap resume call failed: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 1648
unsafe extern "C" fn a5xx_microcode_load(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pm4_fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((1 as i32)) as isize))) as *mut adreno_firmware);
    let mut pfp_fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    let mut a5xx_core: *const adreno_a5xx_core = to_a5xx_core(adreno_dev);
    let mut gpuaddr: u64 = (*((*(pm4_fw)).memdesc)).gpuaddr;
    kgsl_regwrite(device, (((2104 as i32)) as u32), ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2105 as i32)) as u32), ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    gpuaddr = (*((*(pfp_fw)).memdesc)).gpuaddr;
    kgsl_regwrite(device, (((2101 as i32)) as u32), ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2102 as i32)) as u32), ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    if (!(((*(device)).mmu).secured)) {
        return (0 as i32);
    }
    if ((((*(adreno_dev)).zap_loaded) != 0) && ((!(((((*((*(adreno_dev)).gpucore)).features) & ((16 as u64)))) != 0)))) {
        return a5xx_zap_shader_resume(device);
    }
    return adreno_zap_shader_load(adreno_dev, (*(a5xx_core)).zap_name);
}

// source line 1682
unsafe extern "C" fn _me_init_ucode_workarounds(mut adreno_dev: *mut adreno_device) -> i32 {
    match (((*((*(adreno_dev)).gpucore)).gpurev) as i128) {
        510 => '__kf_sw_1: {
            return (1 as i32);
        },
        505 | 506 | 530 => '__kf_sw_1: {
            return (11 as i32);
        },
        _ => '__kf_sw_1: {
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 1728
unsafe extern "C" fn a5xx_critical_packet_submit(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer) -> i32 {
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    if (!((critical_packet_constructed) != 0)) {
        return (0 as i32);
    }
    cmds = adreno_ringbuffer_allocspace(rb, (((4 as i32)) as u32));
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_mem_packet(adreno_dev, (63 as i32), (((2 as i32)) as u32), (((1 as i32)) as u32));
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, (*((*(adreno_dev)).critpkts)).gpuaddr)) as isize); cmds = __nv; __nv };
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = crit_pkts_dwords;
    ret = a5xx_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time), ((1 as i32)) != 0);
    if (!((ret) != 0)) {
        ret = adreno_spin_idle(adreno_dev, (((20 as i32)) as u32));
        if (ret) != 0 {
            a5xx_spin_idle_debug(adreno_dev, ((b"Critical packet submission failed to idle\n\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 1763
unsafe extern "C" fn a5xx_send_me_init(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer) -> i32 {
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    cmds = adreno_ringbuffer_allocspace(rb, (((9 as i32)) as u32));
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = cp_type7_packet((((72 as i32)) as u32), (((8 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((47 as u64)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((3 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((536870912 as i32)) as u32);
    {
        (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
    }
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = ((_me_init_ucode_workarounds(adreno_dev)) as u32);
    ret = a5xx_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time), ((1 as i32)) != 0);
    if (!((ret) != 0)) {
        ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
        if (ret) != 0 {
            a5xx_spin_idle_debug(adreno_dev, ((b"CP initialization failed to idle\n\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 1816
unsafe extern "C" fn a5xx_rb_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut addr: u64 = 0 as u64;
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            memset((*((*(rb)).buffer_desc)).hostptr, (170 as i32), (((32768 as i32)) as u64));
            kgsl_sharedmem_writel((((*(device)).scratch) as *const kgsl_memdesc), (((((*(rb)).id) as u64)).wrapping_mul((32u64))), (0 as u32));
            (*(rb)).wptr = (0 as u32);
            (*(rb))._wptr = (0 as u32);
            (*(rb)).wptr_preempt_end = (((!((0 as i32)))) as u32);
        }
    }
    rb = (*(adreno_dev)).cur_rb;
    addr = (((*((*(device)).scratch)).gpuaddr).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((32u64)))));
    kgsl_regwrite(device, (((2052 as i32)) as u32), ((((addr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2053 as i32)) as u32), ((((((addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2050 as i32)) as u32), (((134218252 as i32)) as u32));
    kgsl_regwrite(device, (((2048 as i32)) as u32), (((((*((*(rb)).buffer_desc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2049 as i32)) as u32), (((((((*((*(rb)).buffer_desc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    ret = a5xx_microcode_load(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    kgsl_regwrite(device, (((2098 as i32)) as u32), (0 as u32));
    ret = a5xx_send_me_init(adreno_dev, rb);
    if (ret) != 0 {
        return ret;
    }
    if ((((((*(adreno_dev)).quirks) as u64)) & ((2 as u64)))) != 0 {
        ret = a5xx_critical_packet_submit(adreno_dev, rb);
        if (ret) != 0 {
            return ret;
        }
    }
    if (!(((*(adreno_dev)).zap_loaded) != 0)) {
        kgsl_regwrite(device, (((62464 as i32)) as u32), (0 as u32));
    } else {
        cmds = adreno_ringbuffer_allocspace(rb, (((2 as i32)) as u32));
        if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
        }
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_packet(adreno_dev, (102 as i32), (((1 as i32)) as u32));
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
        ret = a5xx_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time), ((1 as i32)) != 0);
        if (!((ret) != 0)) {
            ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
            if (ret) != 0 {
                a5xx_spin_idle_debug(adreno_dev, ((b"Switch to unsecure failed to idle\n\0".as_ptr()) as *const u8));
                return ret;
            }
        }
    }
    ret = a5xx_gpmu_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    a5xx_post_start(adreno_dev);
    return (0 as i32);
}

// source line 1914
unsafe extern "C" fn a5xx_microcode_read(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pm4_fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((1 as i32)) as isize))) as *mut adreno_firmware);
    let mut pfp_fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    let mut a5xx_core: *const adreno_a5xx_core = to_a5xx_core(adreno_dev);
    ret = adreno_get_firmware(adreno_dev, (*(a5xx_core)).pm4fw_name, pm4_fw);
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_get_firmware(adreno_dev, (*(a5xx_core)).pfpfw_name, pfp_fw);
    if (ret) != 0 {
        return ret;
    }
    ret = _load_gpmu_firmware(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    _load_regfile(adreno_dev);
    return ret;
}

// source line 1958
unsafe extern "C" fn a5xx_cp_hw_err_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status1: u32 = 0 as u32;
    let mut status2: u32 = 0 as u32;
    kgsl_regread(device, (((2840 as i32)) as u32), (((&raw mut (status1))) as *mut u32));
    if (((((status1) as u64)) & ((1 as u64)))) != 0 {
        let mut val: u32 = 0 as u32;
        kgsl_regwrite(device, (((2056 as i32)) as u32), (0 as u32));
        kgsl_regread(device, (((2057 as i32)) as u32), (((&raw mut (val))) as *mut u32));
        kgsl_regread(device, (((2057 as i32)) as u32), (((&raw mut (val))) as *mut u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"ringbuffer opcode error | possible opcode=0x%8.8X\n\0".as_ptr()) as *const u8), val);
 };
            }
        }
    }
    if (((((status1) as u64)) & ((2 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"ringbuffer reserved bit error interrupt\n\0".as_ptr()) as *const u8));
 };
        }
    }
    if (((((status1) as u64)) & ((4 as u64)))) != 0 {
        kgsl_regread(device, (((2842 as i32)) as u32), (((&raw mut (status2))) as *mut u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP | Ringbuffer HW fault | status=%x\n\0".as_ptr()) as *const u8), status2);
 };
            }
        }
    }
    if (((((status1) as u64)) & ((8 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP | DMA error\n\0".as_ptr()) as *const u8));
 };
        }
    }
    if (((((status1) as u64)) & ((16 as u64)))) != 0 {
        kgsl_regread(device, (((2844 as i32)) as u32), (((&raw mut (status2))) as *mut u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP | Protected mode error| %s | addr=%x | status=%x\n\0".as_ptr()) as *const u8), (if (((status2) & ((((16777216 as i32)) as u32)))) != 0 { ((b"WRITE\0".as_ptr()) as *mut u8) } else { ((b"READ\0".as_ptr()) as *mut u8) }), ((((status2) & ((((1048575 as i32)) as u32)))) >> (((2 as i32)) as u32)), status2);
 };
            }
        }
    }
    if (((((status1) as u64)) & ((32 as u64)))) != 0 {
        kgsl_regread(device, (((2843 as i32)) as u32), (((&raw mut (status2))) as *mut u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"ringbuffer AHB error interrupt | status=%x\n\0".as_ptr()) as *const u8), status2);
 };
            }
        }
    }
}

// source line 2007
unsafe extern "C" fn a5xx_err_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut reg: u32 = 0 as u32;
    match ((bit) as i128) {
        1 => '__kf_sw_1: {
            {
                kgsl_regread(device, (((1268 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM | AHB bus error | %s | addr=%x | ports=%x:%x\n\0".as_ptr()) as *const u8), (if (((reg) & ((((268435456 as i32)) as u32)))) != 0 { ((b"WRITE\0".as_ptr()) as *mut u8) } else { ((b"READ\0".as_ptr()) as *mut u8) }), ((((reg) & ((((1048575 as i32)) as u32)))) >> (((2 as i32)) as u32)), ((((reg) >> (((20 as i32)) as u32))) & ((((3 as i32)) as u32))), ((((reg) >> (((24 as i32)) as u32))) & ((((15 as i32)) as u32))));
 };
                    }
                }
                kgsl_regwrite(device, (((150 as i32)) as u32), (((16 as i32)) as u32));
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: AHB transfer timeout\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            kgsl_regread(device, (((1264 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM | ME master split timeout | status=%x\n\0".as_ptr()) as *const u8), reg);
 };
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            kgsl_regread(device, (((1265 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM | PFP master split timeout | status=%x\n\0".as_ptr()) as *const u8), reg);
 };
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: ME master split timeout\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: ATB ASYNC overflow\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: ATB bus overflow\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"UCHE: Out of bounds access\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"UCHE: Trap interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"GPMU: Voltage droop\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"Unknown interrupt %d\n\0".as_ptr()) as *const u8), bit);
 };
                }
            }
        },
    }
}

// source line 2075
unsafe extern "C" fn a5xx_irq_storm_worker(mut work: *mut work_struct) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((13048 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            kgsl_regwrite(device, (((55 as i32)) as u32), (((1048576 as u64)) as u32));
            kgsl_regread(device, (((1249 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        }
        if !((((((status) as u64)) & ((1048576 as u64)))) != 0) { break '__kf_loop_1; }
    }
    { let __lp = ((&raw mut (*(adreno_dev)).irq_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1048576 as u64)) as u32))); *__lp = __nv; __nv };
    kgsl_regwrite(device, (((56 as i32)) as u32), (*(adreno_dev)).irq_mask);
    clear_bit((((13 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"Re-enabled A5XX_INT_CP_CACHE_FLUSH_TS\n\0".as_ptr()) as *const u8));
 };
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    adreno_scheduler_queue(adreno_dev);
}

// source line 2103
unsafe extern "C" fn a5xx_cp_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut cur: u32 = 0 as u32;
    static mut count: u32 = 0 as u32;
    static mut prev: u32 = 0 as u32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    kgsl_sharedmem_readl((((*(device)).memstore) as *const kgsl_memdesc), (((&raw mut (cur))) as *mut u32), (24 as u64));
    if ((prev) == (cur)) {
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        if ((count) == ((((2 as i32)) as u32))) {
            set_bit((((13 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
            { let __lp = ((&raw mut (*(adreno_dev)).irq_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); *__lp = __nv; __nv };
            kgsl_regwrite(device, (((56 as i32)) as u32), (*(adreno_dev)).irq_mask);
            kgsl_schedule_work((((&raw mut (*(adreno_dev)).irq_storm_work)) as *mut work_struct));
            return;
        }
    } else {
        count = (0 as u32);
        prev = cur;
    }
    a5xx_preemption_trigger(adreno_dev);
    adreno_scheduler_queue(adreno_dev);
}

// source line 2163
unsafe extern "C" fn a5xx_gpmu_int_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut reg: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    kgsl_regread(device, (((43222 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    if (((((reg) as u64)) & ((!((2147483711 as u64)))))) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_gpmu_int_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"GPMU: Unknown IRQ mask 0x%08lx in 0x%08x\n\0".as_ptr()) as *const u8), ((((reg) as u64)) & ((!((2147483711 as u64))))), reg);
 };
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            let __kf_sw_s_2: usize = match ((((((reg) as u64)) & ((((1 as u64)) << ((i) as u32))))) as i128) {
                2147483648 => 0,
                1 => 1,
                2 => 2,
                4 => 3,
                8 => 4,
                16 => 5,
                32 => 6,
                _ => 7,
            };
            '__kf_sw_2: {
                if __kf_sw_s_2 <= 0 {
                    if test_and_clear_bit((((11 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64)) {
                        kgsl_regwrite(device, (((43224 as i32)) as u32), (((1 as i32)) as u32));
                        kgsl_schedule_work((((&raw mut (*(adreno_dev)).gpmu_work)) as *mut work_struct));
                    }
                }
                if __kf_sw_s_2 <= 6 {
                    {
                        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a5xx_gpmu_int_callback\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"GPMU: interrupt %s(%08lx)\n\0".as_ptr()) as *const u8), (*((((&raw mut (gpmu_int_msg))) as *mut *const u8)).wrapping_offset((i) as isize)), (((1 as u64)) << ((i) as u32)));
 };
                        }
                    }
                    break '__kf_sw_2;
                }
            }
        }
    }
}

// source line 2211
unsafe extern "C" fn a5x_gpc_err_int_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: GPC error\n\0".as_ptr()) as *const u8));
 };
    adreno_irqctrl(adreno_dev, (0 as i32));
    adreno_scheduler_fault(adreno_dev, (((1 as u64)) as u32));
}

// source line 2228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a5xx_read_alwayson(mut adreno_dev: *mut adreno_device) -> u64 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut lo: u32 = (0 as u32);
    let mut hi: u32 = (0 as u32);
    kgsl_regread(device, (((1234 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
    if (adreno_is_a540(adreno_dev)) != 0 {
        kgsl_regread(device, (((1235 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    }
    return ((((((hi) as u64)) << (((32 as i32)) as u32))) | (((lo) as u64)));
}

// source line 2288
unsafe extern "C" fn a5xx_irq_handler(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    kgsl_regread(device, (((1249 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regwrite(device, (((55 as i32)) as u32), ((status) & ((((!((1 as i32)))) as u32))));
    ret = adreno_irq_callbacks(adreno_dev, (((&raw const (a5xx_irq_funcs))) as *const adreno_irq_funcs), status);
    trace_kgsl_a5xx_irq_status(adreno_dev, status);
    if (((status) & ((((1 as i32)) as u32)))) != 0 {
        kgsl_regwrite(device, (((55 as i32)) as u32), (((1 as i32)) as u32));
    }
    return ret;
}

// source line 2317
unsafe extern "C" fn a5xx_hw_isidle(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    if (adreno_is_a540(adreno_dev)) != 0 {
        udelay((((5 as i32)) as u64));
    }
    kgsl_regread(device, (((1269 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    if (((status) & ((4294967294 as u32)))) != 0 {
        return ((0 as i32)) != 0;
    }
    kgsl_regread(device, (((1249 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    return (!((((((status) & ((*(adreno_dev)).irq_mask))) != 0) || ((atomic_read((((((&raw mut (*(adreno_dev)).pending_irq_refcnt)) as *mut atomic_t)) as *const atomic_t))) != 0))));
}

// source line 2341
unsafe extern "C" fn a5xx_clear_pending_transactions(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut mask: u32 = (((15 as i32)) as u32);
    let mut ret: i32 = 0 as i32;
    kgsl_regwrite(device, (((12416 as i32)) as u32), mask);
    ret = adreno_wait_for_halt_ack(device, (12417 as i32), mask);
    kgsl_regwrite(device, (((12416 as i32)) as u32), (0 as u32));
    return ret;
}

// source line 2354
unsafe extern "C" fn a5xx_is_hw_collapsible(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut reg: u32 = 0 as u32;
    if (!(adreno_isidle(adreno_dev))) {
        return ((0 as i32)) != 0;
    }
    if (!((*(adreno_dev)).sptp_pc_enabled)) {
        return ((1 as i32)) != 0;
    }
    kgsl_regread(device, (((43147 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    if (((((reg) as u64)) & ((1048576 as u64)))) != 0 {
        return ((0 as i32)) != 0;
    }
    kgsl_regread(device, (((43149 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    return (!((((((reg) as u64)) & ((1048576 as u64)))) != 0));
}

// source line 2372
unsafe extern "C" fn a5xx_remove(mut adreno_dev: *mut adreno_device) {
    if adreno_preemption_feature_set(adreno_dev) {
        timer_delete((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
    }
}

// source line 2378
unsafe extern "C" fn a5xx_power_stats(mut adreno_dev: *mut adreno_device, mut stats: *mut kgsl_power_stats) {
    static mut rbbm0_hi: u32 = 0 as u32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut freq: i64 = (({ let __a: u64 = kgsl_pwrctrl_active_freq((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl)); let __b: u64 = (((1000000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i64);
    let mut busy: *mut adreno_busy_data = (((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data);
    let mut gpu_busy: i64 = (0 as i64);
    let mut lo: u32 = 0 as u32;
    let mut hi: u32 = 0 as u32;
    let mut adj: i64 = 0 as i64;
    kgsl_regread(device, (((944 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
    kgsl_regread(device, (((945 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    if ((*(busy)).gpu_busy) != 0 {
        if ((lo) < ((*(busy)).gpu_busy)) {
            if ((hi) == (rbbm0_hi)) {
                {
                    #[unsafe(link_section = ".data..read_mostly")]
                    #[used(compiler)]
                    static mut __print_once: bool = false;
                    if (!(__print_once)) {
                        __print_once = ((1 as i32)) != 0;
                        { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"abmormal value from RBBM_0 perfcounter: %x %x\n\0".as_ptr()) as *const u8), lo, (*(busy)).gpu_busy);
 };
                    }
                }
                gpu_busy = (0 as i64);
            } else {
                gpu_busy = (((((((!((0 as u32)))).wrapping_sub((*(busy)).gpu_busy))).wrapping_add(lo))) as i64);
                rbbm0_hi = hi;
            }
        } else {
            gpu_busy = ((((lo).wrapping_sub((*(busy)).gpu_busy))) as i64);
        }
    } else {
        gpu_busy = (0 as i64);
        rbbm0_hi = (0 as u32);
    }
    (*(busy)).gpu_busy = lo;
    adj = a5xx_read_throttling_counters(adreno_dev);
    if (((adj).wrapping_neg()) <= (gpu_busy)) {
        { let __old = gpu_busy; let __nv = __old.wrapping_add(adj); gpu_busy = __nv; __nv };
    } else {
        gpu_busy = (0 as i64);
    }
    (*(stats)).busy_time = (({ let __a: i64 = gpu_busy; let __b: i64 = freq; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    if (((adreno_is_a530(adreno_dev)) != 0) && (((*(adreno_dev)).lm_threshold_count) != 0)) {
        kgsl_regread(device, (*(adreno_dev)).lm_threshold_count, (((&raw mut (*(adreno_dev)).lm_threshold_cross)) as *mut u32));
    } else {
        if (adreno_is_a540(adreno_dev)) != 0 {
            (*(adreno_dev)).lm_threshold_cross = ((adj) as u32);
        }
    }
    if (!(((*(device)).pwrctrl).bus_control)) {
        return;
    }
    (*(stats)).ram_time = ((counter_delta(device, (*(adreno_dev)).ram_cycles_lo, (((&raw mut (*(busy)).bif_ram_cycles)) as *mut u32))) as u64);
    (*(stats)).ram_wait = ((counter_delta(device, (*(adreno_dev)).starved_ram_lo, (((&raw mut (*(busy)).bif_starved_ram)) as *mut u32))) as u64);
}

