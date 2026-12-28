// ===========================================================================
// LAYER 1: Module Core Logic — cnss_prealloc
// Source: qcom/opensource/wlan/platform/cnss_prealloc/cnss_prealloc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut cnss_prealloc_sysfs_stats: bool = false;
    pub static mut cnss_pools_default: [cnss_pool; 5] = unsafe { { let mut __init: [cnss_pool; 5] = core::mem::zeroed();
__init[0].size = (((16384 as i32)) as u64);
__init[0].min = (16 as i32);
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 112u8;
__init[0].name[6] = 111u8;
__init[0].name[7] = 111u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 49u8;
__init[0].name[11] = 54u8;
__init[0].name[12] = 107u8;
__init[0].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[0].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[0].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[1].size = (((32768 as i32)) as u64);
__init[1].min = (22 as i32);
__init[1].name[0] = 99u8;
__init[1].name[1] = 110u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 115u8;
__init[1].name[4] = 45u8;
__init[1].name[5] = 112u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 111u8;
__init[1].name[8] = 108u8;
__init[1].name[9] = 45u8;
__init[1].name[10] = 51u8;
__init[1].name[11] = 50u8;
__init[1].name[12] = 107u8;
__init[1].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[1].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[1].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[2].size = (((65536 as i32)) as u64);
__init[2].min = (38 as i32);
__init[2].name[0] = 99u8;
__init[2].name[1] = 110u8;
__init[2].name[2] = 115u8;
__init[2].name[3] = 115u8;
__init[2].name[4] = 45u8;
__init[2].name[5] = 112u8;
__init[2].name[6] = 111u8;
__init[2].name[7] = 111u8;
__init[2].name[8] = 108u8;
__init[2].name[9] = 45u8;
__init[2].name[10] = 54u8;
__init[2].name[11] = 52u8;
__init[2].name[12] = 107u8;
__init[2].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[2].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[2].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[3].size = (((131072 as i32)) as u64);
__init[3].min = (10 as i32);
__init[3].name[0] = 99u8;
__init[3].name[1] = 110u8;
__init[3].name[2] = 115u8;
__init[3].name[3] = 115u8;
__init[3].name[4] = 45u8;
__init[3].name[5] = 112u8;
__init[3].name[6] = 111u8;
__init[3].name[7] = 111u8;
__init[3].name[8] = 108u8;
__init[3].name[9] = 45u8;
__init[3].name[10] = 49u8;
__init[3].name[11] = 50u8;
__init[3].name[12] = 56u8;
__init[3].name[13] = 107u8;
__init[3].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[3].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[3].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[4].size = (((262144 as i32)) as u64);
__init[4].min = (2 as i32);
__init[4].name[0] = 99u8;
__init[4].name[1] = 110u8;
__init[4].name[2] = 115u8;
__init[4].name[3] = 115u8;
__init[4].name[4] = 45u8;
__init[4].name[5] = 112u8;
__init[4].name[6] = 111u8;
__init[4].name[7] = 111u8;
__init[4].name[8] = 108u8;
__init[4].name[9] = 45u8;
__init[4].name[10] = 50u8;
__init[4].name[11] = 53u8;
__init[4].name[12] = 54u8;
__init[4].name[13] = 107u8;
__init[4].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[4].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[4].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init } };
    pub static mut cnss_pools_adrastea: [cnss_pool; 3] = unsafe { { let mut __init: [cnss_pool; 3] = core::mem::zeroed();
__init[0].size = (((16384 as i32)) as u64);
__init[0].min = (8 as i32);
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 112u8;
__init[0].name[6] = 111u8;
__init[0].name[7] = 111u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 49u8;
__init[0].name[11] = 54u8;
__init[0].name[12] = 107u8;
__init[0].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[0].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[0].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[1].size = (((32768 as i32)) as u64);
__init[1].min = (8 as i32);
__init[1].name[0] = 99u8;
__init[1].name[1] = 110u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 115u8;
__init[1].name[4] = 45u8;
__init[1].name[5] = 112u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 111u8;
__init[1].name[8] = 108u8;
__init[1].name[9] = 45u8;
__init[1].name[10] = 51u8;
__init[1].name[11] = 50u8;
__init[1].name[12] = 107u8;
__init[1].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[1].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[1].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[2].size = (((65536 as i32)) as u64);
__init[2].min = (4 as i32);
__init[2].name[0] = 99u8;
__init[2].name[1] = 110u8;
__init[2].name[2] = 115u8;
__init[2].name[3] = 115u8;
__init[2].name[4] = 45u8;
__init[2].name[5] = 112u8;
__init[2].name[6] = 111u8;
__init[2].name[7] = 111u8;
__init[2].name[8] = 108u8;
__init[2].name[9] = 45u8;
__init[2].name[10] = 54u8;
__init[2].name[11] = 52u8;
__init[2].name[12] = 107u8;
__init[2].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[2].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[2].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init } };
    pub static mut cnss_pools_wcn6750: [cnss_pool; 5] = unsafe { { let mut __init: [cnss_pool; 5] = core::mem::zeroed();
__init[0].size = (((16384 as i32)) as u64);
__init[0].min = (10 as i32);
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 112u8;
__init[0].name[6] = 111u8;
__init[0].name[7] = 111u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 49u8;
__init[0].name[11] = 54u8;
__init[0].name[12] = 107u8;
__init[0].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[0].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[0].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[1].size = (((32768 as i32)) as u64);
__init[1].min = (10 as i32);
__init[1].name[0] = 99u8;
__init[1].name[1] = 110u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 115u8;
__init[1].name[4] = 45u8;
__init[1].name[5] = 112u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 111u8;
__init[1].name[8] = 108u8;
__init[1].name[9] = 45u8;
__init[1].name[10] = 51u8;
__init[1].name[11] = 50u8;
__init[1].name[12] = 107u8;
__init[1].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[1].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[1].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[2].size = (((65536 as i32)) as u64);
__init[2].min = (6 as i32);
__init[2].name[0] = 99u8;
__init[2].name[1] = 110u8;
__init[2].name[2] = 115u8;
__init[2].name[3] = 115u8;
__init[2].name[4] = 45u8;
__init[2].name[5] = 112u8;
__init[2].name[6] = 111u8;
__init[2].name[7] = 111u8;
__init[2].name[8] = 108u8;
__init[2].name[9] = 45u8;
__init[2].name[10] = 54u8;
__init[2].name[11] = 52u8;
__init[2].name[12] = 107u8;
__init[2].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[2].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[2].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[3].size = (((131072 as i32)) as u64);
__init[3].min = (4 as i32);
__init[3].name[0] = 99u8;
__init[3].name[1] = 110u8;
__init[3].name[2] = 115u8;
__init[3].name[3] = 115u8;
__init[3].name[4] = 45u8;
__init[3].name[5] = 112u8;
__init[3].name[6] = 111u8;
__init[3].name[7] = 111u8;
__init[3].name[8] = 108u8;
__init[3].name[9] = 45u8;
__init[3].name[10] = 49u8;
__init[3].name[11] = 50u8;
__init[3].name[12] = 56u8;
__init[3].name[13] = 107u8;
__init[3].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[3].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[3].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[4].size = (((262144 as i32)) as u64);
__init[4].min = (1 as i32);
__init[4].name[0] = 99u8;
__init[4].name[1] = 110u8;
__init[4].name[2] = 115u8;
__init[4].name[3] = 115u8;
__init[4].name[4] = 45u8;
__init[4].name[5] = 112u8;
__init[4].name[6] = 111u8;
__init[4].name[7] = 111u8;
__init[4].name[8] = 108u8;
__init[4].name[9] = 45u8;
__init[4].name[10] = 50u8;
__init[4].name[11] = 53u8;
__init[4].name[12] = 54u8;
__init[4].name[13] = 107u8;
__init[4].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[4].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[4].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init } };
    pub static mut cnss_pools_wcn6450: [cnss_pool; 4] = unsafe { { let mut __init: [cnss_pool; 4] = core::mem::zeroed();
__init[0].size = (((16384 as i32)) as u64);
__init[0].min = (14 as i32);
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 112u8;
__init[0].name[6] = 111u8;
__init[0].name[7] = 111u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 49u8;
__init[0].name[11] = 54u8;
__init[0].name[12] = 107u8;
__init[0].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[0].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[0].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[1].size = (((32768 as i32)) as u64);
__init[1].min = (10 as i32);
__init[1].name[0] = 99u8;
__init[1].name[1] = 110u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 115u8;
__init[1].name[4] = 45u8;
__init[1].name[5] = 112u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 111u8;
__init[1].name[8] = 108u8;
__init[1].name[9] = 45u8;
__init[1].name[10] = 51u8;
__init[1].name[11] = 50u8;
__init[1].name[12] = 107u8;
__init[1].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[1].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[1].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[2].size = (((65536 as i32)) as u64);
__init[2].min = (8 as i32);
__init[2].name[0] = 99u8;
__init[2].name[1] = 110u8;
__init[2].name[2] = 115u8;
__init[2].name[3] = 115u8;
__init[2].name[4] = 45u8;
__init[2].name[5] = 112u8;
__init[2].name[6] = 111u8;
__init[2].name[7] = 111u8;
__init[2].name[8] = 108u8;
__init[2].name[9] = 45u8;
__init[2].name[10] = 54u8;
__init[2].name[11] = 52u8;
__init[2].name[12] = 107u8;
__init[2].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[2].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[2].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[3].size = (((131072 as i32)) as u64);
__init[3].min = (5 as i32);
__init[3].name[0] = 99u8;
__init[3].name[1] = 110u8;
__init[3].name[2] = 115u8;
__init[3].name[3] = 115u8;
__init[3].name[4] = 45u8;
__init[3].name[5] = 112u8;
__init[3].name[6] = 111u8;
__init[3].name[7] = 111u8;
__init[3].name[8] = 108u8;
__init[3].name[9] = 45u8;
__init[3].name[10] = 49u8;
__init[3].name[11] = 50u8;
__init[3].name[12] = 56u8;
__init[3].name[13] = 107u8;
__init[3].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[3].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[3].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init } };
    pub static mut cnss_pools_fig: [cnss_pool; 5] = unsafe { { let mut __init: [cnss_pool; 5] = core::mem::zeroed();
__init[0].size = (((16384 as i32)) as u64);
__init[0].min = (68 as i32);
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 112u8;
__init[0].name[6] = 111u8;
__init[0].name[7] = 111u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 49u8;
__init[0].name[11] = 54u8;
__init[0].name[12] = 107u8;
__init[0].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[0].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[0].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[1].size = (((32768 as i32)) as u64);
__init[1].min = (62 as i32);
__init[1].name[0] = 99u8;
__init[1].name[1] = 110u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 115u8;
__init[1].name[4] = 45u8;
__init[1].name[5] = 112u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 111u8;
__init[1].name[8] = 108u8;
__init[1].name[9] = 45u8;
__init[1].name[10] = 51u8;
__init[1].name[11] = 50u8;
__init[1].name[12] = 107u8;
__init[1].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[1].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[1].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[2].size = (((65536 as i32)) as u64);
__init[2].min = (10 as i32);
__init[2].name[0] = 99u8;
__init[2].name[1] = 110u8;
__init[2].name[2] = 115u8;
__init[2].name[3] = 115u8;
__init[2].name[4] = 45u8;
__init[2].name[5] = 112u8;
__init[2].name[6] = 111u8;
__init[2].name[7] = 111u8;
__init[2].name[8] = 108u8;
__init[2].name[9] = 45u8;
__init[2].name[10] = 54u8;
__init[2].name[11] = 52u8;
__init[2].name[12] = 107u8;
__init[2].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[2].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[2].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[3].size = (((131072 as i32)) as u64);
__init[3].min = (10 as i32);
__init[3].name[0] = 99u8;
__init[3].name[1] = 110u8;
__init[3].name[2] = 115u8;
__init[3].name[3] = 115u8;
__init[3].name[4] = 45u8;
__init[3].name[5] = 112u8;
__init[3].name[6] = 111u8;
__init[3].name[7] = 111u8;
__init[3].name[8] = 108u8;
__init[3].name[9] = 45u8;
__init[3].name[10] = 49u8;
__init[3].name[11] = 50u8;
__init[3].name[12] = 56u8;
__init[3].name[13] = 107u8;
__init[3].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[3].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[3].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[4].size = (((262144 as i32)) as u64);
__init[4].min = (1 as i32);
__init[4].name[0] = 99u8;
__init[4].name[1] = 110u8;
__init[4].name[2] = 115u8;
__init[4].name[3] = 115u8;
__init[4].name[4] = 45u8;
__init[4].name[5] = 112u8;
__init[4].name[6] = 111u8;
__init[4].name[7] = 111u8;
__init[4].name[8] = 108u8;
__init[4].name[9] = 45u8;
__init[4].name[10] = 50u8;
__init[4].name[11] = 53u8;
__init[4].name[12] = 54u8;
__init[4].name[13] = 107u8;
__init[4].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[4].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[4].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init } };
    pub static mut cnss_pools_peach: [cnss_pool; 5] = unsafe { { let mut __init: [cnss_pool; 5] = core::mem::zeroed();
__init[0].size = (((16384 as i32)) as u64);
__init[0].min = (110 as i32);
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 112u8;
__init[0].name[6] = 111u8;
__init[0].name[7] = 111u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 49u8;
__init[0].name[11] = 54u8;
__init[0].name[12] = 107u8;
__init[0].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[0].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[0].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[1].size = (((32768 as i32)) as u64);
__init[1].min = (13 as i32);
__init[1].name[0] = 99u8;
__init[1].name[1] = 110u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 115u8;
__init[1].name[4] = 45u8;
__init[1].name[5] = 112u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 111u8;
__init[1].name[8] = 108u8;
__init[1].name[9] = 45u8;
__init[1].name[10] = 51u8;
__init[1].name[11] = 50u8;
__init[1].name[12] = 107u8;
__init[1].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[1].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[1].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[2].size = (((65536 as i32)) as u64);
__init[2].min = (12 as i32);
__init[2].name[0] = 99u8;
__init[2].name[1] = 110u8;
__init[2].name[2] = 115u8;
__init[2].name[3] = 115u8;
__init[2].name[4] = 45u8;
__init[2].name[5] = 112u8;
__init[2].name[6] = 111u8;
__init[2].name[7] = 111u8;
__init[2].name[8] = 108u8;
__init[2].name[9] = 45u8;
__init[2].name[10] = 54u8;
__init[2].name[11] = 52u8;
__init[2].name[12] = 107u8;
__init[2].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[2].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[2].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[3].size = (((131072 as i32)) as u64);
__init[3].min = (9 as i32);
__init[3].name[0] = 99u8;
__init[3].name[1] = 110u8;
__init[3].name[2] = 115u8;
__init[3].name[3] = 115u8;
__init[3].name[4] = 45u8;
__init[3].name[5] = 112u8;
__init[3].name[6] = 111u8;
__init[3].name[7] = 111u8;
__init[3].name[8] = 108u8;
__init[3].name[9] = 45u8;
__init[3].name[10] = 49u8;
__init[3].name[11] = 50u8;
__init[3].name[12] = 56u8;
__init[3].name[13] = 107u8;
__init[3].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[3].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[3].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[4].size = (((262144 as i32)) as u64);
__init[4].min = (1 as i32);
__init[4].name[0] = 99u8;
__init[4].name[1] = 110u8;
__init[4].name[2] = 115u8;
__init[4].name[3] = 115u8;
__init[4].name[4] = 45u8;
__init[4].name[5] = 112u8;
__init[4].name[6] = 111u8;
__init[4].name[7] = 111u8;
__init[4].name[8] = 108u8;
__init[4].name[9] = 45u8;
__init[4].name[10] = 50u8;
__init[4].name[11] = 53u8;
__init[4].name[12] = 54u8;
__init[4].name[13] = 107u8;
__init[4].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[4].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[4].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init } };
    pub static mut cnss_pools_kiwi: [cnss_pool; 4] = unsafe { { let mut __init: [cnss_pool; 4] = core::mem::zeroed();
__init[0].size = (((16384 as i32)) as u64);
__init[0].min = (108 as i32);
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 112u8;
__init[0].name[6] = 111u8;
__init[0].name[7] = 111u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 49u8;
__init[0].name[11] = 54u8;
__init[0].name[12] = 107u8;
__init[0].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[0].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[0].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[1].size = (((32768 as i32)) as u64);
__init[1].min = (13 as i32);
__init[1].name[0] = 99u8;
__init[1].name[1] = 110u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 115u8;
__init[1].name[4] = 45u8;
__init[1].name[5] = 112u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 111u8;
__init[1].name[8] = 108u8;
__init[1].name[9] = 45u8;
__init[1].name[10] = 51u8;
__init[1].name[11] = 50u8;
__init[1].name[12] = 107u8;
__init[1].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[1].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[1].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[2].size = (((65536 as i32)) as u64);
__init[2].min = (8 as i32);
__init[2].name[0] = 99u8;
__init[2].name[1] = 110u8;
__init[2].name[2] = 115u8;
__init[2].name[3] = 115u8;
__init[2].name[4] = 45u8;
__init[2].name[5] = 112u8;
__init[2].name[6] = 111u8;
__init[2].name[7] = 111u8;
__init[2].name[8] = 108u8;
__init[2].name[9] = 45u8;
__init[2].name[10] = 54u8;
__init[2].name[11] = 52u8;
__init[2].name[12] = 107u8;
__init[2].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[2].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[2].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[3].size = (((131072 as i32)) as u64);
__init[3].min = (7 as i32);
__init[3].name[0] = 99u8;
__init[3].name[1] = 110u8;
__init[3].name[2] = 115u8;
__init[3].name[3] = 115u8;
__init[3].name[4] = 45u8;
__init[3].name[5] = 112u8;
__init[3].name[6] = 111u8;
__init[3].name[7] = 111u8;
__init[3].name[8] = 108u8;
__init[3].name[9] = 45u8;
__init[3].name[10] = 49u8;
__init[3].name[11] = 50u8;
__init[3].name[12] = 56u8;
__init[3].name[13] = 107u8;
__init[3].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[3].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[3].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init } };
    pub static mut cnss_pools_wcn7750: [cnss_pool; 5] = unsafe { { let mut __init: [cnss_pool; 5] = core::mem::zeroed();
__init[0].size = (((16384 as i32)) as u64);
__init[0].min = (61 as i32);
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 112u8;
__init[0].name[6] = 111u8;
__init[0].name[7] = 111u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 49u8;
__init[0].name[11] = 54u8;
__init[0].name[12] = 107u8;
__init[0].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[0].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[0].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[1].size = (((32768 as i32)) as u64);
__init[1].min = (13 as i32);
__init[1].name[0] = 99u8;
__init[1].name[1] = 110u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 115u8;
__init[1].name[4] = 45u8;
__init[1].name[5] = 112u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 111u8;
__init[1].name[8] = 108u8;
__init[1].name[9] = 45u8;
__init[1].name[10] = 51u8;
__init[1].name[11] = 50u8;
__init[1].name[12] = 107u8;
__init[1].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[1].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[1].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[2].size = (((65536 as i32)) as u64);
__init[2].min = (8 as i32);
__init[2].name[0] = 99u8;
__init[2].name[1] = 110u8;
__init[2].name[2] = 115u8;
__init[2].name[3] = 115u8;
__init[2].name[4] = 45u8;
__init[2].name[5] = 112u8;
__init[2].name[6] = 111u8;
__init[2].name[7] = 111u8;
__init[2].name[8] = 108u8;
__init[2].name[9] = 45u8;
__init[2].name[10] = 54u8;
__init[2].name[11] = 52u8;
__init[2].name[12] = 107u8;
__init[2].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[2].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[2].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[3].size = (((131072 as i32)) as u64);
__init[3].min = (8 as i32);
__init[3].name[0] = 99u8;
__init[3].name[1] = 110u8;
__init[3].name[2] = 115u8;
__init[3].name[3] = 115u8;
__init[3].name[4] = 45u8;
__init[3].name[5] = 112u8;
__init[3].name[6] = 111u8;
__init[3].name[7] = 111u8;
__init[3].name[8] = 108u8;
__init[3].name[9] = 45u8;
__init[3].name[10] = 49u8;
__init[3].name[11] = 50u8;
__init[3].name[12] = 56u8;
__init[3].name[13] = 107u8;
__init[3].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[3].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[3].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[4].size = (((262144 as i32)) as u64);
__init[4].min = (2 as i32);
__init[4].name[0] = 99u8;
__init[4].name[1] = 110u8;
__init[4].name[2] = 115u8;
__init[4].name[3] = 115u8;
__init[4].name[4] = 45u8;
__init[4].name[5] = 112u8;
__init[4].name[6] = 111u8;
__init[4].name[7] = 111u8;
__init[4].name[8] = 108u8;
__init[4].name[9] = 45u8;
__init[4].name[10] = 50u8;
__init[4].name[11] = 53u8;
__init[4].name[12] = 54u8;
__init[4].name[13] = 107u8;
__init[4].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[4].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[4].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init } };
    pub static mut cnss_pools_wcn8750: [cnss_pool; 5] = unsafe { { let mut __init: [cnss_pool; 5] = core::mem::zeroed();
__init[0].size = (((16384 as i32)) as u64);
__init[0].min = (61 as i32);
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 112u8;
__init[0].name[6] = 111u8;
__init[0].name[7] = 111u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 49u8;
__init[0].name[11] = 54u8;
__init[0].name[12] = 107u8;
__init[0].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[0].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[0].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[1].size = (((32768 as i32)) as u64);
__init[1].min = (13 as i32);
__init[1].name[0] = 99u8;
__init[1].name[1] = 110u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 115u8;
__init[1].name[4] = 45u8;
__init[1].name[5] = 112u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 111u8;
__init[1].name[8] = 108u8;
__init[1].name[9] = 45u8;
__init[1].name[10] = 51u8;
__init[1].name[11] = 50u8;
__init[1].name[12] = 107u8;
__init[1].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[1].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[1].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[2].size = (((65536 as i32)) as u64);
__init[2].min = (8 as i32);
__init[2].name[0] = 99u8;
__init[2].name[1] = 110u8;
__init[2].name[2] = 115u8;
__init[2].name[3] = 115u8;
__init[2].name[4] = 45u8;
__init[2].name[5] = 112u8;
__init[2].name[6] = 111u8;
__init[2].name[7] = 111u8;
__init[2].name[8] = 108u8;
__init[2].name[9] = 45u8;
__init[2].name[10] = 54u8;
__init[2].name[11] = 52u8;
__init[2].name[12] = 107u8;
__init[2].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[2].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[2].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[3].size = (((131072 as i32)) as u64);
__init[3].min = (8 as i32);
__init[3].name[0] = 99u8;
__init[3].name[1] = 110u8;
__init[3].name[2] = 115u8;
__init[3].name[3] = 115u8;
__init[3].name[4] = 45u8;
__init[3].name[5] = 112u8;
__init[3].name[6] = 111u8;
__init[3].name[7] = 111u8;
__init[3].name[8] = 108u8;
__init[3].name[9] = 45u8;
__init[3].name[10] = 49u8;
__init[3].name[11] = 50u8;
__init[3].name[12] = 56u8;
__init[3].name[13] = 107u8;
__init[3].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[3].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[3].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init[4].size = (((262144 as i32)) as u64);
__init[4].min = (2 as i32);
__init[4].name[0] = 99u8;
__init[4].name[1] = 110u8;
__init[4].name[2] = 115u8;
__init[4].name[3] = 115u8;
__init[4].name[4] = 45u8;
__init[4].name[5] = 112u8;
__init[4].name[6] = 111u8;
__init[4].name[7] = 111u8;
__init[4].name[8] = 108u8;
__init[4].name[9] = 45u8;
__init[4].name[10] = 50u8;
__init[4].name[11] = 53u8;
__init[4].name[12] = 54u8;
__init[4].name[13] = 107u8;
__init[4].mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
__init[4].cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
__init[4].pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cnss_pools: *mut cnss_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pool);
    #[unsafe(no_mangle)]
    pub static mut cnss_prealloc_pool_size: u32 = (((5 as u64)) as u32);
    #[unsafe(no_mangle)]
    pub static mut pool_table_lock: spinlock = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut mempool_initialization_done: bool = false;
    #[unsafe(no_mangle)]
    pub static mut cnss_force_prealloc_pool: bool = false;
    pub static mut cnss_prealloc_kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    pub static mut enable_stats_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"enable_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(enable_stats_show);
__init.store = Some(enable_stats_store);
__init } };
    pub static mut alloc_count_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"alloc_count\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(alloc_count_show);
