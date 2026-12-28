// ===========================================================================
// LAYER 1: Module Core Logic — cds_regdomain
// Source: qcom/opensource/wlan/qcacld-3.0/core/cds/src/cds_regdomain.c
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
    pub static g_reg_dmn_pairs: [reg_dmn_pair; 61] = unsafe { { let mut __init: [reg_dmn_pair; 61] = core::mem::zeroed();
__init[0].reg_dmn_pair = (0 as u16);
__init[0].reg_dmn_5ghz = (((8 as i32)) as u16);
__init[0].reg_dmn_2ghz = (0 as u16);
__init[0].single_cc = (0 as u16);
__init[1].reg_dmn_pair = (((3 as i32)) as u16);
__init[1].reg_dmn_5ghz = (0 as u16);
__init[1].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[1].single_cc = (0 as u16);
__init[2].reg_dmn_pair = (((16 as i32)) as u16);
__init[2].reg_dmn_5ghz = (((1 as i32)) as u16);
__init[2].reg_dmn_2ghz = (0 as u16);
__init[2].single_cc = (0 as u16);
__init[3].reg_dmn_pair = (((17 as i32)) as u16);
__init[3].reg_dmn_5ghz = (((1 as i32)) as u16);
__init[3].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[3].single_cc = (0 as u16);
__init[4].reg_dmn_pair = (((33 as i32)) as u16);
__init[4].reg_dmn_5ghz = (((2 as i32)) as u16);
__init[4].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[4].single_cc = (0 as u16);
__init[5].reg_dmn_pair = (((34 as i32)) as u16);
__init[5].reg_dmn_5ghz = (((2 as i32)) as u16);
__init[5].reg_dmn_2ghz = (((6 as i32)) as u16);
__init[5].single_cc = (0 as u16);
__init[6].reg_dmn_pair = (((32 as i32)) as u16);
__init[6].reg_dmn_5ghz = (((2 as i32)) as u16);
__init[6].reg_dmn_2ghz = (0 as u16);
__init[6].single_cc = (0 as u16);
__init[7].reg_dmn_pair = (((58 as i32)) as u16);
__init[7].reg_dmn_5ghz = (((3 as i32)) as u16);
__init[7].reg_dmn_2ghz = (0 as u16);
__init[7].single_cc = (0 as u16);
__init[8].reg_dmn_pair = (((59 as i32)) as u16);
__init[8].reg_dmn_5ghz = (((3 as i32)) as u16);
__init[8].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[8].single_cc = (0 as u16);
__init[9].reg_dmn_pair = (((63 as i32)) as u16);
__init[9].reg_dmn_5ghz = (((3 as i32)) as u16);
__init[9].reg_dmn_2ghz = (((6 as i32)) as u16);
__init[9].single_cc = (0 as u16);
__init[10].reg_dmn_pair = (((18 as i32)) as u16);
__init[10].reg_dmn_5ghz = (((4 as i32)) as u16);
__init[10].reg_dmn_2ghz = (0 as u16);
__init[10].single_cc = (0 as u16);
__init[11].reg_dmn_pair = (((19 as i32)) as u16);
__init[11].reg_dmn_5ghz = (((5 as i32)) as u16);
__init[11].reg_dmn_2ghz = (0 as u16);
__init[11].single_cc = (0 as u16);
__init[12].reg_dmn_pair = (((20 as i32)) as u16);
__init[12].reg_dmn_5ghz = (((6 as i32)) as u16);
__init[12].reg_dmn_2ghz = (0 as u16);
__init[12].single_cc = (0 as u16);
__init[13].reg_dmn_pair = (((21 as i32)) as u16);
__init[13].reg_dmn_5ghz = (((7 as i32)) as u16);
__init[13].reg_dmn_2ghz = (0 as u16);
__init[13].single_cc = (0 as u16);
__init[14].reg_dmn_pair = (((22 as i32)) as u16);
__init[14].reg_dmn_5ghz = (((8 as i32)) as u16);
__init[14].reg_dmn_2ghz = (0 as u16);
__init[14].single_cc = (0 as u16);
__init[15].reg_dmn_pair = (((35 as i32)) as u16);
__init[15].reg_dmn_5ghz = (((6 as i32)) as u16);
__init[15].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[15].single_cc = (0 as u16);
__init[16].reg_dmn_pair = (((23 as i32)) as u16);
__init[16].reg_dmn_5ghz = (((9 as i32)) as u16);
__init[16].reg_dmn_2ghz = (0 as u16);
__init[16].single_cc = (0 as u16);
__init[17].reg_dmn_pair = (((24 as i32)) as u16);
__init[17].reg_dmn_5ghz = (((10 as i32)) as u16);
__init[17].reg_dmn_2ghz = (0 as u16);
__init[17].single_cc = (0 as u16);
__init[18].reg_dmn_pair = (((25 as i32)) as u16);
__init[18].reg_dmn_5ghz = (((11 as i32)) as u16);
__init[18].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[18].single_cc = (0 as u16);
__init[19].reg_dmn_pair = (((228 as i32)) as u16);
__init[19].reg_dmn_5ghz = (((12 as i32)) as u16);
__init[19].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[19].single_cc = (0 as u16);
__init[20].reg_dmn_pair = (((230 as i32)) as u16);
__init[20].reg_dmn_5ghz = (((13 as i32)) as u16);
__init[20].reg_dmn_2ghz = (((5 as i32)) as u16);
__init[20].single_cc = (0 as u16);
__init[21].reg_dmn_pair = (((55 as i32)) as u16);
__init[21].reg_dmn_5ghz = (((22 as i32)) as u16);
__init[21].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[21].single_cc = (0 as u16);
__init[22].reg_dmn_pair = (((54 as i32)) as u16);
__init[22].reg_dmn_5ghz = (((24 as i32)) as u16);
__init[22].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[22].single_cc = (0 as u16);
__init[23].reg_dmn_pair = (((48 as i32)) as u16);
__init[23].reg_dmn_5ghz = (((25 as i32)) as u16);
__init[23].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[23].single_cc = (0 as u16);
__init[24].reg_dmn_pair = (((60 as i32)) as u16);
__init[24].reg_dmn_5ghz = (((25 as i32)) as u16);
__init[24].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[24].single_cc = (0 as u16);
__init[25].reg_dmn_pair = (((61 as i32)) as u16);
__init[25].reg_dmn_5ghz = (((28 as i32)) as u16);
__init[25].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[25].single_cc = (0 as u16);
__init[26].reg_dmn_pair = (((62 as i32)) as u16);
__init[26].reg_dmn_5ghz = (((29 as i32)) as u16);
__init[26].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[26].single_cc = (0 as u16);
__init[27].reg_dmn_pair = (((66 as i32)) as u16);
__init[27].reg_dmn_5ghz = (((46 as i32)) as u16);
__init[27].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[27].single_cc = (0 as u16);
__init[28].reg_dmn_pair = (((69 as i32)) as u16);
__init[28].reg_dmn_5ghz = (((44 as i32)) as u16);
__init[28].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[28].single_cc = (0 as u16);
__init[29].reg_dmn_pair = (((77 as i32)) as u16);
__init[29].reg_dmn_5ghz = (((44 as i32)) as u16);
__init[29].reg_dmn_2ghz = (0 as u16);
__init[29].single_cc = (0 as u16);
__init[30].reg_dmn_pair = (((86 as i32)) as u16);
__init[30].reg_dmn_5ghz = (((44 as i32)) as u16);
__init[30].reg_dmn_2ghz = (((6 as i32)) as u16);
__init[30].single_cc = (0 as u16);
__init[31].reg_dmn_pair = (((82 as i32)) as u16);
__init[31].reg_dmn_5ghz = (((43 as i32)) as u16);
__init[31].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[31].single_cc = (0 as u16);
__init[32].reg_dmn_pair = (((85 as i32)) as u16);
__init[32].reg_dmn_5ghz = (((43 as i32)) as u16);
__init[32].reg_dmn_2ghz = (((6 as i32)) as u16);
__init[32].single_cc = (0 as u16);
__init[33].reg_dmn_pair = (((91 as i32)) as u16);
__init[33].reg_dmn_5ghz = (((48 as i32)) as u16);
__init[33].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[33].single_cc = (0 as u16);
__init[34].reg_dmn_pair = (((92 as i32)) as u16);
__init[34].reg_dmn_5ghz = (((49 as i32)) as u16);
__init[34].reg_dmn_2ghz = (0 as u16);
__init[34].single_cc = (0 as u16);
__init[35].reg_dmn_pair = (((93 as i32)) as u16);
__init[35].reg_dmn_5ghz = (((50 as i32)) as u16);
__init[35].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[35].single_cc = (0 as u16);
__init[36].reg_dmn_pair = (((94 as i32)) as u16);
__init[36].reg_dmn_5ghz = (((51 as i32)) as u16);
__init[36].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[36].single_cc = (0 as u16);
__init[37].reg_dmn_pair = (((95 as i32)) as u16);
__init[37].reg_dmn_5ghz = (((52 as i32)) as u16);
__init[37].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[37].single_cc = (0 as u16);
__init[38].reg_dmn_pair = (((81 as i32)) as u16);
__init[38].reg_dmn_5ghz = (((54 as i32)) as u16);
__init[38].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[38].single_cc = (0 as u16);
__init[39].reg_dmn_pair = (((90 as i32)) as u16);
__init[39].reg_dmn_5ghz = (((55 as i32)) as u16);
__init[39].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[39].single_cc = (0 as u16);
__init[40].reg_dmn_pair = (((87 as i32)) as u16);
__init[40].reg_dmn_5ghz = (((56 as i32)) as u16);
__init[40].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[40].single_cc = (0 as u16);
__init[41].reg_dmn_pair = (((89 as i32)) as u16);
__init[41].reg_dmn_5ghz = (((57 as i32)) as u16);
__init[41].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[41].single_cc = (0 as u16);
__init[42].reg_dmn_pair = (((112 as i32)) as u16);
__init[42].reg_dmn_5ghz = (((58 as i32)) as u16);
__init[42].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[42].single_cc = (0 as u16);
__init[43].reg_dmn_pair = (((224 as i32)) as u16);
__init[43].reg_dmn_5ghz = (((59 as i32)) as u16);
__init[43].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[43].single_cc = (0 as u16);
__init[44].reg_dmn_pair = (((229 as i32)) as u16);
__init[44].reg_dmn_5ghz = (((62 as i32)) as u16);
__init[44].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[44].single_cc = (0 as u16);
__init[45].reg_dmn_pair = (((227 as i32)) as u16);
__init[45].reg_dmn_5ghz = (((61 as i32)) as u16);
__init[45].reg_dmn_2ghz = (((7 as i32)) as u16);
__init[45].single_cc = (0 as u16);
__init[46].reg_dmn_pair = (((96 as i32)) as u16);
__init[46].reg_dmn_5ghz = (((96 as i32)) as u16);
__init[46].reg_dmn_2ghz = (((96 as i32)) as u16);
__init[46].single_cc = (0 as u16);
__init[47].reg_dmn_pair = (((97 as i32)) as u16);
__init[47].reg_dmn_5ghz = (((97 as i32)) as u16);
__init[47].reg_dmn_2ghz = (((97 as i32)) as u16);
__init[47].single_cc = (0 as u16);
__init[48].reg_dmn_pair = (((98 as i32)) as u16);
__init[48].reg_dmn_5ghz = (((98 as i32)) as u16);
__init[48].reg_dmn_2ghz = (((98 as i32)) as u16);
__init[48].single_cc = (0 as u16);
__init[49].reg_dmn_pair = (((99 as i32)) as u16);
__init[49].reg_dmn_5ghz = (((99 as i32)) as u16);
__init[49].reg_dmn_2ghz = (((99 as i32)) as u16);
__init[49].single_cc = (0 as u16);
__init[50].reg_dmn_pair = (((100 as i32)) as u16);
__init[50].reg_dmn_5ghz = (((100 as i32)) as u16);
__init[50].reg_dmn_2ghz = (((100 as i32)) as u16);
__init[50].single_cc = (0 as u16);
__init[51].reg_dmn_pair = (((101 as i32)) as u16);
__init[51].reg_dmn_5ghz = (((101 as i32)) as u16);
__init[51].reg_dmn_2ghz = (((101 as i32)) as u16);
__init[51].single_cc = (0 as u16);
__init[52].reg_dmn_pair = (((102 as i32)) as u16);
__init[52].reg_dmn_5ghz = (((102 as i32)) as u16);
__init[52].reg_dmn_2ghz = (((102 as i32)) as u16);
__init[52].single_cc = (0 as u16);
__init[53].reg_dmn_pair = (((103 as i32)) as u16);
__init[53].reg_dmn_5ghz = (((103 as i32)) as u16);
__init[53].reg_dmn_2ghz = (((103 as i32)) as u16);
__init[53].single_cc = (0 as u16);
__init[54].reg_dmn_pair = (((104 as i32)) as u16);
__init[54].reg_dmn_5ghz = (((104 as i32)) as u16);
__init[54].reg_dmn_2ghz = (((104 as i32)) as u16);
__init[54].single_cc = (0 as u16);
__init[55].reg_dmn_pair = (((105 as i32)) as u16);
__init[55].reg_dmn_5ghz = (((105 as i32)) as u16);
__init[55].reg_dmn_2ghz = (((105 as i32)) as u16);
__init[55].single_cc = (0 as u16);
__init[56].reg_dmn_pair = (((106 as i32)) as u16);
__init[56].reg_dmn_5ghz = (((106 as i32)) as u16);
__init[56].reg_dmn_2ghz = (((106 as i32)) as u16);
__init[56].single_cc = (0 as u16);
__init[57].reg_dmn_pair = (((107 as i32)) as u16);
__init[57].reg_dmn_5ghz = (((107 as i32)) as u16);
__init[57].reg_dmn_2ghz = (((107 as i32)) as u16);
__init[57].single_cc = (0 as u16);
__init[58].reg_dmn_pair = (((108 as i32)) as u16);
__init[58].reg_dmn_5ghz = (((108 as i32)) as u16);
__init[58].reg_dmn_2ghz = (((108 as i32)) as u16);
__init[58].single_cc = (0 as u16);
__init[59].reg_dmn_pair = (((136 as i32)) as u16);
__init[59].reg_dmn_5ghz = (((71 as i32)) as u16);
__init[59].reg_dmn_2ghz = (((2 as i32)) as u16);
__init[59].single_cc = (((4015 as i32)) as u16);
__init[60].reg_dmn_pair = (((135 as i32)) as u16);
__init[60].reg_dmn_5ghz = (((71 as i32)) as u16);
__init[60].reg_dmn_2ghz = (((1 as i32)) as u16);
__init[60].single_cc = (0 as u16);
__init } };
    pub static g_all_countries: [country_code_to_reg_dmn; 172] = unsafe { { let mut __init: [country_code_to_reg_dmn; 172] = core::mem::zeroed();
__init[0].country_code = (((4 as i32)) as u16);
__init[0].reg_dmn_pair = (((55 as i32)) as u16);
__init[0].alpha2 = ((b"AF\0".as_ptr()) as *const u8);
__init[0].name = ((b"AFGHANISTAN\0".as_ptr()) as *const u8);
__init[1].country_code = (((8 as i32)) as u16);
__init[1].reg_dmn_pair = (((55 as i32)) as u16);
__init[1].alpha2 = ((b"AL\0".as_ptr()) as *const u8);
__init[1].name = ((b"ALBANIA\0".as_ptr()) as *const u8);
__init[2].country_code = (((12 as i32)) as u16);
__init[2].reg_dmn_pair = (((90 as i32)) as u16);
__init[2].alpha2 = ((b"DZ\0".as_ptr()) as *const u8);
__init[2].name = ((b"ALGERIA\0".as_ptr()) as *const u8);
__init[3].country_code = (((16 as i32)) as u16);
__init[3].reg_dmn_pair = (((58 as i32)) as u16);
__init[3].alpha2 = ((b"AS\0".as_ptr()) as *const u8);
__init[3].name = ((b"AMERICAN SAMOA\0".as_ptr()) as *const u8);
__init[4].country_code = (((660 as i32)) as u16);
__init[4].reg_dmn_pair = (((55 as i32)) as u16);
__init[4].alpha2 = ((b"AI\0".as_ptr()) as *const u8);
__init[4].name = ((b"ANGUILLA\0".as_ptr()) as *const u8);
__init[5].country_code = (((32 as i32)) as u16);
__init[5].reg_dmn_pair = (((224 as i32)) as u16);
__init[5].alpha2 = ((b"AR\0".as_ptr()) as *const u8);
__init[5].name = ((b"ARGENTINA\0".as_ptr()) as *const u8);
__init[6].country_code = (((51 as i32)) as u16);
__init[6].reg_dmn_pair = (((48 as i32)) as u16);
__init[6].alpha2 = ((b"AM\0".as_ptr()) as *const u8);
__init[6].name = ((b"ARMENIA\0".as_ptr()) as *const u8);
__init[7].country_code = (((533 as i32)) as u16);
__init[7].reg_dmn_pair = (((55 as i32)) as u16);
__init[7].alpha2 = ((b"AW\0".as_ptr()) as *const u8);
__init[7].name = ((b"ARUBA\0".as_ptr()) as *const u8);
__init[8].country_code = (((36 as i32)) as u16);
__init[8].reg_dmn_pair = (((35 as i32)) as u16);
__init[8].alpha2 = ((b"AU\0".as_ptr()) as *const u8);
__init[8].name = ((b"AUSTRALIA\0".as_ptr()) as *const u8);
__init[9].country_code = (((40 as i32)) as u16);
__init[9].reg_dmn_pair = (((55 as i32)) as u16);
__init[9].alpha2 = ((b"AT\0".as_ptr()) as *const u8);
__init[9].name = ((b"AUSTRIA\0".as_ptr()) as *const u8);
__init[10].country_code = (((31 as i32)) as u16);
__init[10].reg_dmn_pair = (((48 as i32)) as u16);
__init[10].alpha2 = ((b"AZ\0".as_ptr()) as *const u8);
__init[10].name = ((b"AZERBAIJAN\0".as_ptr()) as *const u8);
__init[11].country_code = (((44 as i32)) as u16);
__init[11].reg_dmn_pair = (((59 as i32)) as u16);
__init[11].alpha2 = ((b"BS\0".as_ptr()) as *const u8);
__init[11].name = ((b"BAHAMAS\0".as_ptr()) as *const u8);
__init[12].country_code = (((48 as i32)) as u16);
__init[12].reg_dmn_pair = (((89 as i32)) as u16);
__init[12].alpha2 = ((b"BH\0".as_ptr()) as *const u8);
__init[12].name = ((b"BAHRAIN\0".as_ptr()) as *const u8);
__init[13].country_code = (((50 as i32)) as u16);
__init[13].reg_dmn_pair = (((82 as i32)) as u16);
__init[13].alpha2 = ((b"BD\0".as_ptr()) as *const u8);
__init[13].name = ((b"BANGLADESH\0".as_ptr()) as *const u8);
__init[14].country_code = (((52 as i32)) as u16);
__init[14].reg_dmn_pair = (((33 as i32)) as u16);
__init[14].alpha2 = ((b"BB\0".as_ptr()) as *const u8);
__init[14].name = ((b"BARBADOS\0".as_ptr()) as *const u8);
__init[15].country_code = (((112 as i32)) as u16);
__init[15].reg_dmn_pair = (((55 as i32)) as u16);
__init[15].alpha2 = ((b"BY\0".as_ptr()) as *const u8);
__init[15].name = ((b"BELARUS\0".as_ptr()) as *const u8);
__init[16].country_code = (((56 as i32)) as u16);
__init[16].reg_dmn_pair = (((55 as i32)) as u16);
__init[16].alpha2 = ((b"BE\0".as_ptr()) as *const u8);
__init[16].name = ((b"BELGIUM\0".as_ptr()) as *const u8);
__init[17].country_code = (((84 as i32)) as u16);
__init[17].reg_dmn_pair = (((61 as i32)) as u16);
__init[17].alpha2 = ((b"BZ\0".as_ptr()) as *const u8);
__init[17].name = ((b"BELIZE\0".as_ptr()) as *const u8);
__init[18].country_code = (((60 as i32)) as u16);
__init[18].reg_dmn_pair = (((58 as i32)) as u16);
__init[18].alpha2 = ((b"BM\0".as_ptr()) as *const u8);
__init[18].name = ((b"BERMUDA\0".as_ptr()) as *const u8);
__init[19].country_code = (((64 as i32)) as u16);
__init[19].reg_dmn_pair = (((55 as i32)) as u16);
__init[19].alpha2 = ((b"BT\0".as_ptr()) as *const u8);
__init[19].name = ((b"BHUTAN\0".as_ptr()) as *const u8);
__init[20].country_code = (((68 as i32)) as u16);
__init[20].reg_dmn_pair = (((93 as i32)) as u16);
__init[20].alpha2 = ((b"BO\0".as_ptr()) as *const u8);
__init[20].name = ((b"BOLIVIA\0".as_ptr()) as *const u8);
__init[21].country_code = (((70 as i32)) as u16);
__init[21].reg_dmn_pair = (((55 as i32)) as u16);
__init[21].alpha2 = ((b"BA\0".as_ptr()) as *const u8);
__init[21].name = ((b"BOSNIA AND HERZEGOVINA\0".as_ptr()) as *const u8);
__init[22].country_code = (((76 as i32)) as u16);
__init[22].reg_dmn_pair = (((63 as i32)) as u16);
__init[22].alpha2 = ((b"BR\0".as_ptr()) as *const u8);
__init[22].name = ((b"BRAZIL\0".as_ptr()) as *const u8);
__init[23].country_code = (((96 as i32)) as u16);
__init[23].reg_dmn_pair = (((91 as i32)) as u16);
__init[23].alpha2 = ((b"BN\0".as_ptr()) as *const u8);
__init[23].name = ((b"BRUNEI DARUSSALAM\0".as_ptr()) as *const u8);
__init[24].country_code = (((100 as i32)) as u16);
__init[24].reg_dmn_pair = (((55 as i32)) as u16);
__init[24].alpha2 = ((b"BG\0".as_ptr()) as *const u8);
__init[24].name = ((b"BULGARIA\0".as_ptr()) as *const u8);
__init[25].country_code = (((854 as i32)) as u16);
__init[25].reg_dmn_pair = (((59 as i32)) as u16);
__init[25].alpha2 = ((b"BF\0".as_ptr()) as *const u8);
__init[25].name = ((b"BURKINA-FASO\0".as_ptr()) as *const u8);
__init[26].country_code = (((116 as i32)) as u16);
__init[26].reg_dmn_pair = (((55 as i32)) as u16);
__init[26].alpha2 = ((b"KH\0".as_ptr()) as *const u8);
__init[26].name = ((b"CAMBODIA\0".as_ptr()) as *const u8);
__init[27].country_code = (((124 as i32)) as u16);
__init[27].reg_dmn_pair = (((58 as i32)) as u16);
__init[27].alpha2 = ((b"CA\0".as_ptr()) as *const u8);
__init[27].name = ((b"CANADA\0".as_ptr()) as *const u8);
__init[28].country_code = (((136 as i32)) as u16);
__init[28].reg_dmn_pair = (((59 as i32)) as u16);
__init[28].alpha2 = ((b"KY\0".as_ptr()) as *const u8);
__init[28].name = ((b"CAYMAN ISLANDS\0".as_ptr()) as *const u8);
__init[29].country_code = (((140 as i32)) as u16);
__init[29].reg_dmn_pair = (((59 as i32)) as u16);
__init[29].alpha2 = ((b"CF\0".as_ptr()) as *const u8);
__init[29].name = ((b"AFRICA REPUBLIC\0".as_ptr()) as *const u8);
__init[30].country_code = (((148 as i32)) as u16);
__init[30].reg_dmn_pair = (((55 as i32)) as u16);
__init[30].alpha2 = ((b"TD\0".as_ptr()) as *const u8);
__init[30].name = ((b"CHAD\0".as_ptr()) as *const u8);
__init[31].country_code = (((152 as i32)) as u16);
__init[31].reg_dmn_pair = (((227 as i32)) as u16);
__init[31].alpha2 = ((b"CL\0".as_ptr()) as *const u8);
__init[31].name = ((b"CHILE\0".as_ptr()) as *const u8);
__init[32].country_code = (((156 as i32)) as u16);
__init[32].reg_dmn_pair = (((87 as i32)) as u16);
__init[32].alpha2 = ((b"CN\0".as_ptr()) as *const u8);
__init[32].name = ((b"CHINA\0".as_ptr()) as *const u8);
__init[33].country_code = (((162 as i32)) as u16);
__init[33].reg_dmn_pair = (((59 as i32)) as u16);
__init[33].alpha2 = ((b"CX\0".as_ptr()) as *const u8);
__init[33].name = ((b"CHRISTMAS ISLAND\0".as_ptr()) as *const u8);
__init[34].country_code = (((170 as i32)) as u16);
__init[34].reg_dmn_pair = (((59 as i32)) as u16);
__init[34].alpha2 = ((b"CO\0".as_ptr()) as *const u8);
__init[34].name = ((b"COLOMBIA\0".as_ptr()) as *const u8);
__init[35].country_code = (((188 as i32)) as u16);
__init[35].reg_dmn_pair = (((59 as i32)) as u16);
__init[35].alpha2 = ((b"CR\0".as_ptr()) as *const u8);
__init[35].name = ((b"COSTA RICA\0".as_ptr()) as *const u8);
__init[36].country_code = (((384 as i32)) as u16);
__init[36].reg_dmn_pair = (((59 as i32)) as u16);
__init[36].alpha2 = ((b"CI\0".as_ptr()) as *const u8);
__init[36].name = ((b"COTE DIVOIRE\0".as_ptr()) as *const u8);
__init[37].country_code = (((191 as i32)) as u16);
__init[37].reg_dmn_pair = (((55 as i32)) as u16);
__init[37].alpha2 = ((b"HR\0".as_ptr()) as *const u8);
__init[37].name = ((b"CROATIA\0".as_ptr()) as *const u8);
__init[38].country_code = (((196 as i32)) as u16);
__init[38].reg_dmn_pair = (((55 as i32)) as u16);
__init[38].alpha2 = ((b"CY\0".as_ptr()) as *const u8);
__init[38].name = ((b"CYPRUS\0".as_ptr()) as *const u8);
__init[39].country_code = (((203 as i32)) as u16);
__init[39].reg_dmn_pair = (((55 as i32)) as u16);
__init[39].alpha2 = ((b"CZ\0".as_ptr()) as *const u8);
__init[39].name = ((b"CZECH REPUBLIC\0".as_ptr()) as *const u8);
__init[40].country_code = (((208 as i32)) as u16);
__init[40].reg_dmn_pair = (((55 as i32)) as u16);
__init[40].alpha2 = ((b"DK\0".as_ptr()) as *const u8);
__init[40].name = ((b"DENMARK\0".as_ptr()) as *const u8);
__init[41].country_code = (((212 as i32)) as u16);
__init[41].reg_dmn_pair = (((32 as i32)) as u16);
__init[41].alpha2 = ((b"DM\0".as_ptr()) as *const u8);
__init[41].name = ((b"DOMINICA\0".as_ptr()) as *const u8);
__init[42].country_code = (((214 as i32)) as u16);
__init[42].reg_dmn_pair = (((32 as i32)) as u16);
__init[42].alpha2 = ((b"DO\0".as_ptr()) as *const u8);
__init[42].name = ((b"DOMINICAN REPUBLIC\0".as_ptr()) as *const u8);
__init[43].country_code = (((218 as i32)) as u16);
__init[43].reg_dmn_pair = (((59 as i32)) as u16);
__init[43].alpha2 = ((b"EC\0".as_ptr()) as *const u8);
__init[43].name = ((b"ECUADOR\0".as_ptr()) as *const u8);
__init[44].country_code = (((818 as i32)) as u16);
__init[44].reg_dmn_pair = (((54 as i32)) as u16);
__init[44].alpha2 = ((b"EG\0".as_ptr()) as *const u8);
__init[44].name = ((b"EGYPT\0".as_ptr()) as *const u8);
__init[45].country_code = (((222 as i32)) as u16);
__init[45].reg_dmn_pair = (((33 as i32)) as u16);
__init[45].alpha2 = ((b"SV\0".as_ptr()) as *const u8);
__init[45].name = ((b"EL SALVADOR\0".as_ptr()) as *const u8);
__init[46].country_code = (((233 as i32)) as u16);
__init[46].reg_dmn_pair = (((55 as i32)) as u16);
__init[46].alpha2 = ((b"EE\0".as_ptr()) as *const u8);
__init[46].name = ((b"ESTONIA\0".as_ptr()) as *const u8);
__init[47].country_code = (((231 as i32)) as u16);
__init[47].reg_dmn_pair = (((55 as i32)) as u16);
__init[47].alpha2 = ((b"ET\0".as_ptr()) as *const u8);
__init[47].name = ((b"ETHIOPIA\0".as_ptr()) as *const u8);
__init[48].country_code = (((246 as i32)) as u16);
__init[48].reg_dmn_pair = (((55 as i32)) as u16);
__init[48].alpha2 = ((b"FI\0".as_ptr()) as *const u8);
__init[48].name = ((b"FINLAND\0".as_ptr()) as *const u8);
__init[49].country_code = (((250 as i32)) as u16);
__init[49].reg_dmn_pair = (((55 as i32)) as u16);
__init[49].alpha2 = ((b"FR\0".as_ptr()) as *const u8);
__init[49].name = ((b"FRANCE\0".as_ptr()) as *const u8);
__init[50].country_code = (((254 as i32)) as u16);
__init[50].reg_dmn_pair = (((55 as i32)) as u16);
__init[50].alpha2 = ((b"GF\0".as_ptr()) as *const u8);
__init[50].name = ((b"FRENCH GUIANA\0".as_ptr()) as *const u8);
__init[51].country_code = (((258 as i32)) as u16);
__init[51].reg_dmn_pair = (((55 as i32)) as u16);
__init[51].alpha2 = ((b"PF\0".as_ptr()) as *const u8);
__init[51].name = ((b"FRENCH POLYNESIA\0".as_ptr()) as *const u8);
__init[52].country_code = (((268 as i32)) as u16);
__init[52].reg_dmn_pair = (((48 as i32)) as u16);
__init[52].alpha2 = ((b"GE\0".as_ptr()) as *const u8);
__init[52].name = ((b"GEORGIA\0".as_ptr()) as *const u8);
__init[53].country_code = (((276 as i32)) as u16);
__init[53].reg_dmn_pair = (((55 as i32)) as u16);
__init[53].alpha2 = ((b"DE\0".as_ptr()) as *const u8);
__init[53].name = ((b"GERMANY\0".as_ptr()) as *const u8);
__init[54].country_code = (((288 as i32)) as u16);
__init[54].reg_dmn_pair = (((59 as i32)) as u16);
__init[54].alpha2 = ((b"GH\0".as_ptr()) as *const u8);
__init[54].name = ((b"GHANA\0".as_ptr()) as *const u8);
__init[55].country_code = (((292 as i32)) as u16);
__init[55].reg_dmn_pair = (((55 as i32)) as u16);
__init[55].alpha2 = ((b"GI\0".as_ptr()) as *const u8);
__init[55].name = ((b"GIBRALTAR\0".as_ptr()) as *const u8);
__init[56].country_code = (((300 as i32)) as u16);
__init[56].reg_dmn_pair = (((55 as i32)) as u16);
__init[56].alpha2 = ((b"GR\0".as_ptr()) as *const u8);
__init[56].name = ((b"GREECE\0".as_ptr()) as *const u8);
__init[57].country_code = (((304 as i32)) as u16);
__init[57].reg_dmn_pair = (((55 as i32)) as u16);
__init[57].alpha2 = ((b"GL\0".as_ptr()) as *const u8);
__init[57].name = ((b"GREENLAND\0".as_ptr()) as *const u8);
__init[58].country_code = (((308 as i32)) as u16);
__init[58].reg_dmn_pair = (((58 as i32)) as u16);
__init[58].alpha2 = ((b"GD\0".as_ptr()) as *const u8);
__init[58].name = ((b"GRENADA\0".as_ptr()) as *const u8);
__init[59].country_code = (((312 as i32)) as u16);
__init[59].reg_dmn_pair = (((55 as i32)) as u16);
__init[59].alpha2 = ((b"GP\0".as_ptr()) as *const u8);
__init[59].name = ((b"GUADELOUPE\0".as_ptr()) as *const u8);
__init[60].country_code = (((316 as i32)) as u16);
__init[60].reg_dmn_pair = (((58 as i32)) as u16);
__init[60].alpha2 = ((b"GU\0".as_ptr()) as *const u8);
__init[60].name = ((b"GUAM\0".as_ptr()) as *const u8);
__init[61].country_code = (((320 as i32)) as u16);
__init[61].reg_dmn_pair = (((55 as i32)) as u16);
__init[61].alpha2 = ((b"GT\0".as_ptr()) as *const u8);
__init[61].name = ((b"GUATEMALA\0".as_ptr()) as *const u8);
__init[62].country_code = (((328 as i32)) as u16);
__init[62].reg_dmn_pair = (((85 as i32)) as u16);
__init[62].alpha2 = ((b"GY\0".as_ptr()) as *const u8);
__init[62].name = ((b"GUYANA\0".as_ptr()) as *const u8);
__init[63].country_code = (((332 as i32)) as u16);
__init[63].reg_dmn_pair = (((58 as i32)) as u16);
__init[63].alpha2 = ((b"HT\0".as_ptr()) as *const u8);
__init[63].name = ((b"HAITI\0".as_ptr()) as *const u8);
__init[64].country_code = (((340 as i32)) as u16);
__init[64].reg_dmn_pair = (((228 as i32)) as u16);
__init[64].alpha2 = ((b"HN\0".as_ptr()) as *const u8);
__init[64].name = ((b"HONDURAS\0".as_ptr()) as *const u8);
__init[65].country_code = (((344 as i32)) as u16);
__init[65].reg_dmn_pair = (((59 as i32)) as u16);
__init[65].alpha2 = ((b"HK\0".as_ptr()) as *const u8);
__init[65].name = ((b"HONG KONG\0".as_ptr()) as *const u8);
__init[66].country_code = (((348 as i32)) as u16);
__init[66].reg_dmn_pair = (((55 as i32)) as u16);
__init[66].alpha2 = ((b"HU\0".as_ptr()) as *const u8);
__init[66].name = ((b"HUNGARY\0".as_ptr()) as *const u8);
__init[67].country_code = (((352 as i32)) as u16);
__init[67].reg_dmn_pair = (((55 as i32)) as u16);
__init[67].alpha2 = ((b"IS\0".as_ptr()) as *const u8);
__init[67].name = ((b"ICELAND\0".as_ptr()) as *const u8);
__init[68].country_code = (((356 as i32)) as u16);
__init[68].reg_dmn_pair = (((89 as i32)) as u16);
__init[68].alpha2 = ((b"IN\0".as_ptr()) as *const u8);
__init[68].name = ((b"INDIA\0".as_ptr()) as *const u8);
__init[69].country_code = (((360 as i32)) as u16);
__init[69].reg_dmn_pair = (((86 as i32)) as u16);
__init[69].alpha2 = ((b"ID\0".as_ptr()) as *const u8);
__init[69].name = ((b"INDONESIA\0".as_ptr()) as *const u8);
__init[70].country_code = (((368 as i32)) as u16);
__init[70].reg_dmn_pair = (((55 as i32)) as u16);
__init[70].alpha2 = ((b"IQ\0".as_ptr()) as *const u8);
__init[70].name = ((b"IRAQ\0".as_ptr()) as *const u8);
__init[71].country_code = (((372 as i32)) as u16);
__init[71].reg_dmn_pair = (((55 as i32)) as u16);
__init[71].alpha2 = ((b"IE\0".as_ptr()) as *const u8);
__init[71].name = ((b"IRELAND\0".as_ptr()) as *const u8);
__init[72].country_code = (((376 as i32)) as u16);
__init[72].reg_dmn_pair = (((54 as i32)) as u16);
__init[72].alpha2 = ((b"IL\0".as_ptr()) as *const u8);
__init[72].name = ((b"ISRAEL\0".as_ptr()) as *const u8);
__init[73].country_code = (((380 as i32)) as u16);
__init[73].reg_dmn_pair = (((55 as i32)) as u16);
__init[73].alpha2 = ((b"IT\0".as_ptr()) as *const u8);
__init[73].name = ((b"ITALY\0".as_ptr()) as *const u8);
__init[74].country_code = (((388 as i32)) as u16);
__init[74].reg_dmn_pair = (((228 as i32)) as u16);
__init[74].alpha2 = ((b"JM\0".as_ptr()) as *const u8);
__init[74].name = ((b"JAMAICA\0".as_ptr()) as *const u8);
__init[75].country_code = (((400 as i32)) as u16);
__init[75].reg_dmn_pair = (((66 as i32)) as u16);
__init[75].alpha2 = ((b"JO\0".as_ptr()) as *const u8);
__init[75].name = ((b"JORDAN\0".as_ptr()) as *const u8);
__init[76].country_code = (((398 as i32)) as u16);
__init[76].reg_dmn_pair = (((3 as i32)) as u16);
__init[76].alpha2 = ((b"KZ\0".as_ptr()) as *const u8);
__init[76].name = ((b"KAZAKHSTAN\0".as_ptr()) as *const u8);
__init[77].country_code = (((404 as i32)) as u16);
__init[77].reg_dmn_pair = (((81 as i32)) as u16);
__init[77].alpha2 = ((b"KE\0".as_ptr()) as *const u8);
__init[77].name = ((b"KENYA\0".as_ptr()) as *const u8);
__init[78].country_code = (((410 as i32)) as u16);
__init[78].reg_dmn_pair = (((94 as i32)) as u16);
__init[78].alpha2 = ((b"KR\0".as_ptr()) as *const u8);
__init[78].name = ((b"KOREA REPUBLIC\0".as_ptr()) as *const u8);
__init[79].country_code = (((414 as i32)) as u16);
__init[79].reg_dmn_pair = (((54 as i32)) as u16);
__init[79].alpha2 = ((b"KW\0".as_ptr()) as *const u8);
__init[79].name = ((b"KUWAIT\0".as_ptr()) as *const u8);
__init[80].country_code = (((428 as i32)) as u16);
__init[80].reg_dmn_pair = (((55 as i32)) as u16);
__init[80].alpha2 = ((b"LV\0".as_ptr()) as *const u8);
__init[80].name = ((b"LATVIA\0".as_ptr()) as *const u8);
__init[81].country_code = (((422 as i32)) as u16);
__init[81].reg_dmn_pair = (((59 as i32)) as u16);
__init[81].alpha2 = ((b"LB\0".as_ptr()) as *const u8);
__init[81].name = ((b"LEBANON\0".as_ptr()) as *const u8);
__init[82].country_code = (((426 as i32)) as u16);
__init[82].reg_dmn_pair = (((55 as i32)) as u16);
__init[82].alpha2 = ((b"LS\0".as_ptr()) as *const u8);
__init[82].name = ((b"LESOTHO\0".as_ptr()) as *const u8);
__init[83].country_code = (((438 as i32)) as u16);
__init[83].reg_dmn_pair = (((55 as i32)) as u16);
__init[83].alpha2 = ((b"LI\0".as_ptr()) as *const u8);
__init[83].name = ((b"LIECHTENSTEIN\0".as_ptr()) as *const u8);
__init[84].country_code = (((440 as i32)) as u16);
__init[84].reg_dmn_pair = (((55 as i32)) as u16);
__init[84].alpha2 = ((b"LT\0".as_ptr()) as *const u8);
__init[84].name = ((b"LITHUANIA\0".as_ptr()) as *const u8);
__init[85].country_code = (((442 as i32)) as u16);
__init[85].reg_dmn_pair = (((55 as i32)) as u16);
__init[85].alpha2 = ((b"LU\0".as_ptr()) as *const u8);
__init[85].name = ((b"LUXEMBOURG\0".as_ptr()) as *const u8);
__init[86].country_code = (((446 as i32)) as u16);
__init[86].reg_dmn_pair = (((59 as i32)) as u16);
__init[86].alpha2 = ((b"MO\0".as_ptr()) as *const u8);
__init[86].name = ((b"MACAU SAR\0".as_ptr()) as *const u8);
__init[87].country_code = (((807 as i32)) as u16);
__init[87].reg_dmn_pair = (((55 as i32)) as u16);
__init[87].alpha2 = ((b"MK\0".as_ptr()) as *const u8);
__init[87].name = ((b"MACEDONIA, FYRO\0".as_ptr()) as *const u8);
__init[88].country_code = (((454 as i32)) as u16);
__init[88].reg_dmn_pair = (((55 as i32)) as u16);
__init[88].alpha2 = ((b"MW\0".as_ptr()) as *const u8);
__init[88].name = ((b"MALAWI\0".as_ptr()) as *const u8);
__init[89].country_code = (((458 as i32)) as u16);
__init[89].reg_dmn_pair = (((25 as i32)) as u16);
__init[89].alpha2 = ((b"MY\0".as_ptr()) as *const u8);
__init[89].name = ((b"MALAYSIA\0".as_ptr()) as *const u8);
__init[90].country_code = (((462 as i32)) as u16);
__init[90].reg_dmn_pair = (((91 as i32)) as u16);
__init[90].alpha2 = ((b"MV\0".as_ptr()) as *const u8);
__init[90].name = ((b"MALDIVES\0".as_ptr()) as *const u8);
__init[91].country_code = (((470 as i32)) as u16);
__init[91].reg_dmn_pair = (((55 as i32)) as u16);
__init[91].alpha2 = ((b"MT\0".as_ptr()) as *const u8);
__init[91].name = ((b"MALTA\0".as_ptr()) as *const u8);
__init[92].country_code = (((584 as i32)) as u16);
__init[92].reg_dmn_pair = (((58 as i32)) as u16);
__init[92].alpha2 = ((b"MH\0".as_ptr()) as *const u8);
__init[92].name = ((b"MARSHALL ISLANDS\0".as_ptr()) as *const u8);
__init[93].country_code = (((474 as i32)) as u16);
__init[93].reg_dmn_pair = (((55 as i32)) as u16);
__init[93].alpha2 = ((b"MQ\0".as_ptr()) as *const u8);
__init[93].name = ((b"MARTINIQUE\0".as_ptr()) as *const u8);
__init[94].country_code = (((478 as i32)) as u16);
__init[94].reg_dmn_pair = (((55 as i32)) as u16);
__init[94].alpha2 = ((b"MR\0".as_ptr()) as *const u8);
__init[94].name = ((b"MAURITANA\0".as_ptr()) as *const u8);
__init[95].country_code = (((480 as i32)) as u16);
__init[95].reg_dmn_pair = (((59 as i32)) as u16);
__init[95].alpha2 = ((b"MU\0".as_ptr()) as *const u8);
__init[95].name = ((b"MAURITIUS\0".as_ptr()) as *const u8);
__init[96].country_code = (((175 as i32)) as u16);
__init[96].reg_dmn_pair = (((55 as i32)) as u16);
__init[96].alpha2 = ((b"YT\0".as_ptr()) as *const u8);
__init[96].name = ((b"MAYOTTE\0".as_ptr()) as *const u8);
__init[97].country_code = (((484 as i32)) as u16);
__init[97].reg_dmn_pair = (((63 as i32)) as u16);
__init[97].alpha2 = ((b"MX\0".as_ptr()) as *const u8);
__init[97].name = ((b"MEXICO\0".as_ptr()) as *const u8);
__init[98].country_code = (((583 as i32)) as u16);
__init[98].reg_dmn_pair = (((58 as i32)) as u16);
__init[98].alpha2 = ((b"FM\0".as_ptr()) as *const u8);
__init[98].name = ((b"MICRONESIA\0".as_ptr()) as *const u8);
__init[99].country_code = (((498 as i32)) as u16);
__init[99].reg_dmn_pair = (((55 as i32)) as u16);
__init[99].alpha2 = ((b"MD\0".as_ptr()) as *const u8);
__init[99].name = ((b"MOLDOVA\0".as_ptr()) as *const u8);
__init[100].country_code = (((492 as i32)) as u16);
__init[100].reg_dmn_pair = (((55 as i32)) as u16);
__init[100].alpha2 = ((b"MC\0".as_ptr()) as *const u8);
__init[100].name = ((b"MONACO\0".as_ptr()) as *const u8);
__init[101].country_code = (((496 as i32)) as u16);
__init[101].reg_dmn_pair = (((59 as i32)) as u16);
__init[101].alpha2 = ((b"MN\0".as_ptr()) as *const u8);
__init[101].name = ((b"MONGOLIA\0".as_ptr()) as *const u8);
__init[102].country_code = (((499 as i32)) as u16);
__init[102].reg_dmn_pair = (((55 as i32)) as u16);
__init[102].alpha2 = ((b"ME\0".as_ptr()) as *const u8);
__init[102].name = ((b"MONTENEGRO\0".as_ptr()) as *const u8);
__init[103].country_code = (((504 as i32)) as u16);
__init[103].reg_dmn_pair = (((54 as i32)) as u16);
__init[103].alpha2 = ((b"MA\0".as_ptr()) as *const u8);
__init[103].name = ((b"MOROCCO\0".as_ptr()) as *const u8);
__init[104].country_code = (((516 as i32)) as u16);
__init[104].reg_dmn_pair = (((229 as i32)) as u16);
__init[104].alpha2 = ((b"NA\0".as_ptr()) as *const u8);
__init[104].name = ((b"NAMIBIA\0".as_ptr()) as *const u8);
__init[105].country_code = (((524 as i32)) as u16);
__init[105].reg_dmn_pair = (((227 as i32)) as u16);
__init[105].alpha2 = ((b"NP\0".as_ptr()) as *const u8);
__init[105].name = ((b"NEPAL\0".as_ptr()) as *const u8);
__init[106].country_code = (((528 as i32)) as u16);
__init[106].reg_dmn_pair = (((55 as i32)) as u16);
__init[106].alpha2 = ((b"NL\0".as_ptr()) as *const u8);
__init[106].name = ((b"NETHERLANDS\0".as_ptr()) as *const u8);
__init[107].country_code = (((530 as i32)) as u16);
__init[107].reg_dmn_pair = (((55 as i32)) as u16);
__init[107].alpha2 = ((b"AN\0".as_ptr()) as *const u8);
__init[107].name = ((b"NETHERLANDS ANTILLES\0".as_ptr()) as *const u8);
__init[108].country_code = (((554 as i32)) as u16);
__init[108].reg_dmn_pair = (((63 as i32)) as u16);
__init[108].alpha2 = ((b"NZ\0".as_ptr()) as *const u8);
__init[108].name = ((b"NEW ZEALAND\0".as_ptr()) as *const u8);
__init[109].country_code = (((566 as i32)) as u16);
__init[109].reg_dmn_pair = (((93 as i32)) as u16);
__init[109].alpha2 = ((b"NG\0".as_ptr()) as *const u8);
__init[109].name = ((b"NIGERIA\0".as_ptr()) as *const u8);
__init[110].country_code = (((580 as i32)) as u16);
__init[110].reg_dmn_pair = (((58 as i32)) as u16);
__init[110].alpha2 = ((b"MP\0".as_ptr()) as *const u8);
__init[110].name = ((b"MARIANA ISLANDS\0".as_ptr()) as *const u8);
__init[111].country_code = (((558 as i32)) as u16);
__init[111].reg_dmn_pair = (((58 as i32)) as u16);
__init[111].alpha2 = ((b"NI\0".as_ptr()) as *const u8);
__init[111].name = ((b"NICARAGUA\0".as_ptr()) as *const u8);
__init[112].country_code = (((578 as i32)) as u16);
__init[112].reg_dmn_pair = (((55 as i32)) as u16);
__init[112].alpha2 = ((b"NO\0".as_ptr()) as *const u8);
__init[112].name = ((b"NORWAY\0".as_ptr()) as *const u8);
__init[113].country_code = (((512 as i32)) as u16);
__init[113].reg_dmn_pair = (((55 as i32)) as u16);
__init[113].alpha2 = ((b"OM\0".as_ptr()) as *const u8);
__init[113].name = ((b"OMAN\0".as_ptr()) as *const u8);
__init[114].country_code = (((586 as i32)) as u16);
__init[114].reg_dmn_pair = (((85 as i32)) as u16);
__init[114].alpha2 = ((b"PK\0".as_ptr()) as *const u8);
__init[114].name = ((b"PAKISTAN\0".as_ptr()) as *const u8);
__init[115].country_code = (((585 as i32)) as u16);
__init[115].reg_dmn_pair = (((58 as i32)) as u16);
__init[115].alpha2 = ((b"PW\0".as_ptr()) as *const u8);
__init[115].name = ((b"PALAU\0".as_ptr()) as *const u8);
__init[116].country_code = (((591 as i32)) as u16);
__init[116].reg_dmn_pair = (((230 as i32)) as u16);
__init[116].alpha2 = ((b"PA\0".as_ptr()) as *const u8);
__init[116].name = ((b"PANAMA\0".as_ptr()) as *const u8);
__init[117].country_code = (((598 as i32)) as u16);
__init[117].reg_dmn_pair = (((59 as i32)) as u16);
__init[117].alpha2 = ((b"PG\0".as_ptr()) as *const u8);
__init[117].name = ((b"PAPUA NEW GUINEA\0".as_ptr()) as *const u8);
__init[118].country_code = (((600 as i32)) as u16);
__init[118].reg_dmn_pair = (((59 as i32)) as u16);
__init[118].alpha2 = ((b"PY\0".as_ptr()) as *const u8);
__init[118].name = ((b"PARAGUAY\0".as_ptr()) as *const u8);
__init[119].country_code = (((604 as i32)) as u16);
__init[119].reg_dmn_pair = (((59 as i32)) as u16);
__init[119].alpha2 = ((b"PE\0".as_ptr()) as *const u8);
__init[119].name = ((b"PERU\0".as_ptr()) as *const u8);
__init[120].country_code = (((608 as i32)) as u16);
__init[120].reg_dmn_pair = (((59 as i32)) as u16);
__init[120].alpha2 = ((b"PH\0".as_ptr()) as *const u8);
__init[120].name = ((b"PHILIPPINES\0".as_ptr()) as *const u8);
__init[121].country_code = (((616 as i32)) as u16);
__init[121].reg_dmn_pair = (((55 as i32)) as u16);
__init[121].alpha2 = ((b"PL\0".as_ptr()) as *const u8);
__init[121].name = ((b"POLAND\0".as_ptr()) as *const u8);
__init[122].country_code = (((620 as i32)) as u16);
__init[122].reg_dmn_pair = (((55 as i32)) as u16);
__init[122].alpha2 = ((b"PT\0".as_ptr()) as *const u8);
__init[122].name = ((b"PORTUGAL\0".as_ptr()) as *const u8);
__init[123].country_code = (((630 as i32)) as u16);
__init[123].reg_dmn_pair = (((58 as i32)) as u16);
__init[123].alpha2 = ((b"PR\0".as_ptr()) as *const u8);
__init[123].name = ((b"PUERTO RICO\0".as_ptr()) as *const u8);
__init[124].country_code = (((634 as i32)) as u16);
__init[124].reg_dmn_pair = (((82 as i32)) as u16);
__init[124].alpha2 = ((b"QA\0".as_ptr()) as *const u8);
__init[124].name = ((b"QATAR\0".as_ptr()) as *const u8);
__init[125].country_code = (((638 as i32)) as u16);
__init[125].reg_dmn_pair = (((55 as i32)) as u16);
__init[125].alpha2 = ((b"RE\0".as_ptr()) as *const u8);
__init[125].name = ((b"REUNION\0".as_ptr()) as *const u8);
__init[126].country_code = (((642 as i32)) as u16);
__init[126].reg_dmn_pair = (((55 as i32)) as u16);
__init[126].alpha2 = ((b"RO\0".as_ptr()) as *const u8);
__init[126].name = ((b"ROMANIA\0".as_ptr()) as *const u8);
__init[127].country_code = (((643 as i32)) as u16);
__init[127].reg_dmn_pair = (((61 as i32)) as u16);
__init[127].alpha2 = ((b"RU\0".as_ptr()) as *const u8);
__init[127].name = ((b"RUSSIA\0".as_ptr()) as *const u8);
__init[128].country_code = (((646 as i32)) as u16);
__init[128].reg_dmn_pair = (((59 as i32)) as u16);
__init[128].alpha2 = ((b"RW\0".as_ptr()) as *const u8);
__init[128].name = ((b"RWANDA\0".as_ptr()) as *const u8);
__init[129].country_code = (((652 as i32)) as u16);
__init[129].reg_dmn_pair = (((55 as i32)) as u16);
__init[129].alpha2 = ((b"BL\0".as_ptr()) as *const u8);
__init[129].name = ((b"SAINT BARTHELEMY\0".as_ptr()) as *const u8);
__init[130].country_code = (((659 as i32)) as u16);
__init[130].reg_dmn_pair = (((95 as i32)) as u16);
__init[130].alpha2 = ((b"KN\0".as_ptr()) as *const u8);
__init[130].name = ((b"SAINT KITTS\0".as_ptr()) as *const u8);
__init[131].country_code = (((662 as i32)) as u16);
__init[131].reg_dmn_pair = (((95 as i32)) as u16);
__init[131].alpha2 = ((b"LC\0".as_ptr()) as *const u8);
__init[131].name = ((b"SAINT LUCIA\0".as_ptr()) as *const u8);
__init[132].country_code = (((663 as i32)) as u16);
__init[132].reg_dmn_pair = (((55 as i32)) as u16);
__init[132].alpha2 = ((b"MF\0".as_ptr()) as *const u8);
__init[132].name = ((b"SAINT MARTIN\0".as_ptr()) as *const u8);
__init[133].country_code = (((666 as i32)) as u16);
__init[133].reg_dmn_pair = (((55 as i32)) as u16);
__init[133].alpha2 = ((b"PM\0".as_ptr()) as *const u8);
__init[133].name = ((b"SAINT PIERRE\0".as_ptr()) as *const u8);
__init[134].country_code = (((670 as i32)) as u16);
__init[134].reg_dmn_pair = (((55 as i32)) as u16);
__init[134].alpha2 = ((b"VC\0".as_ptr()) as *const u8);
__init[134].name = ((b"VINCENT\0".as_ptr()) as *const u8);
__init[135].country_code = (((882 as i32)) as u16);
__init[135].reg_dmn_pair = (((55 as i32)) as u16);
__init[135].alpha2 = ((b"WS\0".as_ptr()) as *const u8);
__init[135].name = ((b"SAMOA\0".as_ptr()) as *const u8);
__init[136].country_code = (((682 as i32)) as u16);
__init[136].reg_dmn_pair = (((55 as i32)) as u16);
__init[136].alpha2 = ((b"SA\0".as_ptr()) as *const u8);
__init[136].name = ((b"SAUDI ARABIA\0".as_ptr()) as *const u8);
__init[137].country_code = (((686 as i32)) as u16);
__init[137].reg_dmn_pair = (((228 as i32)) as u16);
__init[137].alpha2 = ((b"SN\0".as_ptr()) as *const u8);
__init[137].name = ((b"SENEGAL\0".as_ptr()) as *const u8);
__init[138].country_code = (((688 as i32)) as u16);
__init[138].reg_dmn_pair = (((55 as i32)) as u16);
__init[138].alpha2 = ((b"RS\0".as_ptr()) as *const u8);
__init[138].name = ((b"REPUBLIC OF SERBIA\0".as_ptr()) as *const u8);
__init[139].country_code = (((702 as i32)) as u16);
__init[139].reg_dmn_pair = (((59 as i32)) as u16);
__init[139].alpha2 = ((b"SG\0".as_ptr()) as *const u8);
__init[139].name = ((b"SINGAPORE\0".as_ptr()) as *const u8);
__init[140].country_code = (((703 as i32)) as u16);
__init[140].reg_dmn_pair = (((55 as i32)) as u16);
__init[140].alpha2 = ((b"SK\0".as_ptr()) as *const u8);
__init[140].name = ((b"SLOVAKIA\0".as_ptr()) as *const u8);
__init[141].country_code = (((705 as i32)) as u16);
__init[141].reg_dmn_pair = (((55 as i32)) as u16);
__init[141].alpha2 = ((b"SI\0".as_ptr()) as *const u8);
__init[141].name = ((b"SLOVENIA\0".as_ptr()) as *const u8);
__init[142].country_code = (((710 as i32)) as u16);
__init[142].reg_dmn_pair = (((59 as i32)) as u16);
__init[142].alpha2 = ((b"ZA\0".as_ptr()) as *const u8);
__init[142].name = ((b"SOUTH AFRICA\0".as_ptr()) as *const u8);
__init[143].country_code = (((724 as i32)) as u16);
__init[143].reg_dmn_pair = (((55 as i32)) as u16);
__init[143].alpha2 = ((b"ES\0".as_ptr()) as *const u8);
__init[143].name = ((b"SPAIN\0".as_ptr()) as *const u8);
__init[144].country_code = (((740 as i32)) as u16);
__init[144].reg_dmn_pair = (((55 as i32)) as u16);
__init[144].alpha2 = ((b"SR\0".as_ptr()) as *const u8);
__init[144].name = ((b"SURINAME\0".as_ptr()) as *const u8);
__init[145].country_code = (((144 as i32)) as u16);
__init[145].reg_dmn_pair = (((59 as i32)) as u16);
__init[145].alpha2 = ((b"LK\0".as_ptr()) as *const u8);
__init[145].name = ((b"SRI LANKA\0".as_ptr()) as *const u8);
__init[146].country_code = (((752 as i32)) as u16);
__init[146].reg_dmn_pair = (((55 as i32)) as u16);
__init[146].alpha2 = ((b"SE\0".as_ptr()) as *const u8);
__init[146].name = ((b"SWEDEN\0".as_ptr()) as *const u8);
__init[147].country_code = (((756 as i32)) as u16);
__init[147].reg_dmn_pair = (((55 as i32)) as u16);
__init[147].alpha2 = ((b"CH\0".as_ptr()) as *const u8);
__init[147].name = ((b"SWITZERLAND\0".as_ptr()) as *const u8);
__init[148].country_code = (((158 as i32)) as u16);
__init[148].reg_dmn_pair = (((58 as i32)) as u16);
__init[148].alpha2 = ((b"TW\0".as_ptr()) as *const u8);
__init[148].name = ((b"TAIWAN\0".as_ptr()) as *const u8);
__init[149].country_code = (((834 as i32)) as u16);
__init[149].reg_dmn_pair = (((82 as i32)) as u16);
__init[149].alpha2 = ((b"TZ\0".as_ptr()) as *const u8);
__init[149].name = ((b"TANZANIA\0".as_ptr()) as *const u8);
__init[150].country_code = (((764 as i32)) as u16);
__init[150].reg_dmn_pair = (((59 as i32)) as u16);
__init[150].alpha2 = ((b"TH\0".as_ptr()) as *const u8);
__init[150].name = ((b"THAILAND\0".as_ptr()) as *const u8);
__init[151].country_code = (((768 as i32)) as u16);
__init[151].reg_dmn_pair = (((55 as i32)) as u16);
__init[151].alpha2 = ((b"TG\0".as_ptr()) as *const u8);
__init[151].name = ((b"TOGO\0".as_ptr()) as *const u8);
__init[152].country_code = (((780 as i32)) as u16);
__init[152].reg_dmn_pair = (((59 as i32)) as u16);
__init[152].alpha2 = ((b"TT\0".as_ptr()) as *const u8);
__init[152].name = ((b"TRINIDAD AND TOBAGO\0".as_ptr()) as *const u8);
__init[153].country_code = (((788 as i32)) as u16);
__init[153].reg_dmn_pair = (((54 as i32)) as u16);
__init[153].alpha2 = ((b"TN\0".as_ptr()) as *const u8);
__init[153].name = ((b"TUNISIA\0".as_ptr()) as *const u8);
__init[154].country_code = (((792 as i32)) as u16);
__init[154].reg_dmn_pair = (((55 as i32)) as u16);
__init[154].alpha2 = ((b"TR\0".as_ptr()) as *const u8);
__init[154].name = ((b"TURKEY\0".as_ptr()) as *const u8);
__init[155].country_code = (((796 as i32)) as u16);
__init[155].reg_dmn_pair = (((59 as i32)) as u16);
__init[155].alpha2 = ((b"TC\0".as_ptr()) as *const u8);
__init[155].name = ((b"TURKS AND CAICOS\0".as_ptr()) as *const u8);
__init[156].country_code = (((800 as i32)) as u16);
__init[156].reg_dmn_pair = (((59 as i32)) as u16);
__init[156].alpha2 = ((b"UG\0".as_ptr()) as *const u8);
__init[156].name = ((b"UGANDA\0".as_ptr()) as *const u8);
__init[157].country_code = (((804 as i32)) as u16);
__init[157].reg_dmn_pair = (((62 as i32)) as u16);
__init[157].alpha2 = ((b"UA\0".as_ptr()) as *const u8);
__init[157].name = ((b"UKRAINE\0".as_ptr()) as *const u8);
__init[158].country_code = (((784 as i32)) as u16);
__init[158].reg_dmn_pair = (((59 as i32)) as u16);
__init[158].alpha2 = ((b"AE\0".as_ptr()) as *const u8);
__init[158].name = ((b"UNITED ARAB EMIRATES\0".as_ptr()) as *const u8);
__init[159].country_code = (((826 as i32)) as u16);
__init[159].reg_dmn_pair = (((55 as i32)) as u16);
__init[159].alpha2 = ((b"GB\0".as_ptr()) as *const u8);
__init[159].name = ((b"UNITED KINGDOM\0".as_ptr()) as *const u8);
__init[160].country_code = (((840 as i32)) as u16);
__init[160].reg_dmn_pair = (((22 as i32)) as u16);
__init[160].alpha2 = ((b"US\0".as_ptr()) as *const u8);
__init[160].name = ((b"UNITED STATES\0".as_ptr()) as *const u8);
__init[161].country_code = (((858 as i32)) as u16);
__init[161].reg_dmn_pair = (((33 as i32)) as u16);
__init[161].alpha2 = ((b"UY\0".as_ptr()) as *const u8);
__init[161].name = ((b"URUGUAY\0".as_ptr()) as *const u8);
__init[162].country_code = (((860 as i32)) as u16);
__init[162].reg_dmn_pair = (((54 as i32)) as u16);
__init[162].alpha2 = ((b"UZ\0".as_ptr()) as *const u8);
__init[162].name = ((b"UZBEKISTAN\0".as_ptr()) as *const u8);
__init[163].country_code = (((548 as i32)) as u16);
__init[163].reg_dmn_pair = (((59 as i32)) as u16);
__init[163].alpha2 = ((b"VU\0".as_ptr()) as *const u8);
__init[163].name = ((b"VANUATU\0".as_ptr()) as *const u8);
__init[164].country_code = (((862 as i32)) as u16);
__init[164].reg_dmn_pair = (((34 as i32)) as u16);
__init[164].alpha2 = ((b"VE\0".as_ptr()) as *const u8);
__init[164].name = ((b"VENEZUELA\0".as_ptr()) as *const u8);
__init[165].country_code = (((704 as i32)) as u16);
__init[165].reg_dmn_pair = (((59 as i32)) as u16);
__init[165].alpha2 = ((b"VN\0".as_ptr()) as *const u8);
__init[165].name = ((b"VIETNAM\0".as_ptr()) as *const u8);
__init[166].country_code = (((850 as i32)) as u16);
__init[166].reg_dmn_pair = (((58 as i32)) as u16);
__init[166].alpha2 = ((b"VI\0".as_ptr()) as *const u8);
__init[166].name = ((b"VIRGIN ISLANDS\0".as_ptr()) as *const u8);
__init[167].country_code = (((876 as i32)) as u16);
__init[167].reg_dmn_pair = (((55 as i32)) as u16);
__init[167].alpha2 = ((b"WF\0".as_ptr()) as *const u8);
__init[167].name = ((b"WALLIS\0".as_ptr()) as *const u8);
__init[168].country_code = (((887 as i32)) as u16);
__init[168].reg_dmn_pair = (((3 as i32)) as u16);
__init[168].alpha2 = ((b"YE\0".as_ptr()) as *const u8);
__init[168].name = ((b"YEMEN\0".as_ptr()) as *const u8);
__init[169].country_code = (((716 as i32)) as u16);
__init[169].reg_dmn_pair = (((55 as i32)) as u16);
__init[169].alpha2 = ((b"ZW\0".as_ptr()) as *const u8);
__init[169].name = ((b"ZIMBABWE\0".as_ptr()) as *const u8);
__init[170].country_code = (((4015 as i32)) as u16);
__init[170].reg_dmn_pair = (((136 as i32)) as u16);
__init[170].alpha2 = ((b"JP\0".as_ptr()) as *const u8);
__init[170].name = ((b"JAPAN\0".as_ptr()) as *const u8);
__init[171].country_code = (((4100 as i32)) as u16);
__init[171].reg_dmn_pair = (((135 as i32)) as u16);
__init[171].alpha2 = ((b"XA\0".as_ptr()) as *const u8);
__init[171].name = ((b"JAPAN PASSIVE\0".as_ptr()) as *const u8);
__init } };
    pub static g_reg_dmns: [reg_dmn; 64] = unsafe { { let mut __init: [reg_dmn; 64] = core::mem::zeroed();
__init[0].reg_dmn = (((1 as i32)) as u16);
__init[0].conformance_test_limit = (((16 as i32)) as u8);
__init[1].reg_dmn = (((2 as i32)) as u16);
__init[1].conformance_test_limit = (((16 as i32)) as u8);
__init[2].reg_dmn = (((3 as i32)) as u16);
__init[2].conformance_test_limit = (((16 as i32)) as u8);
__init[3].reg_dmn = (((4 as i32)) as u16);
__init[3].conformance_test_limit = (((16 as i32)) as u8);
__init[4].reg_dmn = (((5 as i32)) as u16);
__init[4].conformance_test_limit = (((16 as i32)) as u8);
__init[5].reg_dmn = (((6 as i32)) as u16);
__init[5].conformance_test_limit = (((16 as i32)) as u8);
__init[6].reg_dmn = (((7 as i32)) as u16);
__init[6].conformance_test_limit = (((16 as i32)) as u8);
__init[7].reg_dmn = (((8 as i32)) as u16);
__init[7].conformance_test_limit = (((16 as i32)) as u8);
__init[8].reg_dmn = (((9 as i32)) as u16);
__init[8].conformance_test_limit = (((16 as i32)) as u8);
__init[9].reg_dmn = (((10 as i32)) as u16);
__init[9].conformance_test_limit = (((16 as i32)) as u8);
__init[10].reg_dmn = (((11 as i32)) as u16);
__init[10].conformance_test_limit = (((16 as i32)) as u8);
__init[11].reg_dmn = (((12 as i32)) as u16);
__init[11].conformance_test_limit = (((16 as i32)) as u8);
__init[12].reg_dmn = (((13 as i32)) as u16);
__init[12].conformance_test_limit = (((16 as i32)) as u8);
__init[13].reg_dmn = (((22 as i32)) as u16);
__init[13].conformance_test_limit = (((48 as i32)) as u8);
__init[14].reg_dmn = (((23 as i32)) as u16);
__init[14].conformance_test_limit = (((48 as i32)) as u8);
__init[15].reg_dmn = (((24 as i32)) as u16);
__init[15].conformance_test_limit = (((48 as i32)) as u8);
__init[16].reg_dmn = (((25 as i32)) as u16);
__init[16].conformance_test_limit = (((48 as i32)) as u8);
__init[17].reg_dmn = (((26 as i32)) as u16);
__init[17].conformance_test_limit = (((48 as i32)) as u8);
__init[18].reg_dmn = (((27 as i32)) as u16);
__init[18].conformance_test_limit = (((48 as i32)) as u8);
__init[19].reg_dmn = (((28 as i32)) as u16);
__init[19].conformance_test_limit = (((48 as i32)) as u8);
__init[20].reg_dmn = (((29 as i32)) as u16);
__init[20].conformance_test_limit = (((48 as i32)) as u8);
__init[21].reg_dmn = (((30 as i32)) as u16);
__init[21].conformance_test_limit = (((48 as i32)) as u8);
__init[22].reg_dmn = (((31 as i32)) as u16);
__init[22].conformance_test_limit = (((48 as i32)) as u8);
__init[23].reg_dmn = (((43 as i32)) as u16);
__init[23].conformance_test_limit = (((48 as i32)) as u8);
__init[24].reg_dmn = (((44 as i32)) as u16);
__init[24].conformance_test_limit = (((48 as i32)) as u8);
__init[25].reg_dmn = (((45 as i32)) as u16);
__init[25].conformance_test_limit = (((48 as i32)) as u8);
__init[26].reg_dmn = (((46 as i32)) as u16);
__init[26].conformance_test_limit = (((48 as i32)) as u8);
__init[27].reg_dmn = (((47 as i32)) as u16);
__init[27].conformance_test_limit = (((48 as i32)) as u8);
__init[28].reg_dmn = (((48 as i32)) as u16);
__init[28].conformance_test_limit = (((48 as i32)) as u8);
__init[29].reg_dmn = (((49 as i32)) as u16);
__init[29].conformance_test_limit = (((48 as i32)) as u8);
__init[30].reg_dmn = (((50 as i32)) as u16);
__init[30].conformance_test_limit = (((48 as i32)) as u8);
__init[31].reg_dmn = (((51 as i32)) as u16);
__init[31].conformance_test_limit = (((48 as i32)) as u8);
__init[32].reg_dmn = (((52 as i32)) as u16);
__init[32].conformance_test_limit = (((48 as i32)) as u8);
__init[33].reg_dmn = (((53 as i32)) as u16);
__init[33].conformance_test_limit = (((48 as i32)) as u8);
__init[34].reg_dmn = (((54 as i32)) as u16);
__init[34].conformance_test_limit = (((48 as i32)) as u8);
__init[35].reg_dmn = (((55 as i32)) as u16);
__init[35].conformance_test_limit = (((48 as i32)) as u8);
__init[36].reg_dmn = (((56 as i32)) as u16);
__init[36].conformance_test_limit = (((16 as i32)) as u8);
__init[37].reg_dmn = (((57 as i32)) as u16);
__init[37].conformance_test_limit = (((16 as i32)) as u8);
__init[38].reg_dmn = (((58 as i32)) as u16);
__init[38].conformance_test_limit = (((16 as i32)) as u8);
__init[39].reg_dmn = (((59 as i32)) as u16);
__init[39].conformance_test_limit = (((16 as i32)) as u8);
__init[40].reg_dmn = (((62 as i32)) as u16);
__init[40].conformance_test_limit = (((48 as i32)) as u8);
__init[41].reg_dmn = (((61 as i32)) as u16);
__init[41].conformance_test_limit = (((48 as i32)) as u8);
__init[42].reg_dmn = (0 as u16);
__init[42].conformance_test_limit = (((255 as i32)) as u8);
__init[43].reg_dmn = (((70 as i32)) as u16);
__init[43].conformance_test_limit = (((64 as i32)) as u8);
__init[44].reg_dmn = (((71 as i32)) as u16);
__init[44].conformance_test_limit = (((64 as i32)) as u8);
__init[45].reg_dmn = (((72 as i32)) as u16);
__init[45].conformance_test_limit = (((64 as i32)) as u8);
__init[46].reg_dmn = (((7 as i32)) as u16);
__init[46].conformance_test_limit = (((48 as i32)) as u8);
__init[47].reg_dmn = (0 as u16);
__init[47].conformance_test_limit = (((16 as i32)) as u8);
__init[48].reg_dmn = (((1 as i32)) as u16);
__init[48].conformance_test_limit = (((64 as i32)) as u8);
__init[49].reg_dmn = (((2 as i32)) as u16);
__init[49].conformance_test_limit = (((64 as i32)) as u8);
__init[50].reg_dmn = (((6 as i32)) as u16);
__init[50].conformance_test_limit = (((48 as i32)) as u8);
__init[51].reg_dmn = (((96 as i32)) as u16);
__init[51].conformance_test_limit = (((255 as i32)) as u8);
__init[52].reg_dmn = (((97 as i32)) as u16);
__init[52].conformance_test_limit = (((255 as i32)) as u8);
__init[53].reg_dmn = (((98 as i32)) as u16);
__init[53].conformance_test_limit = (((255 as i32)) as u8);
__init[54].reg_dmn = (((99 as i32)) as u16);
__init[54].conformance_test_limit = (((255 as i32)) as u8);
__init[55].reg_dmn = (((100 as i32)) as u16);
__init[55].conformance_test_limit = (((255 as i32)) as u8);
__init[56].reg_dmn = (((101 as i32)) as u16);
__init[56].conformance_test_limit = (((255 as i32)) as u8);
__init[57].reg_dmn = (((102 as i32)) as u16);
__init[57].conformance_test_limit = (((255 as i32)) as u8);
__init[58].reg_dmn = (((103 as i32)) as u16);
__init[58].conformance_test_limit = (((255 as i32)) as u8);
__init[59].reg_dmn = (((104 as i32)) as u16);
__init[59].conformance_test_limit = (((255 as i32)) as u8);
__init[60].reg_dmn = (((105 as i32)) as u16);
__init[60].conformance_test_limit = (((255 as i32)) as u8);
__init[61].reg_dmn = (((106 as i32)) as u16);
__init[61].conformance_test_limit = (((255 as i32)) as u8);
__init[62].reg_dmn = (((107 as i32)) as u16);
__init[62].conformance_test_limit = (((255 as i32)) as u8);
__init[63].reg_dmn = (((108 as i32)) as u16);
__init[63].conformance_test_limit = (((255 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut g_reg_dmn_tbl: reg_dmn_tables = unsafe { { let mut __init: reg_dmn_tables = core::mem::zeroed();
__init.reg_dmn_pairs = (((&raw const (g_reg_dmn_pairs))) as *const reg_dmn_pair);
__init.all_countries = (((&raw const (g_all_countries))) as *const country_code_to_reg_dmn);
__init.reg_dmns = (((&raw const (g_reg_dmns))) as *const reg_dmn);
__init.reg_dmn_pairs_cnt = (((61 as u64)) as u16);
__init.all_countries_cnt = (((172 as u64)) as u16);
__init.reg_dmns_cnt = (((64 as u64)) as u16);
__init } };
    pub static etsi_europe_country: [[u8; 2]; 33] = unsafe { { let mut __init: [[u8; 2]; 33] = core::mem::zeroed();
__init[0][0] = (((65 as i32)) as u8);
__init[0][1] = (((84 as i32)) as u8);
__init[1][0] = (((66 as i32)) as u8);
__init[1][1] = (((69 as i32)) as u8);
__init[2][0] = (((66 as i32)) as u8);
__init[2][1] = (((71 as i32)) as u8);
__init[3][0] = (((67 as i32)) as u8);
__init[3][1] = (((90 as i32)) as u8);
__init[4][0] = (((68 as i32)) as u8);
__init[4][1] = (((75 as i32)) as u8);
__init[5][0] = (((69 as i32)) as u8);
__init[5][1] = (((69 as i32)) as u8);
__init[6][0] = (((70 as i32)) as u8);
__init[6][1] = (((82 as i32)) as u8);
__init[7][0] = (((68 as i32)) as u8);
__init[7][1] = (((69 as i32)) as u8);
__init[8][0] = (((73 as i32)) as u8);
__init[8][1] = (((83 as i32)) as u8);
__init[9][0] = (((73 as i32)) as u8);
__init[9][1] = (((69 as i32)) as u8);
__init[10][0] = (((73 as i32)) as u8);
__init[10][1] = (((84 as i32)) as u8);
__init[11][0] = (((69 as i32)) as u8);
__init[11][1] = (((76 as i32)) as u8);
__init[12][0] = (((69 as i32)) as u8);
__init[12][1] = (((83 as i32)) as u8);
__init[13][0] = (((67 as i32)) as u8);
__init[13][1] = (((89 as i32)) as u8);
__init[14][0] = (((76 as i32)) as u8);
__init[14][1] = (((86 as i32)) as u8);
__init[15][0] = (((76 as i32)) as u8);
__init[15][1] = (((73 as i32)) as u8);
__init[16][0] = (((76 as i32)) as u8);
__init[16][1] = (((84 as i32)) as u8);
__init[17][0] = (((76 as i32)) as u8);
__init[17][1] = (((85 as i32)) as u8);
__init[18][0] = (((72 as i32)) as u8);
__init[18][1] = (((85 as i32)) as u8);
__init[19][0] = (((77 as i32)) as u8);
__init[19][1] = (((84 as i32)) as u8);
__init[20][0] = (((78 as i32)) as u8);
__init[20][1] = (((76 as i32)) as u8);
__init[21][0] = (((78 as i32)) as u8);
__init[21][1] = (((79 as i32)) as u8);
__init[22][0] = (((80 as i32)) as u8);
__init[22][1] = (((76 as i32)) as u8);
__init[23][0] = (((80 as i32)) as u8);
__init[23][1] = (((84 as i32)) as u8);
__init[24][0] = (((82 as i32)) as u8);
__init[24][1] = (((79 as i32)) as u8);
__init[25][0] = (((83 as i32)) as u8);
__init[25][1] = (((73 as i32)) as u8);
__init[26][0] = (((83 as i32)) as u8);
__init[26][1] = (((75 as i32)) as u8);
__init[27][0] = (((84 as i32)) as u8);
__init[27][1] = (((82 as i32)) as u8);
__init[28][0] = (((70 as i32)) as u8);
__init[28][1] = (((73 as i32)) as u8);
__init[29][0] = (((83 as i32)) as u8);
__init[29][1] = (((69 as i32)) as u8);
__init[30][0] = (((67 as i32)) as u8);
__init[30][1] = (((72 as i32)) as u8);
__init[31][0] = (((85 as i32)) as u8);
__init[31][1] = (((75 as i32)) as u8);
__init[32][0] = (((72 as i32)) as u8);
__init[32][1] = (((82 as i32)) as u8);
__init } };
}
use __globals::g_reg_dmn_pairs;
use __globals::g_all_countries;
use __globals::g_reg_dmns;
pub use __globals::g_reg_dmn_tbl;
use __globals::etsi_europe_country;

// source line 425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_etsi_europe_country(mut country: *mut u8) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((33 as u64)))) { break '__kf_loop_1; }
            if (((((((*(country).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*((((((((&raw const (etsi_europe_country))) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))) && ((((((*(country).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*((((((((&raw const (etsi_europe_country))) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 444
unsafe extern "C" fn get_bdf_reg_dmn(mut reg_dmn: u16) -> u16 {
    return ((((((reg_dmn) as i32)) & ((!((16384 as i32)))))) as u16);
}

// source line 455
unsafe extern "C" fn is_reg_dmn_valid(mut reg_dmn: u16) -> bool {
    let mut i: i32 = 0 as i32;
    if (((((reg_dmn) as i32)) & ((32768 as i32)))) != 0 {
        let mut cc: u16 = ((((((reg_dmn) as i32)) & ((!((32768 as i32)))))) as u16);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((g_reg_dmn_tbl).all_countries_cnt) as i32)))) { break '__kf_loop_1; }
                if ((((((*((g_reg_dmn_tbl).all_countries).wrapping_offset((i) as isize))).country_code) as i32)) == (((cc) as i32))) {
                    return ((1 as i32)) != 0;
                }
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((g_reg_dmn_tbl).reg_dmn_pairs_cnt) as i32)))) { break '__kf_loop_2; }
                if ((((((*((g_reg_dmn_tbl).reg_dmn_pairs).wrapping_offset((i) as isize))).reg_dmn_pair) as i32)) == (((reg_dmn) as i32))) {
                    return ((1 as i32)) != 0;
                }
            }
        }
    }
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid regulatory domain/country code 0x%x\0".as_ptr()) as *const u8), ((b"is_reg_dmn_valid\0".as_ptr()) as *const u8), ((reg_dmn) as i32));
    return ((0 as i32)) != 0;
}

// source line 483
unsafe extern "C" fn find_country(mut country_code: u16) -> *const country_code_to_reg_dmn {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((g_reg_dmn_tbl).all_countries_cnt) as i32)))) { break '__kf_loop_1; }
            if ((((((*((g_reg_dmn_tbl).all_countries).wrapping_offset((i) as isize))).country_code) as i32)) == (((country_code) as i32))) {
                return (((((g_reg_dmn_tbl).all_countries).wrapping_offset((i) as isize))) as *const country_code_to_reg_dmn);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const country_code_to_reg_dmn);
}

// source line 501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_country_from_alpha2(mut alpha2: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((g_reg_dmn_tbl).all_countries_cnt) as i32)))) { break '__kf_loop_1; }
            if (((((((*(((*((g_reg_dmn_tbl).all_countries).wrapping_offset((i) as isize))).alpha2).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*(alpha2).wrapping_offset(((0 as i32)) as isize))) as i32)))) && ((((((*(((*((g_reg_dmn_tbl).all_countries).wrapping_offset((i) as isize))).alpha2).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*(alpha2).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
                return ((((*((g_reg_dmn_tbl).all_countries).wrapping_offset((i) as isize))).country_code) as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 520
unsafe extern "C" fn reg_dmn_get_default_country(mut reg_dmn: u16) -> u16 {
    let mut i: i32 = 0 as i32;
    let mut country: *const country_code_to_reg_dmn = (core::ptr::null_mut::<core::ffi::c_void>() as *const country_code_to_reg_dmn);
    let mut cc: u16 = ((((((reg_dmn) as i32)) & ((!((32768 as i32)))))) as u16);
    if (((((reg_dmn) as i32)) & ((32768 as i32)))) != 0 {
        country = find_country(cc);
        if !(country).is_null() {
            return cc;
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((g_reg_dmn_tbl).reg_dmn_pairs_cnt) as i32)))) { break '__kf_loop_1; }
            if ((((((*((g_reg_dmn_tbl).reg_dmn_pairs).wrapping_offset((i) as isize))).reg_dmn_pair) as i32)) == (((reg_dmn) as i32))) {
                if ((((((*((g_reg_dmn_tbl).reg_dmn_pairs).wrapping_offset((i) as isize))).single_cc) as i32)) != ((0 as i32))) {
                    return ((*((g_reg_dmn_tbl).reg_dmn_pairs).wrapping_offset((i) as isize))).single_cc;
                } else {
                    i = (((g_reg_dmn_tbl).reg_dmn_pairs_cnt) as i32);
                }
            }
        }
    }
    return (0 as u16);
}

// source line 550
unsafe extern "C" fn get_reg_dmn_pair(mut reg_dmn: u16) -> *const reg_dmn_pair {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((g_reg_dmn_tbl).reg_dmn_pairs_cnt) as i32)))) { break '__kf_loop_1; }
            if ((((((*((g_reg_dmn_tbl).reg_dmn_pairs).wrapping_offset((i) as isize))).reg_dmn_pair) as i32)) == (((reg_dmn) as i32))) {
                return (((((g_reg_dmn_tbl).reg_dmn_pairs).wrapping_offset((i) as isize))) as *const reg_dmn_pair);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_pair);
}

// source line 568
unsafe extern "C" fn get_reg_dmn(mut reg_dmn: u16) -> *const reg_dmn {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((g_reg_dmn_tbl).reg_dmns_cnt) as i32)))) { break '__kf_loop_1; }
            if ((((((*((g_reg_dmn_tbl).reg_dmns).wrapping_offset((i) as isize))).reg_dmn) as i32)) == (((reg_dmn) as i32))) {
                return (((((g_reg_dmn_tbl).reg_dmns).wrapping_offset((i) as isize))) as *const reg_dmn);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn);
}

// source line 586
unsafe extern "C" fn get_country_from_rd(mut reg_dmn: u16) -> *const country_code_to_reg_dmn {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((g_reg_dmn_tbl).all_countries_cnt) as i32)))) { break '__kf_loop_1; }
            if ((((((*((g_reg_dmn_tbl).all_countries).wrapping_offset((i) as isize))).reg_dmn_pair) as i32)) == (((reg_dmn) as i32))) {
                return (((((g_reg_dmn_tbl).all_countries).wrapping_offset((i) as isize))) as *const country_code_to_reg_dmn);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const country_code_to_reg_dmn);
}

// source line 605
unsafe extern "C" fn reg_dmn_sanitize(mut reg: *mut regulatory) {
    if (((*(reg)).reg_domain) != ((((32768 as i32)) as u32))) {
        return;
    }
    (*(reg)).reg_domain = (((96 as i32)) as u32);
}

// source line 619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_fill_some_regulatory_info(mut reg: *mut regulatory) -> i32 {
    let mut country_code: u16 = 0 as u16;
    let mut reg_dmn: u16 = 0 as u16;
    let mut rd: u16 = 0 as u16;
    let mut country: *const country_code_to_reg_dmn = (core::ptr::null_mut::<core::ffi::c_void>() as *const country_code_to_reg_dmn);
    reg_dmn_sanitize(reg);
    rd = (((*(reg)).reg_domain) as u16);
    if (!(is_reg_dmn_valid(rd))) {
        return ((22 as i32)).wrapping_neg();
    }
    reg_dmn = get_bdf_reg_dmn(rd);
    country_code = reg_dmn_get_default_country(reg_dmn);
    if ((((((country_code) as i32)) == ((0 as i32)))) && (((((reg_dmn) as i32)) == ((0 as i32))))) {
        country_code = (((840 as i32)) as u16);
    }
    if ((((country_code) as i32)) != ((0 as i32))) {
        country = find_country(country_code);
        if (!(!(country).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: not a valid country code\0".as_ptr()) as *const u8), ((b"cds_fill_some_regulatory_info\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        reg_dmn = (*(country)).reg_dmn_pair;
    }
    (*(reg)).regpair = ((get_reg_dmn_pair(reg_dmn)) as *const core::ffi::c_void);
    if (!(!((*(reg)).regpair).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no regpair is found, can not proceed\0".as_ptr()) as *const u8), ((b"cds_fill_some_regulatory_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(reg)).country_code = country_code;
    if (!(!(country).is_null())) {
        country = get_country_from_rd(reg_dmn);
    }
    if !(country).is_null() {
        (*((((&raw mut (*(reg)).alpha2)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((*(country)).alpha2).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (*(reg)).alpha2)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((*(country)).alpha2).wrapping_offset(((1 as i32)) as isize));
    } else {
        (*((((&raw mut (*(reg)).alpha2)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((48 as i32)) as u8);
        (*((((&raw mut (*(reg)).alpha2)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((48 as i32)) as u8);
    }
    return (0 as i32);
}

// source line 675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_fill_and_send_ctl_to_fw(mut reg: *mut regulatory) {
    let mut reg_dmn_2g: *const reg_dmn = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn);
    let mut reg_dmn_5g: *const reg_dmn = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn);
    let mut ctl_2g: u8 = 0 as u8;
    let mut ctl_5g: u8 = 0 as u8;
    let mut regpair: *const reg_dmn_pair = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_pair);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cds_fill_and_send_ctl_to_fw\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    if (!(!((*(reg)).regpair).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: no regpair is found, can not proceed\0".as_ptr()) as *const u8), ((b"cds_fill_and_send_ctl_to_fw\0".as_ptr()) as *const u8), ((b"cds_fill_and_send_ctl_to_fw\0".as_ptr()) as *const u8));
        return;
    }
    regpair = (((*(reg)).regpair) as *const reg_dmn_pair);
    reg_dmn_2g = get_reg_dmn((*(regpair)).reg_dmn_2ghz);
    if (!(!(reg_dmn_2g).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get regdmn 2G\0".as_ptr()) as *const u8), ((b"cds_fill_and_send_ctl_to_fw\0".as_ptr()) as *const u8));
        return;
    }
    reg_dmn_5g = get_reg_dmn((*(regpair)).reg_dmn_5ghz);
    if (!(!(reg_dmn_5g).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get regdmn 5G\0".as_ptr()) as *const u8), ((b"cds_fill_and_send_ctl_to_fw\0".as_ptr()) as *const u8));
        return;
    }
    ctl_2g = (*(reg_dmn_2g)).conformance_test_limit;
    ctl_5g = (*(reg_dmn_5g)).conformance_test_limit;
    (*(reg)).ctl_5g = ctl_5g;
    (*(reg)).ctl_2g = ctl_2g;
    wma_send_regdomain_info_to_fw((*(reg)).reg_domain, (*(regpair)).reg_dmn_2ghz, (*(regpair)).reg_dmn_5ghz, ctl_2g, ctl_5g);
}

