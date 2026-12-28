// ===========================================================================
// LAYER 1: Module Core Logic — cvp_vm_resource
// Source: qcom/opensource/eva-kernel/msm/eva/vm/cvp_vm_resource.c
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
    pub static mut cvp_vm_rm: cvp_vm_resource = unsafe { core::mem::zeroed() };
}
pub use __globals::cvp_vm_rm;