__init } };
    pub static mut free_count_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"free_count\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(free_count_show);
__init } };
    pub static mut current_bytes_allocated_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"current_bytes_allocated\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(current_bytes_allocated_show);
__init } };
    pub static mut peak_bytes_allocated_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"peak_bytes_allocated\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(peak_bytes_allocated_show);
__init } };
    pub static mut larger_pool_alloc_count_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"larger_pool_alloc_count\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(larger_pool_alloc_count_show);
__init } };
    pub static mut wasted_bytes_larger_pool_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"wasted_bytes_larger_pool\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(wasted_bytes_larger_pool_show);
__init } };
    pub static mut cnss_pool_attrs: [*mut attribute; 7] = unsafe { { let mut __init: [*mut attribute; 7] = core::mem::zeroed();
__init[0] = (((&raw mut (alloc_count_attribute).attr)) as *mut attribute);
__init[1] = (((&raw mut (free_count_attribute).attr)) as *mut attribute);
__init[2] = (((&raw mut (current_bytes_allocated_attribute).attr)) as *mut attribute);
__init[3] = (((&raw mut (peak_bytes_allocated_attribute).attr)) as *mut attribute);
__init[4] = (((&raw mut (larger_pool_alloc_count_attribute).attr)) as *mut attribute);
__init[5] = (((&raw mut (wasted_bytes_larger_pool_attribute).attr)) as *mut attribute);
__init[6] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut cnss_pool_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (cnss_pool_attrs))) as *mut *mut attribute);
__init } };
    pub static mut active_allocations_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"active_allocations\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(active_allocations_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut cnss_pool_debug_attrs: [*mut attribute; 2] = unsafe { { let mut __init: [*mut attribute; 2] = core::mem::zeroed();
