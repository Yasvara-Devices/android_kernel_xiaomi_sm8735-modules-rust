// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// module-local | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_pdr_service {
    pub pdr_handle: *mut core::ffi::c_void, // offset=0
    pub service_name: [u8; 65], // offset=8
    pub service_path: [u8; 65], // offset=73
    _pad_0: [u8; 6],
}
unsafe impl Sync for audio_pdr_service {}
const _: [(); 144] = [(); core::mem::size_of::<audio_pdr_service>()];
const _: [(); 8] = [(); core::mem::align_of::<audio_pdr_service>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_pdr_service, pdr_handle)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_pdr_service, service_name)];
const _: [(); 73] = [(); core::mem::offset_of!(audio_pdr_service, service_path)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdr_handle { _opaque: [u8; 0] }
unsafe impl Sync for pdr_handle {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdr_service { _opaque: [u8; 0] }
unsafe impl Sync for pdr_service {}