__init[0] = (((&raw mut (active_allocations_attribute).attr)) as *mut attribute);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut cnss_pool_debug_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (cnss_pool_debug_attrs))) as *mut *mut attribute);
__init } };
    pub static mut cnss_pool_kobj_type: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.release = Some(cnss_pool_kobj_release);
__init.sysfs_ops = (((&raw const (kobj_sysfs_ops))) as *const sysfs_ops);
__init } };
}
use __globals::cnss_prealloc_sysfs_stats;
use __globals::cnss_pools_default;
use __globals::cnss_pools_adrastea;
use __globals::cnss_pools_wcn6750;
use __globals::cnss_pools_wcn6450;
use __globals::cnss_pools_fig;
use __globals::cnss_pools_peach;
use __globals::cnss_pools_kiwi;
use __globals::cnss_pools_wcn7750;
use __globals::cnss_pools_wcn8750;
pub use __globals::cnss_pools;
pub use __globals::cnss_prealloc_pool_size;
pub use __globals::pool_table_lock;
pub use __globals::mempool_initialization_done;
pub use __globals::cnss_force_prealloc_pool;
use __globals::cnss_prealloc_kobj;
use __globals::enable_stats_attribute;
use __globals::alloc_count_attribute;
use __globals::free_count_attribute;
use __globals::current_bytes_allocated_attribute;
use __globals::peak_bytes_allocated_attribute;
use __globals::larger_pool_alloc_count_attribute;
use __globals::wasted_bytes_larger_pool_attribute;
use __globals::cnss_pool_attrs;
use __globals::cnss_pool_attr_group;
use __globals::active_allocations_attribute;
use __globals::cnss_pool_debug_attrs;
use __globals::cnss_pool_debug_attr_group;
use __globals::cnss_pool_kobj_type;

core::arch::global_asm!(".globl init_module\n.set init_module, cnss_prealloc_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, cnss_prealloc_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_initialize_prealloc_pool: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_initialize_prealloc_pool ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_deinitialize_prealloc_pool: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_deinitialize_prealloc_pool ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcnss_check_pool_lists: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcnss_check_pool_lists ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcnss_prealloc_get: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcnss_prealloc_get ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcnss_prealloc_put: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcnss_prealloc_put ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcnss_prealloc_check_memory_leak: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcnss_prealloc_check_memory_leak ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcnss_pre_alloc_reset: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcnss_pre_alloc_reset ; .previous");

// source line 300
unsafe extern "C" fn enable_stats_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    return ((sysfs_emit(buf, ((b"%d\n\0".as_ptr()) as *const u8), ((cnss_prealloc_sysfs_stats) as i32))) as i64);
}

// source line 306
unsafe extern "C" fn enable_stats_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut val: bool = false;
    let mut ret: i32 = 0 as i32;
    if mempool_initialization_done {
        { {
}
_printk(((b"\x013cnss_prealloc: Cannot change stats enablement after pool init\n\0".as_ptr()) as *const u8)) };
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    ret = kstrtobool(buf, (((&raw mut (val))) as *mut bool));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if (((((cnss_prealloc_sysfs_stats) as i32)) != 0) && ((!(val)))) {
        { {
}
_printk(((b"\x013cnss_prealloc: Cannot disable stats once enabled\n\0".as_ptr()) as *const u8)) };
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    cnss_prealloc_sysfs_stats = val;
    return ((count) as i64);
}

// source line 43
unsafe extern "C" fn alloc_count_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pool: *mut cnss_pool = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pool) };
    return ((sysfs_emit(buf, ((b"%zu\n\0".as_ptr()) as *const u8), ((*(pool)).stats).alloc_count)) as i64);
}

// source line 54
unsafe extern "C" fn free_count_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pool: *mut cnss_pool = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pool) };
    return ((sysfs_emit(buf, ((b"%zu\n\0".as_ptr()) as *const u8), ((*(pool)).stats).free_count)) as i64);
}

// source line 65
unsafe extern "C" fn current_bytes_allocated_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pool: *mut cnss_pool = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pool) };
    return ((sysfs_emit(buf, ((b"%zu\n\0".as_ptr()) as *const u8), ((*(pool)).stats).current_bytes_allocated)) as i64);
}

// source line 76
unsafe extern "C" fn peak_bytes_allocated_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pool: *mut cnss_pool = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pool) };
    return ((sysfs_emit(buf, ((b"%zu\n\0".as_ptr()) as *const u8), ((*(pool)).stats).peak_bytes_allocated)) as i64);
}

// source line 87
unsafe extern "C" fn larger_pool_alloc_count_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pool: *mut cnss_pool = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pool) };
    return ((sysfs_emit(buf, ((b"%zu\n\0".as_ptr()) as *const u8), ((*(pool)).stats).larger_pool_alloc_count)) as i64);
}

// source line 98
unsafe extern "C" fn wasted_bytes_larger_pool_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pool: *mut cnss_pool = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pool) };
    return ((sysfs_emit(buf, ((b"%zu\n\0".as_ptr()) as *const u8), ((*(pool)).stats).wasted_bytes_larger_pool)) as i64);
}

// source line 364
unsafe extern "C" fn active_allocations_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pool: *mut cnss_pool = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pool) };
    let mut count: i64 = (0 as i64);
    let mut irq_flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut alloc_info: *mut cnss_alloc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_alloc_info);
    let mut remaining: i32 = (((4096 as u64)) as i32);
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (pool_table_lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    len = scnprintf((buf).wrapping_offset((count) as isize), ((remaining) as u64), ((b"Active Allocations for %s (size %zu, capacity %d):\n\0".as_ptr()) as *const u8), (((&raw mut (*(pool)).name)) as *const u8), (*(pool)).size, (*(pool)).table_capacity);
    { let __old = count; let __nv = __old.wrapping_add(((len) as i64)); count = __nv; __nv };
    { let __old = remaining; let __nv = __old.wrapping_sub(len); remaining = __nv; __nv };
    len = scnprintf((buf).wrapping_offset((count) as isize), ((remaining) as u64), ((b"--------------------------------------------------\n\0".as_ptr()) as *const u8));
    { let __old = count; let __nv = __old.wrapping_add(((len) as i64)); count = __nv; __nv };
    { let __old = remaining; let __nv = __old.wrapping_sub(len); remaining = __nv; __nv };
    alloc_info = (*(pool)).alloc_info;
    if !(alloc_info).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(pool)).table_capacity))) { break '__kf_loop_1; }
                if ((remaining) <= ((0 as i32))) {
                    break '__kf_loop_1;
                }
                if ((!((*((*(pool)).pool_ptrs).wrapping_offset((i) as isize))).is_null()) && (((((*(alloc_info).wrapping_offset((i) as isize))).ptr) == ((*((*(pool)).pool_ptrs).wrapping_offset((i) as isize)))))) {
                    let mut caller1: *const u8 = (((if ((((*(alloc_info).wrapping_offset((i) as isize))).nr_entries) > ((((2 as i32)) as u32))) { (((&raw mut ((*((((&raw mut ((*(alloc_info).wrapping_offset((i) as isize))).stack_entries)) as *mut cnss_stack_entry)).wrapping_offset(((2 as i32)) as isize))).symbol)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) })) as *const u8);
                    let mut caller2: *const u8 = (((if ((((*(alloc_info).wrapping_offset((i) as isize))).nr_entries) > ((((3 as i32)) as u32))) { (((&raw mut ((*((((&raw mut ((*(alloc_info).wrapping_offset((i) as isize))).stack_entries)) as *mut cnss_stack_entry)).wrapping_offset(((3 as i32)) as isize))).symbol)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) })) as *const u8);
                    len = scnprintf((buf).wrapping_offset((count) as isize), ((remaining) as u64), ((b"  Addr: %pK, Req: %zu, Actual: %zu, Caller: %s, %s, Time: %lu, PID: %d, Comm: %s\n\0".as_ptr()) as *const u8), ((*(alloc_info).wrapping_offset((i) as isize))).ptr, ((*(alloc_info).wrapping_offset((i) as isize))).requested_size, (*(pool)).size, caller1, caller2, ((*(alloc_info).wrapping_offset((i) as isize))).timestamp, ((*(alloc_info).wrapping_offset((i) as isize))).pid, (((&raw mut ((*(alloc_info).wrapping_offset((i) as isize))).comm)) as *mut u8));
                    { let __old = count; let __nv = __old.wrapping_add(((len) as i64)); count = __nv; __nv };
                    { let __old = remaining; let __nv = __old.wrapping_sub(len); remaining = __nv; __nv };
                }
            }
        }
    } else {
        if ((remaining) > ((0 as i32))) {
            len = scnprintf((buf).wrapping_offset((count) as isize), ((remaining) as u64), ((b"Stack tracking disabled or not initialized.\n\0".as_ptr()) as *const u8));
            { let __old = count; let __nv = __old.wrapping_add(((len) as i64)); count = __nv; __nv };
            { let __old = remaining; let __nv = __old.wrapping_sub(len); remaining = __nv; __nv };
        }
    }
    spin_unlock_irqrestore((((&raw mut (pool_table_lock))) as *mut spinlock), irq_flags);
    return count;
}

// source line 438
unsafe extern "C" fn cnss_pool_kobj_release(mut kobj: *mut kobject) {
    let mut pool: *mut cnss_pool = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pool) };
    (0 as i32);
}

// source line 449
unsafe extern "C" fn cnss_prealloc_sysfs_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    cnss_prealloc_kobj = kobject_create_and_add(((b"cnss_prealloc\0".as_ptr()) as *const u8), kernel_kobj);
    if (!(!(cnss_prealloc_kobj).is_null())) {
        { {
}
_printk(((b"\x013cnss_prealloc: failed to create cnss_prealloc kobject\n\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    ret = sysfs_create_file(cnss_prealloc_kobj, (((((&raw mut (enable_stats_attribute).attr)) as *mut attribute)) as *const attribute));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013cnss_prealloc: failed to create enable_stats file\n\0".as_ptr()) as *const u8)) };
        kobject_put(cnss_prealloc_kobj);
        return ret;
    }
    return (0 as i32);
}

// source line 469
unsafe extern "C" fn cnss_prealloc_sysfs_exit() {
    if !(cnss_prealloc_kobj).is_null() {
        sysfs_remove_file(cnss_prealloc_kobj, (((((&raw mut (enable_stats_attribute).attr)) as *mut attribute)) as *const attribute));
        kobject_put(cnss_prealloc_kobj);
    }
}

// source line 477
unsafe extern "C" fn cnss_pool_sysfs_init(mut pool: *mut cnss_pool) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(cnss_prealloc_kobj).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(pool)).stats)) as *mut cnss_pool_stats)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    ret = kobject_init_and_add((((&raw mut (*(pool)).kobj)) as *mut kobject), (((((&raw mut (cnss_pool_kobj_type))) as *mut kobj_type)) as *const kobj_type), cnss_prealloc_kobj, ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (*(pool)).name)) as *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013cnss_prealloc: failed to create kobject for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(pool)).name)) as *const u8)) };
        kobject_put((((&raw mut (*(pool)).kobj)) as *mut kobject));
        return ret;
    }
    ret = sysfs_create_group((((&raw mut (*(pool)).kobj)) as *mut kobject), (((((&raw mut (cnss_pool_attr_group))) as *mut attribute_group)) as *const attribute_group));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013cnss_prealloc: failed to create attribute group for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(pool)).name)) as *const u8)) };
        kobject_del((((&raw mut (*(pool)).kobj)) as *mut kobject));
        kobject_put((((&raw mut (*(pool)).kobj)) as *mut kobject));
        return ret;
    }
    ret = sysfs_create_group((((&raw mut (*(pool)).kobj)) as *mut kobject), (((((&raw mut (cnss_pool_debug_attr_group))) as *mut attribute_group)) as *const attribute_group));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013cnss_prealloc: failed to create debug attribute group for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(pool)).name)) as *const u8)) };
        sysfs_remove_group((((&raw mut (*(pool)).kobj)) as *mut kobject), (((((&raw mut (cnss_pool_attr_group))) as *mut attribute_group)) as *const attribute_group));
        kobject_del((((&raw mut (*(pool)).kobj)) as *mut kobject));
        kobject_put((((&raw mut (*(pool)).kobj)) as *mut kobject));
        return ret;
    }
    return (0 as i32);
}

// source line 517
unsafe extern "C" fn cnss_pool_sysfs_exit(mut pool: *mut cnss_pool) {
    if (!(!(cnss_prealloc_kobj).is_null())) {
        return;
    }
    { {
}
_printk(((b"\x016cnss_prealloc: Final stats for %s: alloc_count=%zu, free_count=%zu, current_bytes=%zu, peak_bytes=%zu, larger_pool_allocs=%zu, wasted_bytes=%zu\n\0".as_ptr()) as *const u8), (((&raw mut (*(pool)).name)) as *const u8), ((*(pool)).stats).alloc_count, ((*(pool)).stats).free_count, ((*(pool)).stats).current_bytes_allocated, ((*(pool)).stats).peak_bytes_allocated, ((*(pool)).stats).larger_pool_alloc_count, ((*(pool)).stats).wasted_bytes_larger_pool) };
    sysfs_remove_group((((&raw mut (*(pool)).kobj)) as *mut kobject), (((((&raw mut (cnss_pool_debug_attr_group))) as *mut attribute_group)) as *const attribute_group));
    sysfs_remove_group((((&raw mut (*(pool)).kobj)) as *mut kobject), (((((&raw mut (cnss_pool_attr_group))) as *mut attribute_group)) as *const attribute_group));
    kobject_del((((&raw mut (*(pool)).kobj)) as *mut kobject));
    kobject_put((((&raw mut (*(pool)).kobj)) as *mut kobject));
}

// source line 536
#[inline(always)]
unsafe extern "C" fn cnss_pool_update_stats(mut pool: *mut cnss_pool, mut requested_size: u64) {
    { let __lp = ((&raw mut ((*(pool)).stats).alloc_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut ((*(pool)).stats).current_bytes_allocated)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(pool)).size); *__lp = __nv; __nv };
    if ((((*(pool)).stats).current_bytes_allocated) > (((*(pool)).stats).peak_bytes_allocated)) {
        ((*(pool)).stats).peak_bytes_allocated = ((*(pool)).stats).current_bytes_allocated;
    }
    if (((*(pool)).size) > (requested_size)) {
        { let __lp = ((&raw mut ((*(pool)).stats).larger_pool_alloc_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(pool)).stats).wasted_bytes_larger_pool)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(pool)).size).wrapping_sub(requested_size))); *__lp = __nv; __nv };
    }
}

// source line 553
#[inline(always)]
unsafe extern "C" fn cnss_pool_update_free_stats(mut pool: *mut cnss_pool) {
    { let __lp = ((&raw mut ((*(pool)).stats).free_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut ((*(pool)).stats).current_bytes_allocated)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((*(pool)).size); *__lp = __nv; __nv };
}

// source line 567
#[inline(always)]
unsafe extern "C" fn cnss_pool_alloc_threshold() -> u64 {
    return (((8192 as i32)) as u64);
}

// source line 590
#[inline(always)]
unsafe extern "C" fn cnss_stack_track_init(mut cnss_pool: *mut cnss_pool) {
    (*(cnss_pool)).alloc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_alloc_info);
}

// source line 595
#[inline(always)]
unsafe extern "C" fn cnss_stack_track_deinit(mut cnss_pool: *mut cnss_pool) {
}

// source line 607
unsafe extern "C" fn cnss_mempool_alloc(mut gfp_mask: u32, mut pool_data: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    if (((!(mempool_initialization_done))) || ((!(cnss_force_prealloc_pool)))) {
        return mempool_alloc_slab(gfp_mask, pool_data);
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 626
unsafe extern "C" fn cnss_pool_init() -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (cnss_prealloc_pool_size))) { break '__kf_loop_1; }
            ((*(cnss_pools).wrapping_offset((i) as isize))).cache = kmem_cache_create_usercopy((((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8), ((((*(cnss_pools).wrapping_offset((i) as isize))).size) as u32), (0 as u32), (8192 as u32), (0 as u32), ((((*(cnss_pools).wrapping_offset((i) as isize))).size) as u32), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None));
            if (!(!(((*(cnss_pools).wrapping_offset((i) as isize))).cache).is_null())) {
                { {
}
_printk(((b"\x013cnss_prealloc: cache %s failed\n\0".as_ptr()) as *const u8), (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8)) };
                continue '__kf_loop_1;
            }
            ((*(cnss_pools).wrapping_offset((i) as isize))).mp = { { let mut _res: *mut mempool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = mempool_create_node_noprof(((*(cnss_pools).wrapping_offset((i) as isize))).min, Some(cnss_mempool_alloc), Some(mempool_free_slab), ((((*(cnss_pools).wrapping_offset((i) as isize))).cache) as *mut core::ffi::c_void), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = mempool_create_node_noprof(((*(cnss_pools).wrapping_offset((i) as isize))).min, Some(cnss_mempool_alloc), Some(mempool_free_slab), ((((*(cnss_pools).wrapping_offset((i) as isize))).cache) as *mut core::ffi::c_void), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res } };
            if (!(!(((*(cnss_pools).wrapping_offset((i) as isize))).mp).is_null())) {
                { {
}
_printk(((b"\x013cnss_prealloc: mempool %s failed\n\0".as_ptr()) as *const u8), (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8)) };
                kmem_cache_destroy(((*(cnss_pools).wrapping_offset((i) as isize))).cache);
                ((*(cnss_pools).wrapping_offset((i) as isize))).cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
                continue '__kf_loop_1;
            }
            ((*(cnss_pools).wrapping_offset((i) as isize))).table_capacity = ((*(cnss_pools).wrapping_offset((i) as isize))).min;
            ((*(cnss_pools).wrapping_offset((i) as isize))).pool_ptrs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((((*(cnss_pools).wrapping_offset((i) as isize))).min) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((((*(cnss_pools).wrapping_offset((i) as isize))).min) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut core::ffi::c_void);
            if (!(!(((*(cnss_pools).wrapping_offset((i) as isize))).pool_ptrs).is_null())) {
                { {
}
_printk(((b"\x013cnss_prealloc: failed to create mempool %s of min size %d * %zu\n\0".as_ptr()) as *const u8), (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8), ((*(cnss_pools).wrapping_offset((i) as isize))).min, ((*(cnss_pools).wrapping_offset((i) as isize))).size) };
                kfree(((((*(cnss_pools).wrapping_offset((i) as isize))).pool_ptrs) as *const core::ffi::c_void));
                ((*(cnss_pools).wrapping_offset((i) as isize))).pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss_prealloc_cnss_prealloc_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            }
            if cnss_prealloc_sysfs_stats {
                cnss_pool_sysfs_init(((((cnss_pools).wrapping_offset((i) as isize))) as *mut cnss_pool));
            }
            { {
}
_printk(((b"\x016cnss_prealloc: created mempool %s of min size %d * %zu\n\0".as_ptr()) as *const u8), (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8), ((*(cnss_pools).wrapping_offset((i) as isize))).min, ((*(cnss_pools).wrapping_offset((i) as isize))).size) };
            cnss_stack_track_init(((((cnss_pools).wrapping_offset((i) as isize))) as *mut cnss_pool));
        }
    }
    mempool_initialization_done = ((1 as i32)) != 0;
    {
        spinlock_check((((&raw mut (pool_table_lock))) as *mut spinlock));
        (*((((&raw mut (pool_table_lock))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    return (0 as i32);
}

// source line 693
unsafe extern "C" fn cnss_pool_deinit() {
    let mut i: i32 = 0 as i32;
    if (!(!(cnss_pools).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (cnss_prealloc_pool_size))) { break '__kf_loop_1; }
            { {
}
_printk(((b"\x016cnss_prealloc: destroy mempool %s\n\0".as_ptr()) as *const u8), (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8)) };
            if cnss_prealloc_sysfs_stats {
                cnss_pool_sysfs_exit(((((cnss_pools).wrapping_offset((i) as isize))) as *mut cnss_pool));
            }
            mempool_destroy(((*(cnss_pools).wrapping_offset((i) as isize))).mp);
            kmem_cache_destroy(((*(cnss_pools).wrapping_offset((i) as isize))).cache);
            ((*(cnss_pools).wrapping_offset((i) as isize))).mp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool);
            ((*(cnss_pools).wrapping_offset((i) as isize))).cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
            kfree(((((*(cnss_pools).wrapping_offset((i) as isize))).pool_ptrs) as *const core::ffi::c_void));
            ((*(cnss_pools).wrapping_offset((i) as isize))).pool_ptrs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
            cnss_stack_track_deinit(((((cnss_pools).wrapping_offset((i) as isize))) as *mut cnss_pool));
        }
    }
    mempool_initialization_done = ((0 as i32)) != 0;
}

// source line 793
unsafe extern "C" fn cnss_assign_prealloc_pool(mut device_id: u64) {
    cnss_force_prealloc_pool = ((0 as i32)) != 0;
    match ((device_id) as i128) {
        43981 => '__kf_sw_1: {
            cnss_force_prealloc_pool = ((1 as i32)) != 0;
            cnss_pools = (((&raw mut (cnss_pools_adrastea))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((3 as u64)) as u32);
            break '__kf_sw_1;
        },
        26448 => '__kf_sw_1: {
            cnss_pools = (((&raw mut (cnss_pools_wcn6750))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((5 as u64)) as u32);
            break '__kf_sw_1;
        },
        30544 => '__kf_sw_1: {
            cnss_force_prealloc_pool = ((1 as i32)) != 0;
            cnss_pools = (((&raw mut (cnss_pools_wcn7750))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((5 as u64)) as u32);
            break '__kf_sw_1;
        },
        34640 => '__kf_sw_1: {
            cnss_force_prealloc_pool = ((1 as i32)) != 0;
            cnss_pools = (((&raw mut (cnss_pools_wcn8750))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((5 as u64)) as u32);
            break '__kf_sw_1;
        },
        25680 => '__kf_sw_1: {
            cnss_force_prealloc_pool = ((1 as i32)) != 0;
            cnss_pools = (((&raw mut (cnss_pools_wcn6450))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((4 as u64)) as u32);
            break '__kf_sw_1;
        },
        4369 => '__kf_sw_1: {
            cnss_force_prealloc_pool = ((1 as i32)) != 0;
            cnss_pools = (((&raw mut (cnss_pools_fig))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((5 as u64)) as u32);
            break '__kf_sw_1;
        },
        4366 => '__kf_sw_1: {
            cnss_force_prealloc_pool = ((1 as i32)) != 0;
            cnss_pools = (((&raw mut (cnss_pools_peach))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((5 as u64)) as u32);
            break '__kf_sw_1;
        },
        4359 => '__kf_sw_1: {
            cnss_force_prealloc_pool = ((1 as i32)) != 0;
            cnss_pools = (((&raw mut (cnss_pools_kiwi))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((4 as u64)) as u32);
            break '__kf_sw_1;
        },
        16395 => '__kf_sw_1: {
            cnss_pools = (((&raw mut (cnss_pools_default))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((5 as u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_pools = (((&raw mut (cnss_pools_default))) as *mut cnss_pool);
            cnss_prealloc_pool_size = (((5 as u64)) as u32);
        },
    }
    { {
}
_printk(((b"\x016cnss_prealloc: assign cnss pool for device id 0x%lx with force_prealloc:%s\n\0".as_ptr()) as *const u8), device_id, (if (((cnss_force_prealloc_pool) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) })) };
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_initialize_prealloc_pool(mut device_id: u64) {
    cnss_assign_prealloc_pool(device_id);
    cnss_pool_init();
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_deinitialize_prealloc_pool() {
    cnss_pool_deinit();
}

// source line 888
#[inline(always)]
unsafe extern "C" fn cnss_record_stack_trace(mut alloc_info: *mut cnss_alloc_info, mut mem: *mut core::ffi::c_void, mut pool_name: *const u8) {
    let mut stack_addrs: [u64; 16] = core::mem::zeroed::<[u64; 16]>();
    let mut nr_entries: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!(!(alloc_info).is_null())) {
        return;
    }
    (*(alloc_info)).ptr = mem;
    (*(alloc_info)).timestamp = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    (*(alloc_info)).pid = (*(get_current())).pid;
    sized_strscpy((((&raw mut (*(alloc_info)).comm)) as *mut u8), (((((&raw mut (*(get_current())).comm)) as *mut u8)) as *const u8), (((16 as i32)) as u64));
    (*((((&raw mut (*(alloc_info)).comm)) as *mut u8)).wrapping_offset(((15 as i32)) as isize)) = (0 as u8);
    nr_entries = stack_trace_save((((&raw mut (stack_addrs))) as *mut u64), (((16 as i32)) as u32), (((1 as i32)) as u32));
    (*(alloc_info)).nr_entries = nr_entries;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (nr_entries))) { break '__kf_loop_1; }
            let mut ret: i32 = sprint_symbol((((&raw mut ((*((((&raw mut (*(alloc_info)).stack_entries)) as *mut cnss_stack_entry)).wrapping_offset((i) as isize))).symbol)) as *mut u8), (*((((&raw mut (stack_addrs))) as *mut u64)).wrapping_offset((i) as isize)));
            if ((ret) < ((0 as i32))) {
                snprintf((((&raw mut ((*((((&raw mut (*(alloc_info)).stack_entries)) as *mut cnss_stack_entry)).wrapping_offset((i) as isize))).symbol)) as *mut u8), (666 as u64), ((b"0x%lx\0".as_ptr()) as *const u8), (*((((&raw mut (stack_addrs))) as *mut u64)).wrapping_offset((i) as isize)));
                ((*((((&raw mut (*(alloc_info)).stack_entries)) as *mut cnss_stack_entry)).wrapping_offset((i) as isize))).offset = (0 as u64);
                ((*((((&raw mut (*(alloc_info)).stack_entries)) as *mut cnss_stack_entry)).wrapping_offset((i) as isize))).size = (0 as u64);
            } else {
                ((*((((&raw mut (*(alloc_info)).stack_entries)) as *mut cnss_stack_entry)).wrapping_offset((i) as isize))).offset = (0 as u64);
                ((*((((&raw mut (*(alloc_info)).stack_entries)) as *mut cnss_stack_entry)).wrapping_offset((i) as isize))).size = (0 as u64);
            }
        }
    }
}

// source line 947
unsafe extern "C" fn cnss_clear_stack_trace(mut alloc_info: *mut cnss_alloc_info, mut pool_name: *const u8) {
    if (!(!(alloc_info).is_null())) {
        return;
    }
    memset(((alloc_info) as *mut core::ffi::c_void), (0 as i32), (11064u64));
}

// source line 962
#[inline(always)]
unsafe extern "C" fn cnss_print_stack_trace(mut alloc_info: *mut cnss_alloc_info, mut pool_name: *const u8) {
    let mut i: i32 = 0 as i32;
    let mut delta_jiffies: u64 = 0 as u64;
    if (((!(!(alloc_info).is_null()))) || ((!(!((*(alloc_info)).ptr).is_null())))) {
        return;
    }
    delta_jiffies = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((*(alloc_info)).timestamp));
    { {
}
_printk(((b"\x016cnss_prealloc: Memory leak detected in %s pool\n\0".as_ptr()) as *const u8), pool_name) };
    { {
}
_printk(((b"\x016  Pointer: %p, PID: %d, Comm: %s\n\0".as_ptr()) as *const u8), (*(alloc_info)).ptr, (*(alloc_info)).pid, (((&raw mut (*(alloc_info)).comm)) as *mut u8)) };
    { {
}
_printk(((b"\x016  Allocated %lu jiffies ago (%u ms)\n\0".as_ptr()) as *const u8), delta_jiffies, jiffies_to_msecs(delta_jiffies)) };
    { {
}
_printk(((b"\x016  Stack trace (%u entries):\n\0".as_ptr()) as *const u8), (*(alloc_info)).nr_entries) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(alloc_info)).nr_entries))) { break '__kf_loop_1; }
            { {
}
_printk(((b"\x016    %s\n\0".as_ptr()) as *const u8), (((&raw mut ((*((((&raw mut (*(alloc_info)).stack_entries)) as *mut cnss_stack_entry)).wrapping_offset((i) as isize))).symbol)) as *mut u8)) };
        }
    }
}

// source line 1002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcnss_check_pool_lists() {
    let mut pool: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    let mut alloc_info: *mut cnss_alloc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_alloc_info);
    let mut i: i32 = 0 as i32;
    let mut ptr_idx: u64 = 0 as u64;
    let mut count: i32 = 0 as i32;
    let mut active_allocs: i32 = (0 as i32);
    { {
}
_printk(((b"\x016wcnss enter pool check\n\0".as_ptr()) as *const u8)) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (cnss_prealloc_pool_size))) { break '__kf_loop_1; }
            pool = ((*(cnss_pools).wrapping_offset((i) as isize))).pool_ptrs;
            alloc_info = ((*(cnss_pools).wrapping_offset((i) as isize))).alloc_info;
            count = ((*(cnss_pools).wrapping_offset((i) as isize))).table_capacity;
            { {
}
_printk(((b"\x016Max allocation #%d in %s pool:\n\0".as_ptr()) as *const u8), count, (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8)) };
            {
                ptr_idx = (0 as u64);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ptr_idx; let __nv = (__old).wrapping_add(1); ptr_idx = __nv; __old }; }
                    if !(((ptr_idx) < (((count) as u64)))) { break '__kf_loop_2; }
                    if !((*(pool).wrapping_offset((ptr_idx) as isize))).is_null() {
                        { {
}
_printk(((b"\x013%p not freed in %s pool at index %zu\n\0".as_ptr()) as *const u8), (*(pool).wrapping_offset((ptr_idx) as isize)), (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8), ptr_idx) };
                        if ((!(alloc_info).is_null()) && (((((*(alloc_info).wrapping_offset((ptr_idx) as isize))).ptr) == ((*(pool).wrapping_offset((ptr_idx) as isize)))))) {
                            { let __old = active_allocs; let __nv = (__old).wrapping_add(1); active_allocs = __nv; __old };
                            { {
}
_printk(((b"\x016Active allocation #%d in %s pool:\n\0".as_ptr()) as *const u8), active_allocs, (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8)) };
                            cnss_print_stack_trace(((((alloc_info).wrapping_offset((ptr_idx) as isize))) as *mut cnss_alloc_info), (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8));
                        }
                        {
                            {
                                { {
}
_printk(((b"\x013ASSERT at line %d\n\0".as_ptr()) as *const u8), (1037 as i32)) };
                                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss_prealloc_cnss_prealloc_2();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                            }
                        }
                    }
                }
            }
        }
    }
    if (active_allocs) != 0 {
        { {
}
_printk(((b"\x016cnss_prealloc: Total active allocations: %d\n\0".as_ptr()) as *const u8), active_allocs) };
        {
            __kabi_asm_cnss_prealloc_cnss_prealloc_3();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
}

// source line 1051
unsafe extern "C" fn wcnss_find_pool_table_slot(mut pool: i32, mut mem: *mut core::ffi::c_void, mut requested_size: u64) -> i32 {
    let mut pool_table: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    let mut alloc_info: *mut cnss_alloc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_alloc_info);
    let mut ptr_idx: u64 = 0 as u64;
    let mut new_capacity: i32 = 0 as i32;
    pool_table = ((*(cnss_pools).wrapping_offset((pool) as isize))).pool_ptrs;
    alloc_info = ((*(cnss_pools).wrapping_offset((pool) as isize))).alloc_info;
    {
        ptr_idx = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr_idx; let __nv = (__old).wrapping_add(1); ptr_idx = __nv; __old }; }
            if !(((ptr_idx) < (((((*(cnss_pools).wrapping_offset((pool) as isize))).table_capacity) as u64)))) { break '__kf_loop_1; }
            if (!(!((*(pool_table).wrapping_offset((ptr_idx) as isize))).is_null())) {
                (*(pool_table).wrapping_offset((ptr_idx) as isize)) = mem;
                if !(alloc_info).is_null() {
                    ((*(alloc_info).wrapping_offset((ptr_idx) as isize))).requested_size = requested_size;
                    cnss_record_stack_trace(((((alloc_info).wrapping_offset((ptr_idx) as isize))) as *mut cnss_alloc_info), mem, (((&raw mut ((*(cnss_pools).wrapping_offset((pool) as isize))).name)) as *const u8));
                }
                return ((ptr_idx) as i32);
            }
        }
    }
    new_capacity = ((((*(cnss_pools).wrapping_offset((pool) as isize))).table_capacity).wrapping_add((1 as i32)));
    ((*(cnss_pools).wrapping_offset((pool) as isize))).pool_ptrs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = krealloc_node_align_noprof(((((*(cnss_pools).wrapping_offset((pool) as isize))).pool_ptrs) as *const core::ffi::c_void), ((((new_capacity) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (2080 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = krealloc_node_align_noprof(((((*(cnss_pools).wrapping_offset((pool) as isize))).pool_ptrs) as *const core::ffi::c_void), ((((new_capacity) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (2080 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut *mut core::ffi::c_void);
    if (!(!(((*(cnss_pools).wrapping_offset((pool) as isize))).pool_ptrs).is_null())) {
        (0 as i32);
        return ((1 as i32)).wrapping_neg();
    }
    (*(((*(cnss_pools).wrapping_offset((pool) as isize))).pool_ptrs).wrapping_offset((ptr_idx) as isize)) = mem;
    if !(alloc_info).is_null() {
        ((*(cnss_pools).wrapping_offset((pool) as isize))).alloc_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = krealloc_node_align_noprof(((((*(cnss_pools).wrapping_offset((pool) as isize))).alloc_info) as *const core::ffi::c_void), ((((new_capacity) as u64)).wrapping_mul((11064u64))), (((1 as i32)) as u64), (2080 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = krealloc_node_align_noprof(((((*(cnss_pools).wrapping_offset((pool) as isize))).alloc_info) as *const core::ffi::c_void), ((((new_capacity) as u64)).wrapping_mul((11064u64))), (((1 as i32)) as u64), (2080 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut cnss_alloc_info);
        if !(((*(cnss_pools).wrapping_offset((pool) as isize))).alloc_info).is_null() {
            memset(((((((((*(cnss_pools).wrapping_offset((pool) as isize))).alloc_info).wrapping_offset((ptr_idx) as isize))) as *mut cnss_alloc_info)) as *mut core::ffi::c_void), (0 as i32), (11064u64));
            ((*(((*(cnss_pools).wrapping_offset((pool) as isize))).alloc_info).wrapping_offset((ptr_idx) as isize))).requested_size = requested_size;
            cnss_record_stack_trace(((((((*(cnss_pools).wrapping_offset((pool) as isize))).alloc_info).wrapping_offset((ptr_idx) as isize))) as *mut cnss_alloc_info), mem, (((&raw mut ((*(cnss_pools).wrapping_offset((pool) as isize))).name)) as *const u8));
        } else {
            { {
}
_printk(((b"\x016Failed to increase alloc_info size for %s\n\0".as_ptr()) as *const u8), (((&raw mut ((*(cnss_pools).wrapping_offset((pool) as isize))).name)) as *const u8)) };
        }
    }
    { let __lp = ((&raw mut ((*(cnss_pools).wrapping_offset((pool) as isize))).table_capacity)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
    (0 as i32);
    return ((ptr_idx) as i32);
}

// source line 1117
unsafe extern "C" fn wcnss_free_pool_table_slot(mut mempool: cnss_pool, mut mem: *mut core::ffi::c_void) -> i32 {
    let mut pool_table: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    let mut alloc_info: *mut cnss_alloc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_alloc_info);
    let mut ptr_idx: u64 = 0 as u64;
    pool_table = (mempool).pool_ptrs;
    alloc_info = (mempool).alloc_info;
    {
        ptr_idx = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr_idx; let __nv = (__old).wrapping_add(1); ptr_idx = __nv; __old }; }
            if !(((ptr_idx) < ((((mempool).table_capacity) as u64)))) { break '__kf_loop_1; }
            if (((*(pool_table).wrapping_offset((ptr_idx) as isize))) == (mem)) {
                (*(pool_table).wrapping_offset((ptr_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if !(alloc_info).is_null() {
                    cnss_clear_stack_trace(((((alloc_info).wrapping_offset((ptr_idx) as isize))) as *mut cnss_alloc_info), (((&raw mut (mempool).name)) as *const u8));
                }
                return ((ptr_idx) as i32);
            }
        }
    }
    (0 as i32);
    return ((1 as i32)).wrapping_neg();
}

// source line 1152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcnss_prealloc_get(mut size: u64) -> *mut core::ffi::c_void {
    let mut mem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut gfp_mask: u32 = (((256 as u64)) as u32);
    let mut irq_flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (((!(!(cnss_pools).is_null()))) || ((!(mempool_initialization_done)))) {
        return mem;
    }
    if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || ((!(((((preempt_count()) == ((0 as i32)))) && ((!({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }))))))))) || (({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(get_current())).rcu_read_lock_nesting)) as *mut i32)) as *const i32)) as *const i32) }) != 0)) {
        { let __old = gfp_mask; let __nv = (__old | ((2080 as u32))); gfp_mask = __nv; __nv };
    } else {
        { let __old = gfp_mask; let __nv = (__old | ((3264 as u32))); gfp_mask = __nv; __nv };
        if cnss_force_prealloc_pool {
            { let __old = gfp_mask; let __nv = (__old & ((!((((1024 as u64)) as u32))))); gfp_mask = __nv; __nv };
        }
    }
    if ((size) > (cnss_pool_alloc_threshold())) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (cnss_prealloc_pool_size))) { break '__kf_loop_1; }
                if ((((((*(cnss_pools).wrapping_offset((i) as isize))).size) >= (size))) && (!(((*(cnss_pools).wrapping_offset((i) as isize))).mp).is_null())) {
                    if (!(!(((*(cnss_pools).wrapping_offset((i) as isize))).pool_ptrs).is_null())) {
                        { {
}
_printk(((b"\x013%s mempool table is null\n\0".as_ptr()) as *const u8), (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8)) };
                        mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                        break '__kf_loop_1;
                    }
                    mem = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = mempool_alloc_noprof(((*(cnss_pools).wrapping_offset((i) as isize))).mp, gfp_mask);
    {
    }
} else {
    _res = mempool_alloc_noprof(((*(cnss_pools).wrapping_offset((i) as isize))).mp, gfp_mask);
}
_res } };
                    if !(mem).is_null() {
                        {
                            {
                                (1 as i32);
                                irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (pool_table_lock))) as *mut spinlock)));
                            }
                            {
                            }
                            {
                            }
                        }
                        ret = wcnss_find_pool_table_slot(i, mem, size);
                        if ((((ret) >= ((0 as i32)))) && ((((cnss_prealloc_sysfs_stats) as i32)) != 0)) {
                            cnss_pool_update_stats(((((cnss_pools).wrapping_offset((i) as isize))) as *mut cnss_pool), size);
                        }
                        spin_unlock_irqrestore((((&raw mut (pool_table_lock))) as *mut spinlock), irq_flags);
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    if ((ret) < ((0 as i32))) {
        mempool_free(mem, ((*(cnss_pools).wrapping_offset((i) as isize))).mp);
        mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (((!(!(mem).is_null()))) && (((size) > (cnss_pool_alloc_threshold())))) {
        { {
}
_printk(((b"\x013cnss_prealloc: not available for size %zu, flag %x\n\0".as_ptr()) as *const u8), size, gfp_mask) };
    }
    return mem;
}

// source line 1222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcnss_prealloc_put(mut mem: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut irq_flags: u64 = 0 as u64;
    if (((((!(!(mem).is_null()))) || ((!(!(cnss_pools).is_null()))))) || ((!(mempool_initialization_done)))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (cnss_prealloc_pool_size))) { break '__kf_loop_1; }
            if !(((*(cnss_pools).wrapping_offset((i) as isize))).mp).is_null() {
                if (!(!(((*(cnss_pools).wrapping_offset((i) as isize))).pool_ptrs).is_null())) {
                    { {
}
_printk(((b"\x013%s mempool table is null\n\0".as_ptr()) as *const u8), (((&raw mut ((*(cnss_pools).wrapping_offset((i) as isize))).name)) as *const u8)) };
                    break '__kf_loop_1;
                }
                {
                    {
                        (1 as i32);
                        irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (pool_table_lock))) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                ret = wcnss_free_pool_table_slot((*(cnss_pools).wrapping_offset((i) as isize)), mem);
                if ((((ret) >= ((0 as i32)))) && ((((cnss_prealloc_sysfs_stats) as i32)) != 0)) {
                    cnss_pool_update_free_stats(((((cnss_pools).wrapping_offset((i) as isize))) as *mut cnss_pool));
                }
                spin_unlock_irqrestore((((&raw mut (pool_table_lock))) as *mut spinlock), irq_flags);
                if ((ret) >= ((0 as i32))) {
                    mempool_free(mem, ((*(cnss_pools).wrapping_offset((i) as isize))).mp);
                    return (1 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcnss_prealloc_check_memory_leak() {
}

// source line 1333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcnss_pre_alloc_reset() -> i32 {
    return ((95 as i32)).wrapping_neg();
}

// source line 1412
unsafe extern "C" fn cnss_prealloc_is_valid_dt_node_found() -> bool {
    let mut dn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        dn = of_find_node_with_property((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"qcom,wlan\0".as_ptr()) as *const u8));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_find_node_with_property(dn, ((b"qcom,wlan\0".as_ptr()) as *const u8)); dn = __v; __v }; }
            if !(!(dn).is_null()) { break '__kf_loop_1; }
            if of_device_is_available(((dn) as *const device_node)) {
                break '__kf_loop_1;
            }
        }
    }
    if !(dn).is_null() {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1427
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn cnss_prealloc_init() -> i32 {
    if (!(cnss_prealloc_is_valid_dt_node_found())) {
        return ((19 as i32)).wrapping_neg();
    }
    cnss_prealloc_sysfs_init();
    return (0 as i32);
}

// source line 1436
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn cnss_prealloc_exit() {
    cnss_prealloc_sysfs_exit();
}

